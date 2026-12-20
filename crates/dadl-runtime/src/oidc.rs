use crate::token::{TOKEN_TYPE_ACCESS, TokenClaims, base64url_decode, unix_now};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::path::Path;
use uuid::Uuid;

/// Validate and load a local JWKS file (RSA keys only) so startup fails early on
/// missing/malformed configuration.
pub(crate) fn validate_jwks_file(path: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read OIDC JWKS file `{}`: {error}", path.display()))?;
    parse_jwks(&text).map(|_| ())
}

/// Verify an OIDC RS256 JWT against a JWKS document.
pub(crate) fn verify_oidc_token(
    token: &str,
    jwks_json: &str,
    issuer: Option<&str>,
    audience: Option<&str>,
) -> Result<TokenClaims, String> {
    let mut parts = token.split('.');
    let header_part = parts.next().ok_or_else(|| "malformed JWT".to_string())?;
    let payload_part = parts.next().ok_or_else(|| "malformed JWT".to_string())?;
    let signature_part = parts.next().ok_or_else(|| "malformed JWT".to_string())?;
    if parts.next().is_some() {
        return Err("malformed JWT".to_string());
    }
    let header_bytes =
        base64url_decode(header_part).ok_or_else(|| "JWT header is not base64url".to_string())?;
    let payload_bytes =
        base64url_decode(payload_part).ok_or_else(|| "JWT payload is not base64url".to_string())?;
    let signature = base64url_decode(signature_part)
        .ok_or_else(|| "JWT signature is not base64url".to_string())?;
    let header: Value = serde_json::from_slice(&header_bytes)
        .map_err(|_| "JWT header is not valid JSON".to_string())?;
    if header.get("alg").and_then(Value::as_str) != Some("RS256") {
        return Err("unsupported JWT algorithm; only RS256 is accepted".to_string());
    }
    let kid = header.get("kid").and_then(Value::as_str);
    let payload: Value = serde_json::from_slice(&payload_bytes)
        .map_err(|_| "JWT payload is not valid JSON".to_string())?;
    let now = unix_now()?;
    let exp = payload
        .get("exp")
        .and_then(Value::as_u64)
        .ok_or_else(|| "JWT is missing numeric `exp`".to_string())?;
    if exp <= now {
        return Err("token has expired".to_string());
    }
    if let Some(nbf) = payload.get("nbf") {
        let nbf = nbf
            .as_u64()
            .ok_or_else(|| "JWT `nbf` must be numeric".to_string())?;
        if nbf > now {
            return Err("token is not valid yet".to_string());
        }
    }
    if let Some(expected_issuer) = issuer
        && payload.get("iss").and_then(Value::as_str) != Some(expected_issuer)
    {
        return Err("token issuer does not match configured issuer".to_string());
    }
    if let Some(expected_audience) = audience {
        let matches = match payload.get("aud") {
            Some(Value::String(value)) => value == expected_audience,
            Some(Value::Array(values)) => values
                .iter()
                .any(|value| value.as_str() == Some(expected_audience)),
            _ => false,
        };
        if !matches {
            return Err("token audience does not match configured audience".to_string());
        }
    }
    let subject = payload
        .get("sub")
        .and_then(Value::as_str)
        .ok_or_else(|| "token is missing `sub`".to_string())?;
    let actor_id =
        Uuid::parse_str(subject).map_err(|_| "token `sub` must be a UUID".to_string())?;
    let token_id = payload
        .get("jti")
        .and_then(Value::as_str)
        .map(str::to_string);

    let keys = parse_jwks(jwks_json)?;
    let signing_input = format!("{header_part}.{payload_part}");
    let mut verified = false;
    let mut last_error = "no matching JWKS key".to_string();
    for key in keys {
        if let Some(kid) = kid
            && key.kid.as_deref() != Some(kid)
        {
            continue;
        }
        match verify_rs256_signature(&key, signing_input.as_bytes(), &signature) {
            Ok(()) => {
                verified = true;
                break;
            }
            Err(error) => last_error = error,
        }
    }
    if !verified {
        return Err(format!("JWT signature verification failed: {last_error}"));
    }
    Ok(TokenClaims {
        actor_id,
        token_id,
        token_type: TOKEN_TYPE_ACCESS.to_string(),
    })
}

struct RsaJwk {
    kid: Option<String>,
    modulus: BigUint,
    exponent: BigUint,
}

