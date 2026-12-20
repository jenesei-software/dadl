import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import type { InspectReport } from "./model";

const ISSUE_SOURCE = `version: 1
application:
  id: issue-tracker
  name: Issue Tracker
entities:
  issue:
    fields:
      title:
        type: string
      display:
        type: string
        computed: "title"
`;

const BLANK_SOURCE = `version: 1
application:
  id: blank
  name: Blank
entities:
  note:
    fields:
      title:
        type: string
`;

function inspectReport(): InspectReport {
  return {
    application_id: "issue-tracker",
    application_name: "Issue Tracker",
    entity_count: 1,
    field_count: 2,
    computed_field_count: 1,
    entities: [
      {
        name: "issue",
        id: "entity:issue",
        fields: [
          {
            name: "title",
            id: "field:issue.title",
            type: "string",
            required: false,
            unique: false,
          },
          {
            name: "display",
            id: "field:issue.display",
            type: "string",
            required: false,
            unique: false,
            computed: "title",
          },
        ],
      },
    ],
    permissions: {
      user_entity: "user",
      role_field: "role",
      role_name_field: "name",
      policies: { issue: { read: ["admin"] } },
    },
    workflows: [
      {
        entity: "issue",
        field: "status",
        initial: "open",
        transitions: [
          {
            from: "open",
            to: "done",
            roles: ["admin"],
            set: { resolution: "done" },
          },
        ],
      },
    ],
    views: {
      default: "issue_list",
      navigation: [{ label: "Issues", view: "issue_list" }],
      pages: [
        {
          id: "issue_list",
          kind: "table",
          entity: "issue",
          title: "Issues",
          fields: ["title", "display"],
          filters: ["status"],
          actions: ["create"],
        },
      ],
    },
  };
}

interface Call {
  method: string;
  path: string;
  body: unknown;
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

function isInvalidSource(source: string): boolean {
  return source.includes("version: 2");
}

class FakeStudioApi {
  calls: Call[] = [];

