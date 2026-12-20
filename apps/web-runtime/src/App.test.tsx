import { cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import type {
  ApplicationModel,
  CardPageModel,
  EntityModel,
  FieldModel,
  FormPageModel,
  IdentityResponseJson,
  QueryFilterJson,
  RecordJson,
  ViewPageModel,
} from "./model";

function field(
  id: string,
  type: FieldModel["type"],
  extra: Partial<FieldModel> = {},
): FieldModel {
  return { id, type, required: false, unique: false, ...extra };
}

function model(includeViews = true): ApplicationModel {
  const issueEntity: EntityModel = {
    id: "entity:issue",
    fields: {
      title: field("field:issue.title", "string", { required: true }),
      status: field("field:issue.status", "enum", {
        values: ["open", "in_progress", "done"],
      }),
      resolution: field("field:issue.resolution", "string"),
      assignee: field("field:issue.assignee", "reference", { target: "user" }),
      display: field("field:issue.display", "string", { computed: "title" }),
      assignee_label: field("field:issue.assignee_label", "string", {
        computed: "assignee.name",
      }),
    },
  };
  const userEntity: EntityModel = {
    id: "entity:user",
    fields: {
      name: field("field:user.name", "string", { required: true }),
      email: field("field:user.email", "email"),
    },
  };
  const pages: Record<string, ViewPageModel> = {
    issue_list: {
      type: "table",
      entity: "issue",
      title: "Issues",
      columns: [
        { field: "title" },
        { field: "status" },
        { field: "display" },
        {
          field: "resolution",
          visible_when: { field: "status", op: "eq", value: "done" },
        },
      ],
      filters: [
        {
          field: "status",
          label: "Status",
          operators: ["eq", "ne", "in", "isnull"],
        },
        { field: "title", label: "Title", operators: ["eq", "ne"] },
      ],
      actions: [
        { kind: "create", label: "New Issue", view: "issue_form" },
        { kind: "view", label: "Open", view: "issue_detail" },
        { kind: "edit", label: "Edit", view: "issue_form" },
        {
          kind: "delete",
          label: "Delete",
          visible_when: { field: "status", op: "ne", value: "done" },
        },
      ],
    },
    issue_form: {
      type: "form",
      entity: "issue",
      title: "Issue Form",
      fields: [
        { field: "title" },
        { field: "assignee", label: "Assignee" },
        { field: "status" },
        {
          field: "resolution",
          visible_when: { field: "status", op: "eq", value: "done" },
        },
      ],
      submit_label: "Save Issue",
      cancel_view: "issue_list",
    },
    issue_detail: {
      type: "card",
      entity: "issue",
      title: "Issue Detail",
      fields: [
        { field: "title" },
        { field: "status" },
        { field: "display" },
        {
          field: "resolution",
          visible_when: { field: "status", op: "eq", value: "done" },
        },
      ],
      actions: [
        { kind: "edit", label: "Edit", view: "issue_form" },
        {
          kind: "delete",
          label: "Delete",
          visible_when: { field: "status", op: "ne", value: "done" },
        },
        { kind: "back", label: "Back", view: "issue_list" },
      ],
    },
    user_list: {
      type: "table",
      entity: "user",
      title: "Users",
      columns: [{ field: "name" }, { field: "email" }],
      actions: [
        { kind: "create", label: "New User", view: "user_form" },
        { kind: "edit", label: "Edit", view: "user_form" },
      ],
    },
    user_form: {
      type: "form",
      entity: "user",
      title: "User Form",
      fields: [{ field: "name" }, { field: "email" }],
      submit_label: "Save User",
      cancel_view: "user_list",
    },
  };
  return {
    version: 1,
    application: { id: "web-test", name: "Web Test App" },
    entities: { issue: issueEntity, user: userEntity },
    permissions: { user_entity: "user" },
    views: includeViews
      ? {
          default: "issue_list",
          navigation: [
            { label: "Issues", view: "issue_list" },
            { label: "Users", view: "user_list" },
          ],
          pages,
        }
      : undefined,
  };
}

function issueRecord(
  id: string,
  title: string,
  status: string,
  resolution: string | null,
): RecordJson {
  return {
    id,
    version: 1,
    extra: {},
    fields: {
      title,
      status,
      resolution,
      assignee: null,
    },
    computed: {
      display: `${title} [${status}]`,
      assignee_label: "Unassigned",
    },
  };
}

function recompute(entity: string, fields: Record<string, unknown>) {
  if (entity !== "issue") return {};
  const title = String(fields.title ?? "");
  const status = String(fields.status ?? "open");
  return {
    display: `${title} [${status}]`,
    assignee_label: "Unassigned",
  };
}

function matchesFilter(record: RecordJson, filter: QueryFilterJson): boolean {
  const value = { ...record.fields, ...record.computed }[filter.field];
  switch (filter.op) {
    case "eq":
      return value === filter.value;
    case "ne":
      return value !== filter.value;
    case "in":
      return Array.isArray(filter.value) && filter.value.includes(value);
    case "isnull":
      return filter.value
        ? value === null || value === undefined
        : value !== null && value !== undefined;
    case "lt":
      return Number(value) < Number(filter.value);
    case "lte":
      return Number(value) <= Number(filter.value);
    case "gt":
      return Number(value) > Number(filter.value);
    case "gte":
      return Number(value) >= Number(filter.value);
  }
}

function jsonResponse(status: number, body?: unknown): Response {
  const text = body === undefined ? "" : JSON.stringify(body);
  return {
    ok: status >= 200 && status < 300,
    status,
    statusText: "",
    text: async () => text,
  } as Response;
}

function errorResponse(status: number, code: string, message: string): Response {
  return jsonResponse(status, { error: { code, message } });
}

function textResponse(status: number, text: string): Response {
  return {
    ok: status >= 200 && status < 300,
    status,
    statusText: "",
    text: async () => text,
  } as Response;
}

interface Call {
  method: string;
  path: string;
  search: string;
  actor: string | null;
  authorization: string | null;
  body: unknown;
}

class FakeApi {
  model: ApplicationModel;
  records: Record<string, RecordJson[]>;
  calls: Call[] = [];
  nextId = 1;
  oidcEnabled = false;
  exchangeCalls = 0;
  identity: IdentityResponseJson | null = null;

  constructor(includeViews = true, seedCount?: number) {
    this.model = model(includeViews);
    const issues: RecordJson[] = [
      issueRecord("issue-1", "Open bug", "open", null),
      issueRecord("issue-2", "Done bug", "done", "done"),
    ];
    if (seedCount) {
      issues.length = 0;
      for (let index = 1; index <= seedCount; index += 1) {
        issues.push(
          issueRecord(
            `issue-bulk-${index}`,
            `Bulk ${String(index).padStart(2, "0")}`,
            "open",
            null,
          ),
        );
      }
    }
    this.records = {
      issue: issues,
      user: [
        {
          id: "user-1",
          version: 1,
          extra: {},
          fields: { name: "Alice", email: "alice@example.com" },
          computed: {},
        },
      ],
    };
  }

  handler = async (
    input: RequestInfo | URL,
    init?: RequestInit,
  ): Promise<Response> => {
    const url = new URL(String(input), "http://localhost");
    const method = (init?.method ?? "GET").toUpperCase();
    const headers = (init?.headers ?? {}) as Record<string, string>;
    const actor = headers["X-DADL-Actor"] ?? headers["x-dadl-actor"] ?? null;
    const authorization =
      headers["Authorization"] ?? headers["authorization"] ?? null;
    const rawBody = typeof init?.body === "string" ? init.body : undefined;
    const body = rawBody ? JSON.parse(rawBody) : undefined;
    this.calls.push({
      method,
      path: url.pathname,
      search: url.search,
      actor,
      authorization,
      body,
    });

    if (method === "GET" && url.pathname === "/api/model") {
      return jsonResponse(200, this.model);
    }
    if (method === "GET" && url.pathname === "/api/auth/me") {
      if (this.identity) {
        return jsonResponse(200, this.identity);
      }
      return errorResponse(404, "NOT_FOUND", "not found");
    }
    if (method === "GET" && url.pathname === "/api/auth/oidc/config") {
      return jsonResponse(
        200,
        this.oidcEnabled
          ? {
              enabled: true,
              issuer: "https://idp.example",
              authorization_endpoint: "https://idp.example/authorize",
              client_id: "web-client",
              redirect_uri: "http://localhost/oidc-callback",
              scopes: "openid profile email",
              response_type: "code",
              code_challenge_method: "S256",
            }
          : { enabled: false },
      );
    }
    if (method === "POST" && url.pathname === "/api/auth/oidc/exchange") {
      this.exchangeCalls += 1;
      if (body?.code !== "good-code" || body?.code_verifier !== "verifier-1") {
        return errorResponse(
          502,
          "OIDC_EXCHANGE_FAILED",
          "token exchange rejected",
        );
      }
      return jsonResponse(200, {
        access_token: "oidc-access",
        refresh_token: "oidc-refresh",
        token_type: "Bearer",
        expires_in: 3600,
      });
    }
    if (method === "GET" && url.pathname === "/health") {
      return jsonResponse(200, { status: "ok" });
    }
    if (method === "POST" && url.pathname === "/api/auth/refresh") {
      if (body?.refresh_token !== "refresh-token") {
        return errorResponse(401, "UNAUTHENTICATED", "invalid refresh token");
      }
      return jsonResponse(200, {
        token_type: "Bearer",
        access_token: "admin-token-2",
        refresh_token: "refresh-token-2",
        expires_in: 3600,
        actor_id: "admin-uuid",
      });
    }
    if (method === "POST" && url.pathname === "/api/auth/revoke") {
      if (
        authorization !== "Bearer admin-token" &&
        authorization !== "Bearer admin-token-2"
      ) {
        return errorResponse(401, "UNAUTHENTICATED", "missing token");
      }
      return jsonResponse(204);
    }
    if (!url.pathname.startsWith("/api/entities/")) {
      return errorResponse(404, "NOT_FOUND", "not found");
    }
    const authenticated =
      actor === "admin-uuid" ||
      authorization === "Bearer admin-token" ||
      authorization === "Bearer admin-token-2" ||
      authorization === "Bearer oidc-access";
    if (!authenticated) {
      return actor === null && authorization === null
        ? errorResponse(401, "UNAUTHENTICATED", "missing actor")
        : errorResponse(403, "FORBIDDEN", "actor is not allowed");
    }
    const segments = url.pathname.split("/").filter(Boolean);
    const entity = decodeURIComponent(segments[2] ?? "");
    const collection = this.records[entity] ?? [];
    const tail = segments[3];

    if (tail && segments[4] === "history" && method === "GET") {
      if (url.searchParams.get("format") === "csv") {
        return textResponse(
          200,
          "id,entity,record_id,from,to,actor_id,actor_role,occurred_at\n1,issue,issue-1,open,in_progress,admin-uuid,admin,2026-12-20T00:00:00Z\n",
        );
      }
      return jsonResponse(200, {
        items: [
          {
            id: 1,
            entity,
            record_id: tail,
            from: "open",
            to: "in_progress",
            actor_id: "admin-uuid",
            actor_role: "admin",
            occurred_at: "2026-12-20T00:00:00Z",
          },
        ],
        total: 1,
        limit: 50,
        offset: 0,
      });
    }
    if (tail === "query" && method === "POST") {
      const filters = (body?.filters ?? []) as QueryFilterJson[];
      const filtered = collection.filter((record) =>
        filters.every((filter) => matchesFilter(record, filter)),
      );
      const limit = Number(body?.limit ?? 50);
      const offset = Number(body?.offset ?? 0);
      return jsonResponse(200, {
        items: filtered.slice(offset, offset + limit),
        total: filtered.length,
        limit,
        offset,
      });
    }
    if (!tail && method === "GET") {
      const limit = Number(url.searchParams.get("limit") ?? 100);
      const offset = Number(url.searchParams.get("offset") ?? 0);
      return jsonResponse(200, {
        items: collection.slice(offset, offset + limit),
        total: collection.length,
        limit,
        offset,
      });
    }
    if (!tail && method === "POST") {
      const fields = { ...(body?.fields ?? {}) } as Record<string, unknown>;
      if (entity === "issue") {
        if (fields.status === null || fields.status === undefined) {
          fields.status = "open";
        } else if (fields.status !== "open") {
          return errorResponse(
            422,
            "WORKFLOW_VIOLATION",
            "record must start in workflow state `open`",
          );
        }
        if (fields.resolution === undefined) fields.resolution = null;
        if (fields.assignee === undefined) fields.assignee = null;
      }
      const record: RecordJson = {
        id: `${entity}-new-${this.nextId++}`,
        version: 1,
        extra: {},
        fields,
        computed: recompute(entity, fields),
      };
      collection.push(record);
      return jsonResponse(201, record);
    }
    if (tail && method === "GET") {
      const record = collection.find((item) => item.id === tail);
      return record
        ? jsonResponse(200, record)
        : errorResponse(404, "NOT_FOUND", "record not found");
    }
    if (tail && method === "PATCH") {
      const record = collection.find((item) => item.id === tail);
      if (!record) return errorResponse(404, "NOT_FOUND", "record not found");
      if (record.version !== body?.version) {
        return errorResponse(409, "CONCURRENCY_CONFLICT", "stale version");
      }
      const fields = {
        ...record.fields,
        ...((body?.fields ?? {}) as Record<string, unknown>),
      };
      if (entity === "issue") {
        const from = record.fields.status;
        const to = fields.status;
        if (to !== from) {
          if (from === "open" && to === "done") {
            return errorResponse(
              409,
              "INVALID_TRANSITION",
              "transition from `open` to `done` is not allowed",
            );
          }
          if (from === "done") {
            return errorResponse(
              409,
              "INVALID_TRANSITION",
              "done is terminal in this test model",
            );
          }
          if (from === "in_progress" && to === "done") {
            fields.resolution = "done";
          }
        }
      }
      const updated: RecordJson = {
        ...record,
        version: record.version + 1,
        fields,
        computed: recompute(entity, fields),
      };
      const index = collection.indexOf(record);
      collection[index] = updated;
      return jsonResponse(200, updated);
    }
    if (tail && method === "DELETE") {
      const index = collection.findIndex((item) => item.id === tail);
      if (index < 0) return errorResponse(404, "NOT_FOUND", "record not found");
      const version = Number(url.searchParams.get("version"));
      if (collection[index].version !== version) {
        return errorResponse(409, "CONCURRENCY_CONFLICT", "stale version");
      }
      collection.splice(index, 1);
      return jsonResponse(204);
    }
    return errorResponse(404, "NOT_FOUND", "unhandled route");
  };
}

function install(fake: FakeApi) {
  vi.stubGlobal("fetch", vi.fn(fake.handler));
}

function rowFor(text: string): HTMLElement {
  const row = screen.getByText(text).closest("tr");
  if (!row) {
    throw new Error(`No table row for ${text}`);
  }
  return row;
}

beforeEach(() => {
  window.localStorage.clear();
  window.sessionStorage.clear();
  window.history.replaceState({}, "", "/");
});

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  window.localStorage.clear();
  window.sessionStorage.clear();
});