fn parse_jwks(jwks_json: &str) -> Result<Vec<RsaJwk>, String> {
    let document: Value =
        serde_json::from_str(jwks_json).map_err(|error| format!("invalid JWKS JSON: {error}"))?;
    let keys = document
        .get("keys")
        .and_then(Value::as_array)
        .ok_or_else(|| "JWKS is missing `keys` array".to_string())?;
    let mut parsed = Vec::new();
    for key in keys {
        if key.get("kty").and_then(Value::as_str) != Some("RSA") {
            continue;
        }
        let n = key
            .get("n")
            .and_then(Value::as_str)
            .ok_or_else(|| "RSA JWK is missing `n`".to_string())?;
        let e = key
            .get("e")
            .and_then(Value::as_str)
            .ok_or_else(|| "RSA JWK is missing `e`".to_string())?;
        let n_bytes =
            base64url_decode(n).ok_or_else(|| "RSA JWK `n` is not base64url".to_string())?;
        let e_bytes =
            base64url_decode(e).ok_or_else(|| "RSA JWK `e` is not base64url".to_string())?;
        let modulus = BigUint::from_be_bytes(&n_bytes);
        let exponent = BigUint::from_be_bytes(&e_bytes);
        if modulus.is_zero() || exponent.is_zero() {
            return Err("RSA JWK has zero modulus or exponent".to_string());
        }
        parsed.push(RsaJwk {
            kid: key.get("kid").and_then(Value::as_str).map(str::to_string),
            modulus,
            exponent,
        });
    }
    if parsed.is_empty() {
        return Err("JWKS contains no RSA keys".to_string());
    }
    Ok(parsed)
}

fn verify_rs256_signature(
    key: &RsaJwk,
    signing_input: &[u8],
    signature: &[u8],
) -> Result<(), String> {
    let modulus_len = key.modulus.bit_len().div_ceil(8);
    if signature.is_empty() || signature.len() > modulus_len {
        return Err("signature length is invalid for modulus".to_string());
    }
    let signature_int = BigUint::from_be_bytes(signature);
    if signature_int.cmp(&key.modulus) != Ordering::Less {
        return Err("signature integer is not below modulus".to_string());
    }
    let recovered = mod_pow(&signature_int, &key.exponent, &key.modulus)?;
    let recovered_bytes = recovered.to_be_bytes_padded(modulus_len);

    const DIGEST_INFO_PREFIX: &[u8] = &[
        0x30, 0x31, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01,
        0x05, 0x00, 0x04, 0x20,
    ];
    let digest = Sha256::digest(signing_input);
    let digest_info_len = DIGEST_INFO_PREFIX.len() + digest.len();
    if modulus_len < digest_info_len + 11 {
        return Err("RSA modulus is too small".to_string());
    }
    let padding_len = modulus_len - digest_info_len - 3;
    let mut expected = Vec::with_capacity(modulus_len);
    expected.push(0x00);
    expected.push(0x01);
    expected.extend(std::iter::repeat_n(0xff, padding_len));
    expected.push(0x00);
    expected.extend_from_slice(DIGEST_INFO_PREFIX);
    expected.extend_from_slice(&digest);
    if recovered_bytes.len() != expected.len()
        || !recovered_bytes
            .iter()
            .zip(expected.iter())
            .fold(0u8, |diff, (a, b)| diff | (a ^ b))
            .eq(&0)
    {
        return Err("signature digest mismatch".to_string());
    }
    Ok(())
}