  handler = async (
    input: RequestInfo | URL,
    init?: RequestInit,
  ): Promise<Response> => {
    const url = new URL(String(input), "http://localhost");
    const method = (init?.method ?? "GET").toUpperCase();
    const body = typeof init?.body === "string" ? JSON.parse(init.body) : {};
    this.calls.push({ method, path: url.pathname, body });

    if (method === "GET" && url.pathname === "/api/dev/templates") {
      return jsonResponse(200, {
        templates: [
          {
            name: "issue-tracker",
            description: "Issue Tracker example",
            source: ISSUE_SOURCE,
          },
          { name: "blank", description: "Minimal model", source: BLANK_SOURCE },
        ],
      });
    }
    if (method === "POST" && url.pathname === "/api/dev/check") {
      const source = String(body.source ?? "");
      if (isInvalidSource(source)) {
        return jsonResponse(200, {
          valid: false,
          diagnostics: [
            {
              severity: "error",
              code: "DADL_INVALID_VALUE",
              path: "version",
              message: "version must be the integer 1",
            },
          ],
          model: null,
          inspect: null,
        });
      }
      return jsonResponse(200, {
        valid: true,
        diagnostics: [],
        model: { application: { id: "issue-tracker" } },
        inspect: inspectReport(),
      });
    }
    if (method === "POST" && url.pathname === "/api/dev/graph") {
      const source = String(body.source ?? "");
      if (isInvalidSource(source)) {
        return jsonResponse(200, { valid: false, diagnostics: [], graph: null });
      }
      return jsonResponse(200, {
        valid: true,
        diagnostics: [],
        graph: {
          entities: [
            {
              entity: "issue",
              evaluation_order: ["display"],
              nodes: [
                {
                  field: "display",
                  expression: "title",
                  dependencies: [],
                  external_inputs: ["title"],
                },
              ],
            },
          ],
        },
      });
    }
    if (
      method === "POST" &&
      (url.pathname === "/api/dev/migrate/preview" ||
        url.pathname === "/api/dev/migrate/apply")
    ) {
      const plan = {
        from_version: 1,
        to_version: 2,
        plan_hash: "abc123",
        changes: [
          {
            class: "backfill",
            kind: "add_field",
            entity: "issue",
            field: "summary",
            transformation: 'fill_with:String("draft")',
          },
          {
            class: "destructive",
            kind: "drop_field",
            entity: "issue",
            field: "legacy",
          },
        ],
      };
      const base = {
        valid: true,
        diagnostics: [],
        up_to_date: false,
        active_version: 1,
        migrations: 1,
        plan,
      };
      if (url.pathname.endsWith("/preview")) {
        return jsonResponse(200, base);
      }
      return jsonResponse(200, {
        ...base,
        applied: true,
        active_version: 2,
        migrations: 2,
        migration: {
          from_version: 1,
          to_version: 2,
          plan_hash: plan.plan_hash,
          status: "applied",
          message: null,
        },
      });
    }
    if (method === "POST" && url.pathname === "/api/dev/eval") {
      const source = String(body.source ?? "");
      if (isInvalidSource(source)) {
        return jsonResponse(200, {
          valid: false,
          diagnostics: [
            {
              severity: "error",
              code: "DADL_INVALID_VALUE",
              path: "version",
              message: "version must be the integer 1",
            },
          ],
          result: null,
          error: null,
        });
      }
      if (body.entity !== "issue") {
        return jsonResponse(200, {
          valid: false,
          diagnostics: [],
          result: null,
          error: {
            code: "DADL_UNKNOWN_ENTITY",
            message: "unknown entity",
          },
        });
      }
      if (String(body.expression).includes("missing")) {
        return jsonResponse(200, {
          valid: false,
          diagnostics: [],
          result: null,
          error: {
            code: "DADL_INVALID_EXPRESSION",
            message: "unknown path `missing`",
          },
        });
      }
      const title = String(body.context?.title ?? "");
      return jsonResponse(200, {
        valid: true,
        diagnostics: [],
        result: {
          entity: "issue",
          expression: body.expression,
          type: "string",
          references: [body.expression],
          value:
            body.expression === "display" ? `${title} [open]` : title,
        },
        error: null,
      });
    }
    return jsonResponse(404, {
      error: { code: "NOT_FOUND", message: "not found" },
    });
  };
}

function install(fake: FakeStudioApi) {
  vi.stubGlobal("fetch", vi.fn(fake.handler));
}

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

describe("DADL Studio", () => {
  it("loads template, validates, and renders inspector and graph", async () => {
    const fake = new FakeStudioApi();
    install(fake);
    render(<App />);

    expect(await screen.findByText("Model valid")).toBeInTheDocument();
    expect(screen.getByLabelText("Model source")).toHaveValue(ISSUE_SOURCE);
    expect(screen.getByText("Model is valid.")).toBeInTheDocument();

    const inspector = document.querySelector('[aria-label="Model inspector"]');
    expect(inspector?.textContent).toContain("issue-tracker");
    expect(inspector?.textContent).toContain("Entities: 1");
    expect(inspector?.textContent).toContain("display");
    expect(inspector?.textContent).toContain("computed=`title`");
    expect(inspector?.textContent).toContain("Permissions");
    expect(inspector?.textContent).toContain("Workflows");
    expect(inspector?.textContent).toContain("Views");

    await waitFor(() => {
      const graph = document.querySelector('[aria-label="Dependency graph"]');
      expect(graph?.textContent).toContain("display = title");
      expect(graph?.textContent).toContain("external inputs: title");
    });
    expect(
      screen.getByRole("img", { name: "Dependency graph for issue" }),
    ).toBeInTheDocument();
    expect(
      fake.calls.some((call) => call.path === "/api/dev/check") &&
        fake.calls.some((call) => call.path === "/api/dev/graph"),
    ).toBe(true);
  });

  it("shows diagnostics for an invalid model and clears inspector and graph", async () => {
    const fake = new FakeStudioApi();
    install(fake);
    render(<App />);
    await screen.findByText("Model valid");
    await waitFor(() => {
      expect(document.querySelector('[aria-label="Dependency graph"]')?.textContent).toContain(
        "display = title",
      );
    });

    fireEvent.change(screen.getByLabelText("Model source"), {
      target: { value: "version: 2\napplication:\n  id: x\n  name: X\n" },
    });

    expect(await screen.findByText("DADL_INVALID_VALUE")).toBeInTheDocument();
    expect(screen.getByText("1 error")).toBeInTheDocument();
    const diagnostics = document.querySelector('[aria-label="Diagnostics"]');
    expect(diagnostics?.textContent).toContain("version must be the integer 1");
    expect(
      document.querySelector('[aria-label="Model inspector"]')?.textContent,
    ).toContain("No valid model.");
    expect(
      document.querySelector('[aria-label="Dependency graph"]')?.textContent,
    ).toContain("No graph for an invalid model.");
  });

  it("loads selected templates and opens model files", async () => {
    const fake = new FakeStudioApi();
    install(fake);
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText("Model valid");

    await user.selectOptions(screen.getByLabelText("Template"), "blank");
    await user.click(screen.getByRole("button", { name: "Load Template" }));
    expect(screen.getByLabelText("Model source")).toHaveValue(BLANK_SOURCE);
    await waitFor(() => {
      expect(
        fake.calls.some(
          (call) =>
            call.path === "/api/dev/check" &&
            String((call.body as { source?: string }).source).includes(
              "id: blank",
            ),
        ),
      ).toBe(true);
    });

    const uploaded = "version: 1\napplication:\n  id: uploaded\n  name: Uploaded\n";
    const file = new File([uploaded], "uploaded.json", {
      type: "application/json",
    });
    if (typeof file.text !== "function") {
      Object.defineProperty(file, "text", {
        value: async () => uploaded,
      });
    }
    await user.upload(screen.getByLabelText("Open model file"), file);
    await waitFor(() => {
      expect(screen.getByLabelText("Model source")).toHaveValue(uploaded);
      expect(screen.getByLabelText("Format")).toHaveValue("json");
    });
    await waitFor(() => {
      expect(
        fake.calls.some(
          (call) =>
            call.path === "/api/dev/check" &&
            (call.body as { format?: string }).format === "json",
        ),
      ).toBe(true);
    });
  });

  it("evaluates expressions and reports tool and context errors", async () => {
    const fake = new FakeStudioApi();
    install(fake);
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText("Model valid");

    fireEvent.change(screen.getByLabelText("Expression"), {
      target: { value: "title" },
    });
    fireEvent.change(screen.getByLabelText("Context JSON"), {
      target: { value: '{"title":"Demo"}' },
    });
    await user.click(screen.getByRole("button", { name: "Evaluate" }));

    const resultPanel = await screen.findByText("Result:");
    expect(resultPanel.closest(".eval-result")?.textContent).toContain('"Demo"');
    expect(resultPanel.closest(".eval-result")?.textContent).toContain("Type: string");
    expect(resultPanel.closest(".eval-result")?.textContent).toContain("title");
    const evalCall = fake.calls.find((call) => call.path === "/api/dev/eval");
    expect(evalCall?.body).toEqual({
      source: ISSUE_SOURCE,
      format: "yaml",
      entity: "issue",
      expression: "title",
      context: { title: "Demo" },
    });

    fireEvent.change(screen.getByLabelText("Expression"), {
      target: { value: "missing" },
    });
    await user.click(screen.getByRole("button", { name: "Evaluate" }));
    expect(await screen.findByText(/DADL_INVALID_EXPRESSION/)).toBeInTheDocument();

    const callsBeforeInvalidContext = fake.calls.filter(
      (call) => call.path === "/api/dev/eval",
    ).length;
    fireEvent.change(screen.getByLabelText("Expression"), {
      target: { value: "title" },
    });
    fireEvent.change(screen.getByLabelText("Context JSON"), {
      target: { value: "{" },
    });
    await user.click(screen.getByRole("button", { name: "Evaluate" }));
    expect(await screen.findByText(/INVALID_CONTEXT/)).toBeInTheDocument();
    const callsAfterInvalidContext = fake.calls.filter(
      (call) => call.path === "/api/dev/eval",
    ).length;
    expect(callsAfterInvalidContext).toBe(callsBeforeInvalidContext);
  });

  it("previews and applies migrations with backfill and destructive opt-in", async () => {
    const fake = new FakeStudioApi();
    install(fake);
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText("Model valid");

    const panel = screen.getByRole("region", { name: "Schema migrations" });
    const previewButton = screen.getByRole("button", {
      name: "Preview migration",
    });
    const applyButton = screen.getByRole("button", {
      name: "Apply migration",
    });
    expect(applyButton).toBeDisabled();

    fireEvent.change(screen.getByLabelText("Backfill values (JSON)"), {
      target: { value: '{"issue.summary":"draft"}' },
    });
    await user.click(previewButton);

    await waitFor(() => {
      expect(panel.textContent).toContain("Plan v1 → v2");
    });
    expect(panel.textContent).toContain("abc123");
    expect(panel.textContent).toContain("add_field issue.summary");
    expect(panel.textContent).toContain("fill_with:String(\"draft\")");
    expect(panel.textContent).toContain("drop_field issue.legacy");
    expect(panel.textContent).toContain("destructive changes");
    expect(applyButton).toBeDisabled();

    await user.click(screen.getByLabelText("Allow destructive changes"));
    expect(applyButton).toBeEnabled();
    await user.click(applyButton);

    await waitFor(() => {
      expect(panel.textContent).toContain("Applied migration v1 → v2");
    });
    expect(panel.textContent).toContain("status applied");
    const previewCall = fake.calls.find(
      (call) => call.path === "/api/dev/migrate/preview",
    );
    expect(previewCall?.body).toEqual({
      source: ISSUE_SOURCE,
      format: "yaml",
      backfills: { "issue.summary": "draft" },
    });
    const applyCall = fake.calls.find(
      (call) => call.path === "/api/dev/migrate/apply",
    );
    expect(applyCall?.body).toEqual({
      source: ISSUE_SOURCE,
      format: "yaml",
      backfills: { "issue.summary": "draft" },
      allow_destructive: true,
    });
  });

  it("rejects invalid migration backfill JSON locally", async () => {
    const fake = new FakeStudioApi();
    install(fake);
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText("Model valid");

    fireEvent.change(screen.getByLabelText("Backfill values (JSON)"), {
      target: { value: "{bad" },
    });
    await user.click(
      screen.getByRole("button", { name: "Preview migration" }),
    );
    expect(await screen.findByText(/INVALID_BACKFILLS/)).toBeInTheDocument();
    expect(
      fake.calls.some((call) => call.path.startsWith("/api/dev/migrate/")),
    ).toBe(false);
  });
});