describe("DADL web runtime", () => {
  it("shows OIDC sign in and redirects with PKCE and state", async () => {
    const fake = new FakeApi();
    fake.oidcEnabled = true;
    install(fake);
    const user = userEvent.setup();
    const redirect = vi.fn();
    render(<App redirectTo={redirect} />);

    const button = await screen.findByRole("button", {
      name: "Sign in with OIDC",
    });
    await user.click(button);

    await waitFor(() => expect(redirect).toHaveBeenCalledTimes(1));
    const target = new URL(redirect.mock.calls[0][0] as string);
    expect(target.origin + target.pathname).toBe(
      "https://idp.example/authorize",
    );
    expect(target.searchParams.get("response_type")).toBe("code");
    expect(target.searchParams.get("client_id")).toBe("web-client");
    expect(target.searchParams.get("redirect_uri")).toBe(
      "http://localhost/oidc-callback",
    );
    expect(target.searchParams.get("scope")).toBe("openid profile email");
    expect(target.searchParams.get("code_challenge_method")).toBe("S256");
    const state = target.searchParams.get("state");
    const challenge = target.searchParams.get("code_challenge");
    expect(state).toBeTruthy();
    expect(challenge).toBeTruthy();
    expect(challenge).not.toBe(state);

    const session = JSON.parse(
      window.sessionStorage.getItem("dadl.oidc.session") ?? "{}",
    ) as { state?: string; verifier?: string; redirectUri?: string };
    expect(session.state).toBe(state);
    expect(session.verifier).toBeTruthy();
    expect(session.redirectUri).toBe("http://localhost/oidc-callback");
  });

  it("completes OIDC callback exchange, stores tokens, and cleans URL", async () => {
    const fake = new FakeApi();
    fake.oidcEnabled = true;
    install(fake);
    window.sessionStorage.setItem(
      "dadl.oidc.session",
      JSON.stringify({
        state: "state-1",
        verifier: "verifier-1",
        redirectUri: "http://localhost/oidc-callback",
      }),
    );
    window.history.replaceState(
      {},
      "",
      "/?code=good-code&state=state-1&keep=1",
    );
    render(<App />);

    await waitFor(() => {
      expect(window.localStorage.getItem("dadl.token")).toBe("oidc-access");
    });
    expect(window.localStorage.getItem("dadl.refresh_token")).toBe(
      "oidc-refresh",
    );
    expect(window.location.search).toBe("?keep=1");
    expect(window.sessionStorage.getItem("dadl.oidc.session")).toBeNull();
    expect(await screen.findByText("Open bug")).toBeInTheDocument();
    const exchange = fake.calls.find(
      (call) => call.path === "/api/auth/oidc/exchange",
    );
    expect(exchange?.body).toEqual({
      code: "good-code",
      code_verifier: "verifier-1",
      redirect_uri: "http://localhost/oidc-callback",
    });
  });

  it("surfaces OIDC callback errors and state mismatch without storing tokens", async () => {
    const fake = new FakeApi();
    fake.oidcEnabled = true;
    install(fake);
    window.sessionStorage.setItem(
      "dadl.oidc.session",
      JSON.stringify({
        state: "expected-state",
        verifier: "verifier-1",
        redirectUri: "http://localhost/oidc-callback",
      }),
    );
    window.history.replaceState({}, "", "/?code=good-code&state=wrong-state");
    const first = render(<App />);
    expect(
      await screen.findByRole("alert"),
    ).toHaveTextContent("OIDC login failed: invalid or missing login state");
    expect(window.localStorage.getItem("dadl.token")).toBeNull();
    expect(window.sessionStorage.getItem("dadl.oidc.session")).toBeNull();
    expect(fake.exchangeCalls).toBe(0);
    first.unmount();

    window.history.replaceState(
      {},
      "",
      "/?error=access_denied&error_description=Denied+by+user",
    );
    render(<App />);
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "OIDC login failed: Denied by user",
    );
    expect(window.location.search).toBe("");
  });

  it("loads model, shows navigation, and prompts for actor on 401", async () => {
    const fake = new FakeApi();
    install(fake);
    const user = userEvent.setup();
    render(<App />);

    expect(
      await screen.findByRole("heading", { name: "Web Test App" }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Issues" }),
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Users" })).toBeInTheDocument();
    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("UNAUTHENTICATED");
    expect(alert).toHaveTextContent("missing actor");

    const actorInput = screen.getByLabelText("Actor (UUID)");
    await user.clear(actorInput);
    await user.type(actorInput, "admin-uuid");
    await user.click(screen.getByRole("button", { name: "Apply" }));

    expect(await screen.findByText("Open bug")).toBeInTheDocument();
    expect(window.localStorage.getItem("dadl.actor")).toBe("admin-uuid");
    expect(
      fake.calls.some(
        (call) =>
          call.path === "/api/entities/issue/query" &&
          call.actor === "admin-uuid",
      ),
    ).toBe(true);
  });

  it("uses bearer token from input or localStorage instead of actor header", async () => {
    const fake = new FakeApi();
    install(fake);
    const user = userEvent.setup();
    const { unmount } = render(<App />);

    await screen.findByRole("heading", { name: "Web Test App" });
    const tokenInput = screen.getByLabelText("Bearer token");
    await user.type(tokenInput, "admin-token");
    await user.click(screen.getByRole("button", { name: "Apply" }));

    expect(await screen.findByText("Open bug")).toBeInTheDocument();
    expect(window.localStorage.getItem("dadl.token")).toBe("admin-token");
    const queryCall = [...fake.calls]
      .reverse()
      .find((call) => call.path === "/api/entities/issue/query");
    expect(queryCall?.authorization).toBe("Bearer admin-token");
    expect(queryCall?.actor).toBeNull();
    unmount();

    const storedFake = new FakeApi();
    install(storedFake);
    render(<App />);
    expect(await screen.findByText("Open bug")).toBeInTheDocument();
    const storedCall = [...storedFake.calls]
      .reverse()
      .find((call) => call.path === "/api/entities/issue/query");
    expect(storedCall?.authorization).toBe("Bearer admin-token");
    expect(storedCall?.actor).toBeNull();
  });

  it("renders table columns, computed values, conditions, and typed filters", async () => {
    window.localStorage.setItem("dadl.actor", "admin-uuid");
    const fake = new FakeApi();
    install(fake);
    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText("Open bug")).toBeInTheDocument();
    expect(screen.getByText("Open bug [open]")).toBeInTheDocument();
    expect(screen.getByText("Done bug [done]")).toBeInTheDocument();
    expect(
      screen.getByRole("columnheader", { name: "Resolution" }),
    ).toBeInTheDocument();
    expect(within(rowFor("Done bug")).queryByRole("button", { name: "Delete" })).toBeNull();
    expect(
      within(rowFor("Open bug")).getByRole("button", { name: "Delete" }),
    ).toBeInTheDocument();
    expect(screen.getByText("1-2 of 2")).toBeInTheDocument();

    const statusValue = screen.getByLabelText("Status value");
    await user.type(statusValue, "open");
    await user.click(screen.getByRole("button", { name: "Apply Filters" }));

    await waitFor(() => {
      expect(screen.queryByText("Done bug")).toBeNull();
    });
    expect(screen.getByText("Open bug")).toBeInTheDocument();
    expect(
      screen.queryByRole("columnheader", { name: "Resolution" }),
    ).toBeNull();
    const queryCall = [...fake.calls]
      .reverse()
      .find((call) => call.path === "/api/entities/issue/query");
    expect(queryCall?.body).toEqual({
      filters: [{ field: "status", op: "eq", value: "open" }],
      limit: 20,
      offset: 0,
    });

    await user.click(screen.getByRole("button", { name: "Clear" }));
    expect(await screen.findByText("Done bug")).toBeInTheDocument();
  });

  it("paginates query results", async () => {
    window.localStorage.setItem("dadl.actor", "admin-uuid");
    const fake = new FakeApi(true, 25);
    install(fake);
    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText("1-20 of 25")).toBeInTheDocument();
    expect(screen.getByText("Bulk 01")).toBeInTheDocument();
    expect(screen.queryByText("Bulk 25")).toBeNull();

    await user.click(screen.getByRole("button", { name: "Next" }));
    expect(await screen.findByText("21-25 of 25")).toBeInTheDocument();
    expect(screen.getByText("Bulk 25")).toBeInTheDocument();
    const nextQuery = [...fake.calls]
      .reverse()
      .find((call) => call.path === "/api/entities/issue/query");
    expect(nextQuery?.body).toEqual({ limit: 20, offset: 20 });
  });

  it("creates records from a form with conditional fields", async () => {
    window.localStorage.setItem("dadl.actor", "admin-uuid");
    const fake = new FakeApi();
    install(fake);
    const user = userEvent.setup();
    render(<App />);

    await screen.findByText("Open bug");
    await user.click(screen.getByRole("button", { name: "New Issue" }));
    expect(
      await screen.findByRole("heading", { name: "Issue Form" }),
    ).toBeInTheDocument();
    expect(screen.queryByLabelText("Resolution")).toBeNull();

    await user.selectOptions(screen.getByLabelText("Status"), "done");
    expect(screen.getByLabelText("Resolution")).toBeInTheDocument();
    await user.selectOptions(screen.getByLabelText("Status"), "open");
    expect(screen.queryByLabelText("Resolution")).toBeNull();

    await user.type(screen.getByLabelText("Title"), "New issue");
    await user.click(screen.getByRole("button", { name: "Save Issue" }));

    expect(
      await screen.findByRole("heading", { name: "Issue Detail" }),
    ).toBeInTheDocument();
    expect(await screen.findByText("New issue")).toBeInTheDocument();
    expect(screen.getByText("New issue [open]")).toBeInTheDocument();
    const createCall = fake.calls.find(
      (call) =>
        call.method === "POST" && call.path === "/api/entities/issue",
    );
    expect(createCall?.body).toEqual({
      fields: {
        title: "New issue",
        assignee: null,
        status: "open",
      },
    });
  });

  it("edits records with version and displays workflow errors", async () => {
    window.localStorage.setItem("dadl.actor", "admin-uuid");
    const fake = new FakeApi();
    install(fake);
    const user = userEvent.setup();
    render(<App />);

    await screen.findByText("Open bug");
    await user.click(
      within(rowFor("Open bug")).getByRole("button", { name: "Edit" }),
    );
    expect(await screen.findByDisplayValue("Open bug")).toBeInTheDocument();
    await user.selectOptions(screen.getByLabelText("Status"), "done");
    expect(screen.getByLabelText("Resolution")).toBeInTheDocument();
    await user.type(screen.getByLabelText("Resolution"), "done");
    await user.click(screen.getByRole("button", { name: "Save Issue" }));

    const errorAlert = await screen.findByRole("alert");
    expect(errorAlert).toHaveTextContent("INVALID_TRANSITION");
    expect(screen.getByDisplayValue("Open bug")).toBeInTheDocument();
    const rejectedPatch = fake.calls.find(
      (call) =>
        call.method === "PATCH" &&
        call.path === "/api/entities/issue/issue-1",
    );
    expect(rejectedPatch?.body).toEqual({
      version: 1,
      fields: {
        title: "Open bug",
        assignee: null,
        status: "done",
        resolution: "done",
      },
    });

    await user.selectOptions(screen.getByLabelText("Status"), "in_progress");
    await user.click(screen.getByRole("button", { name: "Save Issue" }));
    expect(
      await screen.findByRole("heading", { name: "Issue Detail" }),
    ).toBeInTheDocument();
    expect(await screen.findByText("Open bug [in_progress]")).toBeInTheDocument();
  });

  it("renders card details, conditions, delete, and back actions", async () => {
    window.localStorage.setItem("dadl.actor", "admin-uuid");
    const fake = new FakeApi();
    install(fake);
    const user = userEvent.setup();
    render(<App />);

    await screen.findByText("Done bug");
    await user.click(
      within(rowFor("Done bug")).getByRole("button", { name: "Open" }),
    );
    expect(await screen.findByText("Done bug [done]")).toBeInTheDocument();
    expect(screen.getByText("Resolution")).toBeInTheDocument();
    expect(screen.getAllByText("done").length).toBeGreaterThanOrEqual(2);
    expect(
      screen.queryByRole("button", { name: "Delete" }),
    ).toBeNull();
    await user.click(screen.getByRole("button", { name: "Back" }));

    await screen.findByText("Open bug");
    await user.click(
      within(rowFor("Open bug")).getByRole("button", { name: "Open" }),
    );
    expect(await screen.findByText("Open bug [open]")).toBeInTheDocument();
    expect(screen.queryByText("Resolution")).toBeNull();
    await user.click(screen.getByRole("button", { name: "Delete" }));

    await waitFor(() => {
      expect(screen.queryByText("Open bug")).toBeNull();
    });
    expect(
      fake.calls.some(
        (call) =>
          call.method === "DELETE" &&
          call.path === "/api/entities/issue/issue-1",
      ),
    ).toBe(true);
  });

  it("shows record workflow history and exports authenticated CSV", async () => {
    window.localStorage.setItem("dadl.actor", "admin-uuid");
    const fake = new FakeApi();
    install(fake);
    const user = userEvent.setup();
    render(<App />);

    await screen.findByText("Open bug");
    await user.click(
      within(rowFor("Open bug")).getByRole("button", { name: "Open" }),
    );
    expect(
      await screen.findByRole("heading", { name: "Issue Detail" }),
    ).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "History" }));
    const historyPanel = await screen.findByRole("region", {
      name: "Workflow history",
    });
    expect(within(historyPanel).getByText("in_progress")).toBeInTheDocument();
    expect(within(historyPanel).getByText("admin-uuid")).toBeInTheDocument();
    expect(within(historyPanel).getByText("admin")).toBeInTheDocument();
    expect(
      within(historyPanel).getByText("2026-12-20T00:00:00Z"),
    ).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Export CSV" }));
    await waitFor(() => {
      const exportCall = fake.calls.find(
        (call) =>
          call.path === "/api/entities/issue/issue-1/history" &&
          call.search === "?format=csv",
      );
      expect(exportCall?.actor).toBe("admin-uuid");
      expect(exportCall?.authorization).toBeNull();
    });
  });

  it("refreshes tokens, surfaces refresh errors, and signs out", async () => {
    const fake = new FakeApi();
    install(fake);
    const user = userEvent.setup();
    const { unmount } = render(<App />);
    await screen.findByRole("heading", { name: "Web Test App" });

    const refreshInput = screen.getByLabelText("Refresh token");
    await user.type(refreshInput, "wrong-token");
    await user.click(screen.getByRole("button", { name: "Refresh" }));
    expect(await screen.findByText(/invalid refresh token/)).toBeInTheDocument();

    await user.clear(refreshInput);
    await user.type(refreshInput, "refresh-token");
    await user.click(screen.getByRole("button", { name: "Refresh" }));
    expect(await screen.findByText("Open bug")).toBeInTheDocument();
    expect(window.localStorage.getItem("dadl.token")).toBe("admin-token-2");
    expect(window.localStorage.getItem("dadl.refresh_token")).toBe(
      "refresh-token-2",
    );
    const queryCall = [...fake.calls]
      .reverse()
      .find((call) => call.path === "/api/entities/issue/query");
    expect(queryCall?.authorization).toBe("Bearer admin-token-2");

    await user.click(screen.getByRole("button", { name: "Sign out" }));
    await waitFor(() => {
      expect(
        fake.calls.some(
          (call) =>
            call.path === "/api/auth/revoke" &&
            call.authorization === "Bearer admin-token-2",
        ),
      ).toBe(true);
    });
    expect(window.localStorage.getItem("dadl.token")).toBeNull();
    expect(window.localStorage.getItem("dadl.refresh_token")).toBeNull();
    expect(screen.getByLabelText("Bearer token")).toHaveValue("");
    unmount();
  });

  it("applies model theme tokens/mode and renders custom components with nested sections", async () => {
    window.localStorage.setItem("dadl.actor", "admin-uuid");
    const fake = new FakeApi();
    const views = fake.model.views!;
    fake.model.views = {
      ...views,
      theme: {
        mode: "dark",
        tokens: { bg: "#123456", primary: "#ff0000", radius: "12px" },
      },
      components: {
        issue_summary: {
          entity: "issue",
          title: "Summary",
          description: "Compact issue details",
          layout: "columns",
          fields: [{ field: "title" }, { field: "display" }],
        },
      },
      pages: {
        ...views.pages,
        issue_detail: {
          ...(views.pages.issue_detail as CardPageModel),
          sections: [
            {
              title: "Details",
              layout: "grid",
              fields: [{ field: "status" }],
              components: ["issue_summary"],
              sections: [
                {
                  title: "Nested",
                  layout: "columns",
                  fields: [{ field: "display" }],
                },
              ],
            },
          ],
        },
        issue_form: {
          ...(views.pages.issue_form as FormPageModel),
          fields: [{ field: "title" }, { field: "status" }],
          sections: [
            {
              title: "Extra",
              layout: "stack",
              fields: [
                {
                  field: "resolution",
                  visible_when: { field: "status", op: "eq", value: "open" },
                },
              ],
            },
          ],
        },
      },
    };
    install(fake);
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText("Open bug");

    const shell = document.querySelector(".app-shell") as HTMLElement;
    expect(shell).toHaveAttribute("data-theme", "dark");
    expect(shell.style.getPropertyValue("--dadl-bg")).toBe("#123456");
    expect(shell.style.getPropertyValue("--dadl-radius")).toBe("12px");
    const themeSelect = screen.getByLabelText("Theme");
    expect(themeSelect).toHaveValue("dark");
    await user.selectOptions(themeSelect, "light");
    expect(shell).toHaveAttribute("data-theme", "light");
    expect(window.localStorage.getItem("dadl.theme")).toBe("light");

    await user.click(
      within(rowFor("Done bug")).getByRole("button", { name: "Open" }),
    );
    expect(
      await screen.findByRole("region", { name: "Details" }),
    ).toHaveClass("layout-grid");
    const summary = screen.getByRole("region", {
      name: "Component issue_summary",
    });
    expect(summary).toHaveTextContent("Summary");
    expect(summary).toHaveTextContent("Done bug [done]");
    const nested = screen.getByRole("region", { name: "Nested" });
    expect(nested).toHaveClass("layout-columns");
    expect(nested).toHaveTextContent("Done bug [done]");

    await user.click(screen.getByRole("button", { name: "Issues" }));
    await screen.findByText("Open bug");
    await user.click(screen.getByRole("button", { name: "New Issue" }));
    expect(
      await screen.findByRole("region", { name: "Extra" }),
    ).toHaveClass("layout-stack");
    expect(screen.queryByLabelText("Resolution")).toBeNull();
    await user.selectOptions(screen.getByLabelText("Status"), "open");
    expect(screen.getByLabelText("Resolution")).toBeInTheDocument();
    await user.type(screen.getByLabelText("Title"), "Sectioned issue");
    await user.type(screen.getByLabelText("Resolution"), "fixed");
    await user.click(screen.getByRole("button", { name: "Save Issue" }));
    expect(
      await screen.findByRole("heading", { name: "Issue Detail" }),
    ).toBeInTheDocument();
    const createCall = fake.calls.find(
      (call) =>
        call.method === "POST" && call.path === "/api/entities/issue",
    );
    expect(createCall?.body).toEqual({
      fields: {
        title: "Sectioned issue",
        resolution: "fixed",
        status: "open",
      },
    });
  });

  it("shows role and permission hints and disables denied actions", async () => {
    window.localStorage.setItem("dadl.actor", "admin-uuid");
    const fake = new FakeApi();
    fake.identity = {
      authenticated: true,
      actor_id: "admin-uuid",
      role: "admin",
      permissions_enabled: true,
      actions: {
        issue: {
          read: {
            allowed: true,
            fields: ["title", "status", "display", "assignee_label"],
          },
          create: { allowed: true, fields: null },
          update: { allowed: false, fields: null },
          delete: { allowed: false, fields: null },
        },
      },
    };
    install(fake);
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText("Open bug");
    expect(await screen.findByText("Role: admin")).toBeInTheDocument();
    const hints = screen.getByLabelText("Permission hints");
    expect(hints).toHaveTextContent("Role admin cannot update issue");
    expect(hints).toHaveTextContent("Role admin cannot delete issue");

    expect(
      screen.getByRole("button", { name: "New Issue" }),
    ).toBeEnabled();
    const row = rowFor("Open bug");
    const edit = within(row).getByRole("button", { name: "Edit" });
    expect(edit).toBeDisabled();
    expect(edit).toHaveAttribute("title", "Role admin cannot update issue");
    const remove = within(row).getByRole("button", { name: "Delete" });
    expect(remove).toBeDisabled();
    expect(remove).toHaveAttribute("title", "Role admin cannot delete issue");
    expect(
      within(row).getByRole("button", { name: "Open" }),
    ).toBeEnabled();

    await user.click(within(row).getByRole("button", { name: "Open" }));
    expect(
      await screen.findByRole("heading", { name: "Issue Detail" }),
    ).toBeInTheDocument();
    const cardEdit = screen.getByRole("button", { name: "Edit" });
    expect(cardEdit).toBeDisabled();
    expect(cardEdit).toHaveAttribute("title", "Role admin cannot update issue");
    expect(
      screen.getByRole("button", { name: "Delete" }),
    ).toBeDisabled();
    expect(screen.getByLabelText("Permission hints")).toHaveTextContent(
      "Role admin cannot delete issue",
    );

    await user.click(screen.getByRole("button", { name: "Back" }));
    await screen.findByText("Open bug");
    await user.click(screen.getByRole("button", { name: "New Issue" }));
    expect(
      await screen.findByRole("heading", { name: "Issue Form" }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Save Issue" }),
    ).toBeEnabled();
  });

  it("shows an empty state when the model has no views", async () => {
    const fake = new FakeApi(false);
    install(fake);
    render(<App />);

    expect(
      await screen.findByText(/does not declare any views/i),
    ).toBeInTheDocument();
  });
});
