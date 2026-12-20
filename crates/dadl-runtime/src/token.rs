use crate::error::RuntimeError;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

const TOKEN_PREFIX: &str = "dadl1";
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

pub(crate) const TOKEN_TYPE_ACCESS: &str = "access";
pub(crate) const TOKEN_TYPE_REFRESH: &str = "refresh";

#[derive(Debug, Clone)]
pub(crate) struct TokenClaims {
    pub(crate) actor_id: Uuid,
    pub(crate) token_id: Option<String>,
    pub(crate) token_type: String,
}

pub(crate) fn base64url_encode(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let first = chunk[0];
        let second = chunk.get(1).copied().unwrap_or(0);
        let third = chunk.get(2).copied().unwrap_or(0);
        output.push(ALPHABET[(first >> 2) as usize] as char);
        output.push(ALPHABET[(((first & 0x03) << 4) | (second >> 4)) as usize] as char);
        if chunk.len() >= 2 {
            output.push(ALPHABET[(((second & 0x0f) << 2) | (third >> 6)) as usize] as char);
        }
        if chunk.len() == 3 {
            output.push(ALPHABET[(third & 0x3f) as usize] as char);
        }
    }
    output
}

pub(crate) fn base64url_decode(text: &str) -> Option<Vec<u8>> {
    let bytes = text.as_bytes();
    if bytes.len() % 4 == 1 {
        return None;
    }
    let value_of = |byte: u8| -> Option<u8> {
        Some(match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        })
    };
    let mut output = Vec::with_capacity(bytes.len() / 4 * 3);
    let mut index = 0;
    while index < bytes.len() {
        let remaining = bytes.len() - index;
        let first = value_of(bytes[index])?;
        let second = value_of(bytes[index + 1])?;
        output.push((first << 2) | (second >> 4));
        if remaining >= 3 {
            let third = value_of(bytes[index + 2])?;
            output.push(((second & 0x0f) << 4) | (third >> 2));
            if remaining >= 4 {
                let fourth = value_of(bytes[index + 3])?;
                output.push(((third & 0x03) << 6) | fourth);
            }
        }
        index += 4;
    }
    Some(output)
}

fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut block = [0u8; 64];
    if key.len() > 64 {
        let digest = Sha256::digest(key);
        for (slot, byte) in block.iter_mut().take(32).zip(digest.iter()) {
            *slot = *byte;
        }
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let mut inner_pad = [0x36u8; 64];
    let mut outer_pad = [0x5cu8; 64];
    for index in 0..64 {
        inner_pad[index] ^= block[index];
        outer_pad[index] ^= block[index];
    }
    let mut inner = Sha256::new();
    inner.update(inner_pad);
    inner.update(message);
    let inner_digest = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(outer_pad);
    outer.update(inner_digest);
    let digest = outer.finalize();
    let mut output = [0u8; 32];
    for (slot, byte) in output.iter_mut().zip(digest.iter()) {
        *slot = *byte;
    }
    output
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut difference = 0u8;
    for (a, b) in left.iter().zip(right.iter()) {
        difference |= a ^ b;
    }
    difference == 0
}

pub(crate) fn unix_now() -> Result<u64, String> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .map_err(|error| format!("system clock is before Unix epoch: {error}"))
}

fn issue_token(
    secret: &str,
    actor_id: Uuid,
    ttl_seconds: Option<u64>,
    token_type: &str,
) -> Result<String, RuntimeError> {
    if secret.is_empty() {
        return Err(RuntimeError::Config(
            "token secret must not be empty".to_string(),
        ));
    }
    let now = unix_now().map_err(RuntimeError::Config)?;
    let mut payload = Map::new();
    payload.insert("sub".to_string(), json!(actor_id.to_string()));
    payload.insert("iat".to_string(), json!(now));
    payload.insert("jti".to_string(), json!(Uuid::new_v4().to_string()));
    payload.insert("typ".to_string(), json!(token_type));
    if let Some(ttl) = ttl_seconds {
        payload.insert("exp".to_string(), json!(now.saturating_add(ttl)));
    }
    let payload_json = serde_json::to_string(&Value::Object(payload)).map_err(|error| {
        RuntimeError::Config(format!("cannot serialize token payload: {error}"))
    })?;
    let unsigned = format!(
        "{TOKEN_PREFIX}.{}",
        base64url_encode(payload_json.as_bytes())
    );
    let signature = hmac_sha256(secret.as_bytes(), unsigned.as_bytes());
    Ok(format!("{unsigned}.{}", base64url_encode(&signature)))
}

