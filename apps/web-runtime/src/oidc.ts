import type { OidcConfigJson } from "./model";

const SESSION_KEY = "dadl.oidc.session";

export interface OidcSession {
  state: string;
  verifier: string;
  redirectUri: string;
}

export interface OidcCallbackParams {
  code?: string;
  state?: string;
  error?: string;
  errorDescription?: string;
}

function base64Url(bytes: Uint8Array): string {
  let binary = "";
  for (const byte of bytes) {
    binary += String.fromCharCode(byte);
  }
  return window
    .btoa(binary)
    .replace(/\+/g, "-")
    .replace(/\//g, "_")
    .replace(/=+$/g, "");
}

export function randomBase64Url(byteLength = 32): string {
  const bytes = new Uint8Array(byteLength);
  window.crypto.getRandomValues(bytes);
  return base64Url(bytes);
}

export async function createPkcePair(): Promise<{
  verifier: string;
  challenge: string;
}> {
  if (!window.crypto?.subtle) {
    throw new Error("OIDC login requires Web Crypto SHA-256 support");
  }
  const verifier = randomBase64Url(32);
  const digest = await window.crypto.subtle.digest(
    "SHA-256",
    new TextEncoder().encode(verifier),
  );
  return { verifier, challenge: base64Url(new Uint8Array(digest)) };
}

export function buildAuthorizationUrl(
  config: OidcConfigJson,
  state: string,
  challenge: string,
): string {
  if (!config.authorization_endpoint || !config.client_id || !config.redirect_uri) {
    throw new Error("OIDC login configuration is incomplete");
  }
  const url = new URL(config.authorization_endpoint);
  url.searchParams.set("response_type", config.response_type ?? "code");
  url.searchParams.set("client_id", config.client_id);
  url.searchParams.set("redirect_uri", config.redirect_uri);
  url.searchParams.set("scope", config.scopes ?? "openid profile email");
  url.searchParams.set("state", state);
  url.searchParams.set("code_challenge", challenge);
  url.searchParams.set(
    "code_challenge_method",
    config.code_challenge_method ?? "S256",
  );
  return url.toString();
}

export function saveOidcSession(session: OidcSession): void {
  try {
    window.sessionStorage.setItem(SESSION_KEY, JSON.stringify(session));
  } catch {
    // sessionStorage may be unavailable in restricted contexts.
  }
}

export function loadOidcSession(): OidcSession | null {
  let raw: string | null = null;
  try {
    raw = window.sessionStorage.getItem(SESSION_KEY);
  } catch {
    return null;
  }
  if (!raw) return null;
  try {
    const value = JSON.parse(raw) as Partial<OidcSession>;
    if (
      typeof value.state === "string" &&
      typeof value.verifier === "string" &&
      typeof value.redirectUri === "string"
    ) {
      return {
        state: value.state,
        verifier: value.verifier,
        redirectUri: value.redirectUri,
      };
    }
  } catch {
    // Ignore malformed session state.
  }
  return null;
}

export function clearOidcSession(): void {
  try {
    window.sessionStorage.removeItem(SESSION_KEY);
  } catch {
    // sessionStorage may be unavailable in restricted contexts.
  }
}

export function readOidcCallback(
  search: string = window.location.search,
): OidcCallbackParams | null {
  const params = new URLSearchParams(search);
  if (
    !params.has("code") &&
    !params.has("state") &&
    !params.has("error") &&
    !params.has("iss")
  ) {
    return null;
  }
  return {
    code: params.get("code") ?? undefined,
    state: params.get("state") ?? undefined,
    error: params.get("error") ?? undefined,
    errorDescription: params.get("error_description") ?? undefined,
  };
}

export function removeOidcCallbackParams(): void {
  const url = new URL(window.location.href);
  for (const key of [
    "code",
    "state",
    "error",
    "error_description",
    "iss",
    "session_state",
  ]) {
    url.searchParams.delete(key);
  }
  const search = url.searchParams.toString();
  window.history.replaceState(
    {},
    "",
    `${url.pathname}${search ? `?${search}` : ""}${url.hash}`,
  );
}
