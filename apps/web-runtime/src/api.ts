import type {
  ApplicationModel,
  HistoryPageJson,
  IdentityResponseJson,
  OidcConfigJson,
  OidcTokenResponseJson,
  PageJson,
  QueryBodyJson,
  RecordJson,
  RefreshResponseJson,
} from "./model";

interface ErrorEnvelope {
  error?: {
    code?: string;
    message?: string;
  };
}

export class ApiRequestError extends Error {
  status: number;
  code: string;

  constructor(status: number, code: string, message: string) {
    super(message);
    this.name = "ApiRequestError";
    this.status = status;
    this.code = code;
  }
}

export class DadlApi {
  private baseUrl: string;

  constructor(
    baseUrl: string,
    private getActor: () => string,
    private getToken: () => string = () => "",
  ) {
    this.baseUrl = baseUrl.replace(/\/+$/, "");
  }

  private authHeaders(body?: unknown): Record<string, string> {
    const headers: Record<string, string> = {};
    const token = this.getToken().trim();
    const actor = this.getActor().trim();
    if (token) {
      headers["Authorization"] = `Bearer ${token}`;
    } else if (actor) {
      headers["X-DADL-Actor"] = actor;
    }
    if (body !== undefined) {
      headers["content-type"] = "application/json";
    }
    return headers;
  }

  private async send(
    method: string,
    path: string,
    body?: unknown,
  ): Promise<Response> {
    try {
      return await fetch(`${this.baseUrl}${path}`, {
        method,
        headers: this.authHeaders(body),
        body: body === undefined ? undefined : JSON.stringify(body),
      });
    } catch (error) {
      throw new ApiRequestError(
        0,
        "NETWORK_ERROR",
        error instanceof Error ? error.message : "Network request failed",
      );
    }
  }

  private throwIfNotOk(response: Response, text: string): void {
    if (response.ok) return;
    let payload: unknown = null;
    if (text) {
      try {
        payload = JSON.parse(text);
      } catch {
        payload = null;
      }
    }
    const envelope = payload as ErrorEnvelope | null;
    throw new ApiRequestError(
      response.status,
      envelope?.error?.code ?? `HTTP_${response.status}`,
      envelope?.error?.message ?? response.statusText ?? "Request failed",
    );
  }

  private async request<T>(
    method: string,
    path: string,
    body?: unknown,
  ): Promise<T> {
    const response = await this.send(method, path, body);
    const text = await response.text();
    this.throwIfNotOk(response, text);
    let payload: unknown = null;
    if (text) {
      try {
        payload = JSON.parse(text);
      } catch {
        payload = null;
      }
    }
    return payload as T;
  }

  private async requestText(method: string, path: string): Promise<string> {
    const response = await this.send(method, path);
    const text = await response.text();
    this.throwIfNotOk(response, text);
    return text;
  }

  fetchModel(): Promise<ApplicationModel> {
    return this.request<ApplicationModel>("GET", "/api/model");
  }

  query(entity: string, query: QueryBodyJson): Promise<PageJson> {
    return this.request<PageJson>(
      "POST",
      `/api/entities/${encodeURIComponent(entity)}/query`,
      query,
    );
  }

  list(entity: string, limit = 100, offset = 0): Promise<PageJson> {
    return this.request<PageJson>(
      "GET",
      `/api/entities/${encodeURIComponent(entity)}?limit=${limit}&offset=${offset}`,
    );
  }

  get(entity: string, id: string): Promise<RecordJson> {
    return this.request<RecordJson>(
      "GET",
      `/api/entities/${encodeURIComponent(entity)}/${encodeURIComponent(id)}`,
    );
  }

  create(entity: string, fields: Record<string, unknown>): Promise<RecordJson> {
    return this.request<RecordJson>(
      "POST",
      `/api/entities/${encodeURIComponent(entity)}`,
      { fields },
    );
  }

  update(
    entity: string,
    id: string,
    version: number,
    fields: Record<string, unknown>,
  ): Promise<RecordJson> {
    return this.request<RecordJson>(
      "PATCH",
      `/api/entities/${encodeURIComponent(entity)}/${encodeURIComponent(id)}`,
      { version, fields },
    );
  }

  delete(entity: string, id: string, version: number): Promise<void> {
    return this.request<void>(
      "DELETE",
      `/api/entities/${encodeURIComponent(entity)}/${encodeURIComponent(id)}?version=${version}`,
    );
  }

  history(
    entity: string,
    id: string,
    limit = 50,
    offset = 0,
  ): Promise<HistoryPageJson> {
    return this.request<HistoryPageJson>(
      "GET",
      `/api/entities/${encodeURIComponent(entity)}/${encodeURIComponent(id)}/history?limit=${limit}&offset=${offset}`,
    );
  }

  historyCsv(entity: string, id: string): Promise<string> {
    return this.requestText(
      "GET",
      `/api/entities/${encodeURIComponent(entity)}/${encodeURIComponent(id)}/history?format=csv`,
    );
  }

  refreshTokens(refreshToken: string): Promise<RefreshResponseJson> {
    return this.request<RefreshResponseJson>("POST", "/api/auth/refresh", {
      refresh_token: refreshToken,
    });
  }

  revokeToken(): Promise<void> {
    return this.request<void>("POST", "/api/auth/revoke");
  }

  identity(): Promise<IdentityResponseJson> {
    return this.request<IdentityResponseJson>("GET", "/api/auth/me");
  }

  oidcConfig(): Promise<OidcConfigJson> {
    return this.request<OidcConfigJson>("GET", "/api/auth/oidc/config");
  }

  exchangeOidcCode(
    code: string,
    codeVerifier: string,
    redirectUri: string,
  ): Promise<OidcTokenResponseJson> {
    return this.request<OidcTokenResponseJson>(
      "POST",
      "/api/auth/oidc/exchange",
      {
        code,
        code_verifier: codeVerifier,
        redirect_uri: redirectUri,
      },
    );
  }
}