/// Issue a signed bearer access token for an actor UUID.
///
/// `ttl_seconds` adds an `exp` claim (`now + ttl`); `Some(0)` produces an immediately
/// expired token. `None` omits expiry.
pub fn issue_actor_token(
    secret: &str,
    actor_id: Uuid,
    ttl_seconds: Option<u64>,
) -> Result<String, RuntimeError> {
    issue_token(secret, actor_id, ttl_seconds, TOKEN_TYPE_ACCESS)
}

/// Issue a signed refresh token for an actor UUID. Refresh tokens can only be
/// exchanged at `POST /api/auth/refresh` and are rejected on entity endpoints.
pub fn issue_refresh_token(
    secret: &str,
    actor_id: Uuid,
    ttl_seconds: Option<u64>,
) -> Result<String, RuntimeError> {
    issue_token(secret, actor_id, ttl_seconds, TOKEN_TYPE_REFRESH)
}

pub(crate) fn verify_token(secret: &str, token: &str) -> Result<TokenClaims, String> {
    if secret.is_empty() {
        return Err("token secret is not configured".to_string());
    }
    let mut parts = token.split('.');
    let Some(prefix) = parts.next() else {
        return Err("malformed token".to_string());
    };
    let Some(payload_part) = parts.next() else {
        return Err("malformed token".to_string());
    };
    let Some(signature_part) = parts.next() else {
        return Err("malformed token".to_string());
    };
    if parts.next().is_some() || prefix != TOKEN_PREFIX {
        return Err("malformed token".to_string());
    }
    let signature = base64url_decode(signature_part)
        .ok_or_else(|| "token signature is not valid base64url".to_string())?;
    let unsigned = format!("{prefix}.{payload_part}");
    let expected = hmac_sha256(secret.as_bytes(), unsigned.as_bytes());
    if !constant_time_eq(&signature, &expected) {
        return Err("invalid token signature".to_string());
    }
    let payload_bytes = base64url_decode(payload_part)
        .ok_or_else(|| "token payload is not valid base64url".to_string())?;
    let payload: Value = serde_json::from_slice(&payload_bytes)
        .map_err(|_| "token payload is not valid JSON".to_string())?;
    let subject = payload
        .get("sub")
        .and_then(Value::as_str)
        .ok_or_else(|| "token is missing `sub`".to_string())?;
    let actor_id =
        Uuid::parse_str(subject).map_err(|_| "token `sub` must be a UUID".to_string())?;
    let now = unix_now()?;
    if let Some(exp) = payload.get("exp") {
        let exp = exp
            .as_u64()
            .ok_or_else(|| "token `exp` must be an integer".to_string())?;
        if exp <= now {
            return Err("token has expired".to_string());
        }
    }
    let token_id = match payload.get("jti") {
        Some(value) => Some(
            value
                .as_str()
                .ok_or_else(|| "token `jti` must be a string".to_string())?
                .to_string(),
        ),
        None => None,
    };
    let token_type = match payload.get("typ") {
        Some(value) => value
            .as_str()
            .ok_or_else(|| "token `typ` must be a string".to_string())?
            .to_string(),
        None => TOKEN_TYPE_ACCESS.to_string(),
    };
    Ok(TokenClaims {
        actor_id,
        token_id,
        token_type,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64url_round_trips_without_padding() {
        for bytes in [b"".as_slice(), b"a", b"ab", b"abc", b"hello world"] {
            let encoded = base64url_encode(bytes);
            assert!(!encoded.contains('='));
            assert_eq!(base64url_decode(&encoded).as_deref(), Some(bytes));
        }
        assert!(base64url_decode("a").is_none());
        assert!(base64url_decode("!!!!").is_none());
    }

    #[test]
    fn tokens_verify_and_reject_tampering_and_expiry() {
        let actor = Uuid::new_v4();
        let token = issue_actor_token("secret", actor, Some(60)).unwrap();
        let claims = verify_token("secret", &token).unwrap();
        assert_eq!(claims.actor_id, actor);
        assert!(claims.token_id.is_some());
        assert_eq!(claims.token_type, "access");
        assert!(verify_token("other", &token).is_err());
        assert!(verify_token("secret", &format!("{token}x")).is_err());
        let expired = issue_actor_token("secret", actor, Some(0)).unwrap();
        assert!(verify_token("secret", &expired).is_err());
        let no_expiry = issue_actor_token("secret", actor, None).unwrap();
        assert_eq!(verify_token("secret", &no_expiry).unwrap().actor_id, actor);
        assert!(issue_actor_token("", actor, None).is_err());

        let refresh = issue_refresh_token("secret", actor, Some(60)).unwrap();
        assert_eq!(
            verify_token("secret", &refresh).unwrap().token_type,
            "refresh"
        );
        assert_ne!(
            verify_token("secret", &token).unwrap().token_id,
            verify_token(
                "secret",
                &issue_actor_token("secret", actor, Some(60)).unwrap()
            )
            .unwrap()
            .token_id
        );
    }
}
