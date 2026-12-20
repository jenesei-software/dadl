import type {
  CheckResponse,
  CompleteResponse,
  EvalResponse,
  GraphResponse,
  MigrationApplyResponse,
  MigrationPreviewResponse,
  ModelFormat,
  TemplatesResponse,
  TraceResponse,
} from "./model";

interface ErrorEnvelope {
  error?: {
    code?: string;
    message?: string;
  };
}

export class StudioApiError extends Error {
  status: number;
  code: string;

  constructor(status: number, code: string, message: string) {
    super(message);
    this.name = "StudioApiError";
    this.status = status;
    this.code = code;
  }
}

export function formatError(error: unknown): string {
  if (error instanceof StudioApiError) {
    return `${error.code}: ${error.message}`;
  }
  if (error instanceof Error) {
    return error.message;
  }
  return String(error);
}

export class StudioApi {
  private baseUrl: string;

  constructor(baseUrl: string) {
    this.baseUrl = baseUrl.replace(/\/+$/, "");
  }

  private async request<T>(
    method: string,
    path: string,
    body?: unknown,
  ): Promise<T> {
    const headers: Record<string, string> = {};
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
      throw new StudioApiError(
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
      throw new StudioApiError(
        response.status,
        envelope?.error?.code ?? `HTTP_${response.status}`,
        envelope?.error?.message ?? response.statusText ?? "Request failed",
      );
    }
    return payload as T;
  }

  templates(): Promise<TemplatesResponse> {
    return this.request<TemplatesResponse>("GET", "/api/dev/templates");
  }

  check(source: string, format: ModelFormat): Promise<CheckResponse> {
    return this.request<CheckResponse>("POST", "/api/dev/check", {
      source,
      format,
    });
  }

  graph(source: string, format: ModelFormat): Promise<GraphResponse> {
    return this.request<GraphResponse>("POST", "/api/dev/graph", {
      source,
      format,
    });
  }

  evaluate(
    source: string,
    format: ModelFormat,
    entity: string,
    expression: string,
    context: Record<string, unknown>,
  ): Promise<EvalResponse> {
    return this.request<EvalResponse>("POST", "/api/dev/eval", {
      source,
      format,
      entity,
      expression,
      context,
    });
  }

  complete(
    source: string,
    format: ModelFormat,
    line: number,
    column: number,
  ): Promise<CompleteResponse> {
    return this.request<CompleteResponse>("POST", "/api/dev/complete", {
      source,
      format,
      line,
      column,
    });
  }

  trace(
    source: string,
    format: ModelFormat,
    entity: string,
    context: Record<string, unknown>,
  ): Promise<TraceResponse> {
    return this.request<TraceResponse>("POST", "/api/dev/trace", {
      source,
      format,
      entity,
      context,
    });
  }

  previewMigration(
    source: string,
    format: ModelFormat,
    backfills: Record<string, unknown>,
  ): Promise<MigrationPreviewResponse> {
    return this.request<MigrationPreviewResponse>(
      "POST",
      "/api/dev/migrate/preview",
      { source, format, backfills },
    );
  }

  applyMigration(
    source: string,
    format: ModelFormat,
    backfills: Record<string, unknown>,
    allowDestructive: boolean,
  ): Promise<MigrationApplyResponse> {
    return this.request<MigrationApplyResponse>(
      "POST",
      "/api/dev/migrate/apply",
      {
        source,
        format,
        backfills,
        allow_destructive: allowDestructive,
      },
    );
  }
}
