import { useEffect, useMemo, useRef, useState } from "react";
import { DadlApi } from "./api";
import { CardPage } from "./CardPage";
import { FormPage } from "./FormPage";
import { TablePage } from "./TablePage";
import { formatError } from "./format";
import type {
  ApplicationModel,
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

export function App({ apiBaseUrl = "" }: { apiBaseUrl?: string }) {
  const [model, setModel] = useState<ApplicationModel | null>(null);
  const [loadingModel, setLoadingModel] = useState(true);
  const [modelError, setModelError] = useState<string | null>(null);
  const [actor, setActor] = useState<string>(initialActor);
  const [actorDraft, setActorDraft] = useState<string>(actor);
  const [token, setToken] = useState<string>(initialToken);
  const [tokenDraft, setTokenDraft] = useState<string>(token);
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

  const applyCredentials = () => {
    const actorValue = actorDraft.trim();
    const tokenValue = tokenDraft.trim();
    setActor(actorValue);
    setToken(tokenValue);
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
    } catch {
      // localStorage may be unavailable in restricted contexts.
    }
  };
  const credentialKey = token ? `token:${token}` : `actor:${actor}`;

  const navigate = (next: ViewRoute) => setRoute(next);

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
          onNavigate={navigate}
        />
      );
    }
  }

  return (
    <div className="app-shell">
      <header className="topbar">
        <h1>{model ? model.application.name : "DADL Web Runtime"}</h1>
        <div className="actor-box">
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
          <button type="button" onClick={applyCredentials}>
            Apply
          </button>
        </div>
      </header>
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