fn mod_pow(base: &BigUint, exponent: &BigUint, modulus: &BigUint) -> Result<BigUint, String> {
    if modulus.is_zero() {
        return Err("modulus is zero".to_string());
    }
    if base.cmp(modulus) != Ordering::Less {
        return Err("base is not below modulus".to_string());
    }
    let mut result = BigUint::from_be_bytes(&[1]);
    let mut base = base.clone();
    for bit_index in 0..exponent.bit_len() {
        if exponent.bit(bit_index) {
            result = result.mul_mod(&base, modulus);
        }
        base = base.mul_mod(&base, modulus);
    }
    Ok(result)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BigUint(Vec<u32>);

impl BigUint {
    fn zero() -> Self {
        Self(Vec::new())
    }

    fn from_be_bytes(bytes: &[u8]) -> Self {
        let mut limbs = Vec::new();
        for (index, byte) in bytes.iter().rev().enumerate() {
            let limb = index / 4;
            if limbs.len() <= limb {
                limbs.push(0);
            }
            limbs[limb] |= u32::from(*byte) << ((index % 4) * 8);
        }
        let mut value = Self(limbs);
        value.trim();
        value
    }

    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    fn bit_len(&self) -> usize {
        match self.0.last() {
            None => 0,
            Some(last) => (self.0.len() - 1) * 32 + (32 - last.leading_zeros() as usize),
        }
    }

    fn bit(&self, index: usize) -> bool {
        let limb = index / 32;
        let offset = index % 32;
        self.0
            .get(limb)
            .is_some_and(|value| (value >> offset) & 1 == 1)
    }

    fn cmp(&self, other: &Self) -> Ordering {
        match self.0.len().cmp(&other.0.len()) {
            Ordering::Equal => {
                for (left, right) in self.0.iter().rev().zip(other.0.iter().rev()) {
                    match left.cmp(right) {
                        Ordering::Equal => continue,
                        other => return other,
                    }
                }
                Ordering::Equal
            }
            other => other,
        }
    }

    fn add(&self, other: &Self) -> Self {
        let len = self.0.len().max(other.0.len());
        let mut limbs = Vec::with_capacity(len + 1);
        let mut carry = 0u64;
        for index in 0..len {
            let left = self.0.get(index).copied().unwrap_or(0) as u64;
            let right = other.0.get(index).copied().unwrap_or(0) as u64;
            let sum = left + right + carry;
            limbs.push(sum as u32);
            carry = sum >> 32;
        }
        if carry != 0 {
            limbs.push(carry as u32);
        }
        let mut value = Self(limbs);
        value.trim();
        value
    }

    fn sub(&self, other: &Self) -> Self {
        debug_assert!(self.cmp(other) != Ordering::Less);
        let mut limbs = Vec::with_capacity(self.0.len());
        let mut borrow = 0i64;
        for (index, limb) in self.0.iter().enumerate() {
            let left = *limb as i64;
            let right = other.0.get(index).copied().unwrap_or(0) as i64;
            let diff = left - right - borrow;
            if diff < 0 {
                limbs.push((diff + (1i64 << 32)) as u32);
                borrow = 1;
            } else {
                limbs.push(diff as u32);
                borrow = 0;
            }
        }
        let mut value = Self(limbs);
        value.trim();
        value
    }

    fn add_mod(&self, other: &Self, modulus: &Self) -> Self {
        let mut sum = self.add(other);
        if sum.cmp(modulus) != Ordering::Less {
            sum = sum.sub(modulus);
        }
        sum
    }

    fn mul_mod(&self, other: &Self, modulus: &Self) -> Self {
        let mut result = Self::zero();
        let mut addend = self.clone();
        for index in 0..other.bit_len() {
            if other.bit(index) {
                result = result.add_mod(&addend, modulus);
            }
            addend = addend.add_mod(&addend, modulus);
        }
        result
    }

    fn to_be_bytes_padded(&self, length: usize) -> Vec<u8> {
        let mut bytes = Vec::new();
        for limb in self.0.iter().rev() {
            bytes.extend_from_slice(&limb.to_be_bytes());
        }
        let first_non_zero = bytes
            .iter()
            .position(|byte| *byte != 0)
            .unwrap_or(bytes.len());
        let bytes = &bytes[first_non_zero..];
        if bytes.len() > length {
            return Vec::new();
        }
        let mut output = vec![0u8; length];
        output[length - bytes.len()..].copy_from_slice(bytes);
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn biguint_arithmetic_and_mod_pow() {
        let modulus = BigUint::from_be_bytes(&[0x01, 0x00, 0x01]);
        let base = BigUint::from_be_bytes(&[0x02]);
        let exponent = BigUint::from_be_bytes(&[0x00, 0x05]);
        assert_eq!(
            mod_pow(&base, &exponent, &modulus).unwrap(),
            BigUint::from_be_bytes(&[32])
        );
        let a = BigUint::from_be_bytes(&[0xff, 0xff, 0xff, 0xff, 0x01]);
        let b = BigUint::from_be_bytes(&[0x01]);
        assert_eq!(
            a.add(&b).to_be_bytes_padded(8),
            vec![0, 0, 0, 0xff, 0xff, 0xff, 0xff, 0x02]
        );
        assert_eq!(
            a.sub(&b).to_be_bytes_padded(5),
            vec![0xff, 0xff, 0xff, 0xff, 0x00]
        );
    }

    const TEST_JWKS: &str = r#"{"keys":[{"kty":"RSA","kid":"test-key","n":"rtvIF9bArlKuFvREEuVcq3Ifs2yR8bm7fTsMuCVWA33jHbJgaoa1cnRtPVmHMo0EL5dM5P-bVVRFTKKIL55PFBmyINDDqHljlqVKtqOPsMPf5TAl6roREum3ZXcw-AgEkhQ4DKkGDHYx-367Qgaa7RScDFMjhM4mF0CrTxXNp8imFMwZavGXWBHq3ZMwPPqPshPHJL_iFtXWWR7rkixOhqisvZE8K2ELtZgF4Rg-MbsgVSUG0aOVracaeFbix5ATe3ZkGi8UQ3Jn9cWz683-qVVY06rvLfNkJbou3LXVGtCa1sI0dxX7uFZBc9RpMKlTYdVw5YuNZLiIHLVwVI7Pbw","e":"AQAB"},{"kty":"RSA","kid":"expired-key","n":"yw4B3s1km5PsTOz6gXAzoMJc5vVhME5Gk6EFh6dQi00UBw1_eJh4fJfursfFQ8flhGvw28Nmgw0lhdvoMeFXLFci9mZeT9IAFik1NjcJgsKj6pH_zKtj_HFZHaZWujxG7f2BrrgDxlCO0Q0jmJA1xBXsNDrgCI-Z9YB-2JvxGZXvhGY7-eemkFrWUH9lwsgUGORNYgs4k_aqTo64OV-oRnnPERPWJhBN6e-8Pt9pEXJBne5QARCNhso64x-F0HrGAluKD8BMZtG_exqsePlIFtusM79ph8ijmZIoP51le7eNigTfFf0BrG7_x3zlyiexE75mfhmWF4JduwgYDVUmjQ","e":"AQAB"}]}"#;
    const VALID_JWT: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6InRlc3Qta2V5In0.eyJzdWIiOiIzMzMzMzMzMy0zMzMzLTMzMzMtMzMzMy0zMzMzMzMzMzMzMzMiLCJpc3MiOiJodHRwczovL2lzc3Vlci50ZXN0IiwiYXVkIjoiZGFkbC1ydW50aW1lIiwiZXhwIjo5OTk5OTk5OTk5LCJpYXQiOjE3MDAwMDAwMDAsImp0aSI6Im9pZGMtanRpLTEifQ.oDAwZF0AR96CJb6n8u6fGxTo0FE3os23lVFI469BdR9SNgX9ohW30xLFz1Woo4e1z9-zgbK7nV-yO5VjHsh-HWZ6-7uTt6l8L2iut881-tT7-Bb0vFtmLBwX1mKMhmMFOjiFPNdUfWs6-KEXsH3S6HAXkvT0MVfC9yo2dy5YcoWzwTFRZ11oU1zH_PKS8DaqXD18d3uDW6sPM2TslVebcjrIQAg-wjkPaSDX78yWrfExpi5_rXTF3l8VjtmCv4yL7EPP6F6RpN74xOdmEPSS2nqcuOT1q6GFuSUe02njnyKAtZ4TrdelznVmaQ2zlaP5B6-NwaEeM7sK-fkdMquV2A";
    const EXPIRED_JWT: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6ImV4cGlyZWQta2V5In0.eyJzdWIiOiIzMzMzMzMzMy0zMzMzLTMzMzMtMzMzMy0zMzMzMzMzMzMzMzMiLCJpc3MiOiJodHRwczovL2lzc3Vlci50ZXN0IiwiYXVkIjoiZGFkbC1ydW50aW1lIiwiZXhwIjoxLCJpYXQiOjF9.M3j_J7LJNwZl4coCYi3E4F2D9lCtWXVeXB1k9c6FBQwv_yOES7VNdmX7CJi2oME7gkCUlVSkb4odbW9u5q8jEvDftETme5VWiBUgjvf_PxyOj1WrMuK-lYxBgobVlDz5bxAb5TTwvqVkmrNC-JQ2m6kuupaQ2fXsHLFsLGIvG7983al88je_l_sfyKQbjBLfqh9CjE0H6QGPNbfdmBnuBQGEsrtk4t5YJQguL-SIZQrZqGpXbpZOoxlww0EiZII-vWsDXEcXpyBSHHVxge1WCNi5nnrQxQbbXvOz-CDdt4_1L-sKVtkj_KPv5TtT2ArKy7Ovwz212aRsMg7mv-E6Cg";

    #[test]
    fn verifies_rs256_jwks_tokens_and_rejects_invalid_claims() {
        let claims = verify_oidc_token(
            VALID_JWT,
            TEST_JWKS,
            Some("https://issuer.test"),
            Some("dadl-runtime"),
        )
        .unwrap();
        assert_eq!(
            claims.actor_id.to_string(),
            "33333333-3333-3333-3333-333333333333"
        );
        assert_eq!(claims.token_id.as_deref(), Some("oidc-jti-1"));
        assert!(verify_oidc_token(VALID_JWT, TEST_JWKS, Some("https://wrong"), None).is_err());
        assert!(verify_oidc_token(VALID_JWT, TEST_JWKS, None, Some("wrong-aud")).is_err());
        assert!(verify_oidc_token(EXPIRED_JWT, TEST_JWKS, None, None).is_err());
        let tampered = format!("{VALID_JWT}x");
        assert!(verify_oidc_token(&tampered, TEST_JWKS, None, None).is_err());
        assert!(verify_rs256_signature(&parse_jwks(TEST_JWKS).unwrap()[0], b"x", b"bad").is_err());
    }
}
