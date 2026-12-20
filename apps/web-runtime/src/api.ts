import type {
  ApplicationModel,
  PageJson,
  QueryBodyJson,
  RecordJson,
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

  private async request<T>(
    method: string,
    path: string,
    body?: unknown,
  ): Promise<T> {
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
    let response: Response;
    try {
      response = await fetch(`${this.baseUrl}${path}`, {
        method,
        headers,
        body: body === undefined ? undefined : JSON.stringify(body),
      });
    } catch (error) {
      throw new ApiRequestError(
        0,
        "NETWORK_ERROR",
        error instanceof Error ? error.message : "Network request failed",
      );
    }
    const text = await response.text();
    let payload: unknown = null;
    if (text) {
      try {
        payload = JSON.parse(text);
      } catch {
        payload = null;
      }
    }
    if (!response.ok) {
      const envelope = payload as ErrorEnvelope | null;
      throw new ApiRequestError(
        response.status,
        envelope?.error?.code ?? `HTTP_${response.status}`,
        envelope?.error?.message ?? response.statusText ?? "Request failed",
      );
    }
    return payload as T;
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
}
