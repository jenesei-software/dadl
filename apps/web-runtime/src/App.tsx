import { useEffect, useMemo, useRef, useState } from "react";
import type { CSSProperties } from "react";
import { DadlApi } from "./api";
import { CardPage } from "./CardPage";
import { FormPage } from "./FormPage";
import { TablePage } from "./TablePage";
import { formatError } from "./format";
import {
  buildAuthorizationUrl,
  clearOidcSession,
  createPkcePair,
  loadOidcSession,
  randomBase64Url,
  readOidcCallback,
  removeOidcCallbackParams,
  saveOidcSession,
} from "./oidc";
import type {
  ApplicationModel,
  IdentityResponseJson,
  OidcConfigJson,
  ViewThemeMode,
  ViewsModel,
  ViewRoute,
} from "./model";

function initialActor(): string {
  if (typeof window === "undefined") {
    return "";
  }
  const queryActor = new URLSearchParams(window.location.search).get("actor");
  if (queryActor) {
    return queryActor;
  }
  try {
    return window.localStorage.getItem("dadl.actor") ?? "";
  } catch {
    return "";
  }
}

function initialToken(): string {
  if (typeof window === "undefined") {
    return "";
  }
  const queryToken = new URLSearchParams(window.location.search).get("token");
  if (queryToken) {
    return queryToken;
  }
  try {
    return window.localStorage.getItem("dadl.token") ?? "";
  } catch {
    return "";
  }
}

function initialRefreshToken(): string {
  if (typeof window === "undefined") {
    return "";
  }
  const queryRefresh = new URLSearchParams(window.location.search).get(
    "refresh_token",
  );
  if (queryRefresh) {
    return queryRefresh;
  }
  try {
    return window.localStorage.getItem("dadl.refresh_token") ?? "";
  } catch {
    return "";
  }
}

function initialThemePreference(): ViewThemeMode | null {
  if (typeof window === "undefined") return null;
  try {
    const stored = window.localStorage.getItem("dadl.theme");
    if (stored === "light" || stored === "dark" || stored === "system") {
      return stored;
    }
  } catch {
    // localStorage may be unavailable in restricted contexts.
  }
  return null;
}

function viewIds(views: ViewsModel): string[] {
  return Object.keys(views.pages);
}

function findListView(
  views: ViewsModel,
  entity: string,
): string | undefined {
  return Object.entries(views.pages).find(
    ([, page]) => page.type === "table" && page.entity === entity,
  )?.[0];
}

function findCardView(
  views: ViewsModel,
  entity: string,
): string | undefined {
  return Object.entries(views.pages).find(
    ([, page]) => page.type === "card" && page.entity === entity,
  )?.[0];
}

export function App({
  apiBaseUrl = "",
  redirectTo,
}: {
  apiBaseUrl?: string;
  redirectTo?: (url: string) => void;
}) {
  const [model, setModel] = useState<ApplicationModel | null>(null);
  const [loadingModel, setLoadingModel] = useState(true);
  const [modelError, setModelError] = useState<string | null>(null);
  const [actor, setActor] = useState<string>(initialActor);
  const [actorDraft, setActorDraft] = useState<string>(actor);
  const [token, setToken] = useState<string>(initialToken);
  const [tokenDraft, setTokenDraft] = useState<string>(token);
  const [refreshToken, setRefreshToken] =
    useState<string>(initialRefreshToken);
  const [refreshTokenDraft, setRefreshTokenDraft] =
    useState<string>(refreshToken);
  const [credentialError, setCredentialError] = useState<string | null>(null);
  const [oidcConfig, setOidcConfig] = useState<OidcConfigJson | null>(null);
  const [identity, setIdentity] = useState<IdentityResponseJson | null>(null);
  const [themePreference, setThemePreference] =
    useState<ViewThemeMode | null>(initialThemePreference);
  const [systemDark, setSystemDark] = useState(false);
  const [route, setRoute] = useState<ViewRoute | null>(null);
  const actorRef = useRef(actor);
  actorRef.current = actor;
  const tokenRef = useRef(token);
  tokenRef.current = token;

  const api = useMemo(
    () => new DadlApi(apiBaseUrl, () => actorRef.current, () => tokenRef.current),
    [apiBaseUrl],
  );

  useEffect(() => {
    if (
      typeof window === "undefined" ||
      typeof window.matchMedia !== "function"
    ) {
      return;
    }
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    setSystemDark(media.matches);
    const onChange = () => setSystemDark(media.matches);
    media.addEventListener?.("change", onChange);
    return () => media.removeEventListener?.("change", onChange);
  }, []);

  useEffect(() => {
    let cancelled = false;
    api
      .identity()
      .then((response) => {
        if (!cancelled) setIdentity(response);
      })
      .catch(() => {
        if (!cancelled) setIdentity(null);
      });
    return () => {
      cancelled = true;
    };
  }, [api, actor, token]);

  useEffect(() => {
    let cancelled = false;
    setLoadingModel(true);
    setModelError(null);
    api
      .fetchModel()
      .then((loaded) => {
        if (cancelled) return;
        setModel(loaded);
        const views = loaded.views;
        if (views && viewIds(views).length > 0) {
          const defaultPage = views.pages[views.default]
            ? views.default
            : viewIds(views)[0];
          setRoute({ pageId: defaultPage });
        } else {
          setRoute(null);
        }
      })
      .catch((error: unknown) => {
        if (cancelled) return;
        setModelError(formatError(error));
        setModel(null);
      })
      .finally(() => {
        if (!cancelled) setLoadingModel(false);
      });
    return () => {
      cancelled = true;
    };
  }, [api]);

  useEffect(() => {
    let cancelled = false;
    api
      .oidcConfig()
      .then((config) => {
        if (!cancelled) {
          setOidcConfig(config.enabled ? config : null);
        }
      })
      .catch(() => {
        if (!cancelled) {
          setOidcConfig(null);
        }
      });

    const callback = readOidcCallback();
    if (callback) {
      removeOidcCallbackParams();
      if (callback.error) {
        clearOidcSession();
        setCredentialError(
          `OIDC login failed: ${callback.errorDescription ?? callback.error}`,
        );
      } else {
        const session = loadOidcSession();
        clearOidcSession();
        if (!session || !callback.code || callback.state !== session.state) {
          setCredentialError(
            "OIDC login failed: invalid or missing login state",
          );
        } else {
          api
            .exchangeOidcCode(
              callback.code,
              session.verifier,
              session.redirectUri,
            )
            .then((tokens) => {
              const refresh = tokens.refresh_token ?? "";
              setToken(tokens.access_token);
              setTokenDraft(tokens.access_token);
              setRefreshToken(refresh);
              setRefreshTokenDraft(refresh);
              setCredentialError(null);
              try {
                window.localStorage.setItem("dadl.token", tokens.access_token);
                if (refresh) {
                  window.localStorage.setItem("dadl.refresh_token", refresh);
                } else {
                  window.localStorage.removeItem("dadl.refresh_token");
                }
              } catch {
                // localStorage may be unavailable in restricted contexts.
              }
            })
            .catch((error: unknown) => {
              setCredentialError(formatError(error));
            });
        }
      }
    }
    return () => {
      cancelled = true;
    };
  }, [api]);

  const signInWithOidc = async () => {
    if (!oidcConfig?.enabled) return;
    setCredentialError(null);
    try {
      const { verifier, challenge } = await createPkcePair();
      const state = randomBase64Url(16);
      saveOidcSession({
        state,
        verifier,
        redirectUri: oidcConfig.redirect_uri ?? "",
      });
      const url = buildAuthorizationUrl(oidcConfig, state, challenge);
      if (redirectTo) {
        redirectTo(url);
      } else {
        window.location.assign(url);
      }
    } catch (error) {
      setCredentialError(formatError(error));
    }
  };

  const applyCredentials = () => {
    const actorValue = actorDraft.trim();
    const tokenValue = tokenDraft.trim();
    const refreshValue = refreshTokenDraft.trim();
    setActor(actorValue);
    setToken(tokenValue);
    setRefreshToken(refreshValue);
    setCredentialError(null);
    try {
      if (actorValue) {
        window.localStorage.setItem("dadl.actor", actorValue);
      } else {
        window.localStorage.removeItem("dadl.actor");
      }
      if (tokenValue) {
        window.localStorage.setItem("dadl.token", tokenValue);
      } else {
        window.localStorage.removeItem("dadl.token");
      }
      if (refreshValue) {
        window.localStorage.setItem("dadl.refresh_token", refreshValue);
      } else {
        window.localStorage.removeItem("dadl.refresh_token");
      }
    } catch {
      // localStorage may be unavailable in restricted contexts.
    }
  };
  const refreshSession = async () => {
    const candidate = refreshTokenDraft.trim();
    if (!candidate) {
      setCredentialError("Refresh token is required");
      return;
    }
    setCredentialError(null);
    try {
      const refreshed = await api.refreshTokens(candidate);
      setToken(refreshed.access_token);
      setTokenDraft(refreshed.access_token);
      setRefreshToken(refreshed.refresh_token);
      setRefreshTokenDraft(refreshed.refresh_token);
      try {
        window.localStorage.setItem("dadl.token", refreshed.access_token);
        window.localStorage.setItem(
          "dadl.refresh_token",
          refreshed.refresh_token,
        );
      } catch {
        // localStorage may be unavailable in restricted contexts.
      }
    } catch (error) {
      setCredentialError(formatError(error));
    }
  };
  const signOut = async () => {
    setCredentialError(null);
    clearOidcSession();
    if (token.trim()) {
      try {
        await api.revokeToken();
      } catch (error) {
        setCredentialError(formatError(error));
      }
    }
    setActor("");
    setActorDraft("");
    setToken("");
    setTokenDraft("");
    setRefreshToken("");
    setRefreshTokenDraft("");
    try {
      window.localStorage.removeItem("dadl.actor");
      window.localStorage.removeItem("dadl.token");
      window.localStorage.removeItem("dadl.refresh_token");
    } catch {
      // localStorage may be unavailable in restricted contexts.
    }
  };
  const credentialKey = token ? `token:${token}` : `actor:${actor}`;

  const navigate = (next: ViewRoute) => setRoute(next);
  const themeMode: ViewThemeMode =
    themePreference ?? model?.views?.theme?.mode ?? "system";
  const resolvedTheme =
    themeMode === "system" ? (systemDark ? "dark" : "light") : themeMode;
  const themeStyle: Record<string, string> = {};
  for (const [token, value] of Object.entries(
    model?.views?.theme?.tokens ?? {},
  )) {
    themeStyle[`--dadl-${token}`] = value;
  }

  const views = model?.views;
  let content;

  if (loadingModel) {
    content = <p>Loading model…</p>;
  } else if (modelError) {
    content = (
      <div className="error-banner" role="alert">
        {modelError}
      </div>
    );
  } else if (!model) {
    content = (
      <div className="error-banner" role="alert">
        No model loaded
      </div>
    );
  } else if (!views || viewIds(views).length === 0) {
    content = (
      <div className="info-banner">
        This model does not declare any views. Add a <code>views</code> section
        to enable the web runtime.
      </div>
    );
  } else {
    const routePageId =
      route?.pageId && views.pages[route.pageId]
        ? route.pageId
        : views.pages[views.default]
          ? views.default
          : viewIds(views)[0];
    const page = views.pages[routePageId];
    const defaultView = routePageId;
    if (!page) {
      content = (
        <div className="error-banner" role="alert">
          View page `{routePageId}` is not defined.
        </div>
      );
    } else if (page.type === "table") {
      content = (
        <TablePage
          key={`table:${routePageId}:${credentialKey}`}
          api={api}
          model={model}
          page={page}
          actor={actor}
          identity={identity}
          defaultView={defaultView}
          onNavigate={navigate}
        />
      );
    } else if (page.type === "card") {
      content = (
        <CardPage
          key={`card:${routePageId}:${route?.recordId ?? ""}:${credentialKey}`}
          api={api}
          page={page}
          recordId={route?.recordId}
          actor={actor}
          identity={identity}
          components={views.components ?? {}}
          fallbackView={
            findListView(views, page.entity) ??
            (views.pages[views.default] ? views.default : routePageId)
          }
          onNavigate={navigate}
        />
      );
    } else {
      const mode = route?.mode ?? (route?.recordId ? "edit" : "create");
      content = (
        <FormPage
          key={`form:${routePageId}:${route?.recordId ?? "new"}:${mode}:${credentialKey}`}
          api={api}
          model={model}
          page={page}
          recordId={route?.recordId}
          mode={mode}
          actor={actor}
          defaultView={views.pages[views.default] ? views.default : routePageId}
          successView={findCardView(views, page.entity)}
          identity={identity}
          components={views.components ?? {}}
          onNavigate={navigate}
        />
      );
    }
  }

  return (
    <div
      className="app-shell"
      data-theme={resolvedTheme}
      style={themeStyle as CSSProperties}
    >
      <header className="topbar">
        <h1>{model ? model.application.name : "DADL Web Runtime"}</h1>
        <div className="actor-box">
          {identity?.permissions_enabled && (
            <span className="role-hint">
              {identity.authenticated && identity.role
                ? `Role: ${identity.role}`
                : "Role: not signed in"}
            </span>
          )}
          <label htmlFor="theme-select">Theme</label>
          <select
            id="theme-select"
            aria-label="Theme"
            value={themeMode}
            onChange={(event) => {
              const next = event.target.value as ViewThemeMode;
              setThemePreference(next);
              try {
                window.localStorage.setItem("dadl.theme", next);
              } catch {
                // localStorage may be unavailable in restricted contexts.
              }
            }}
          >
            <option value="system">System</option>
            <option value="light">Light</option>
            <option value="dark">Dark</option>
          </select>
          <label htmlFor="actor-input">Actor (UUID)</label>
          <input
            id="actor-input"
            type="text"
            value={actorDraft}
            placeholder="X-DADL-Actor UUID"
            onChange={(event) => setActorDraft(event.target.value)}
          />
          <label htmlFor="token-input">Bearer token</label>
          <input
            id="token-input"
            type="password"
            value={tokenDraft}
            placeholder="Authorization: Bearer ..."
            onChange={(event) => setTokenDraft(event.target.value)}
          />
          <label htmlFor="refresh-token-input">Refresh token</label>
          <input
            id="refresh-token-input"
            type="password"
            value={refreshTokenDraft}
            placeholder="Refresh token"
            onChange={(event) => setRefreshTokenDraft(event.target.value)}
          />
          {oidcConfig?.enabled && (
            <button type="button" onClick={() => void signInWithOidc()}>
              Sign in with OIDC
            </button>
          )}
          <button type="button" onClick={applyCredentials}>
            Apply
          </button>
          <button type="button" onClick={() => void refreshSession()}>
            Refresh
          </button>
          <button type="button" onClick={() => void signOut()}>
            Sign out
          </button>
        </div>
      </header>
      {credentialError && (
        <div className="error-banner" role="alert">
          {credentialError}
        </div>
      )}
      <div className="workspace">
        <aside className="sidebar" aria-label="Navigation">
          {(views?.navigation ?? []).map((item) => {
            const active = route?.pageId === item.view;
            return (
              <button
                key={`${item.label}:${item.view}`}
                type="button"
                className={active ? "active" : ""}
                onClick={() => navigate({ pageId: item.view })}
              >
                {item.label}
              </button>
            );
          })}
        </aside>
        <main className="content">{content}</main>
      </div>
    </div>
  );
}
