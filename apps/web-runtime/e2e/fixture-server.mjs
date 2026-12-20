import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const distDir = path.join(rootDir, "dist");
const port = Number(process.env.DADL_E2E_PORT ?? 4173);
const validTokens = new Set(["e2e-access", "e2e-access-2"]);

const issueRecord = {
  id: "issue-1",
  version: 1,
  extra: {},
  fields: { title: "E2E Issue", status: "open", assignee: null },
  computed: { display: "E2E Issue [open]", assignee_label: "Unassigned" },
};

const model = {
  version: 1,
  application: { id: "e2e", name: "E2E App" },
  entities: {
    issue: {
      id: "entity:issue",
      fields: {
        title: { id: "field:issue.title", type: "string", required: true, unique: false },
        status: {
          id: "field:issue.status",
          type: "enum",
          required: false,
          unique: false,
          values: ["open", "in_progress", "done"],
        },
        assignee: {
          id: "field:issue.assignee",
          type: "reference",
          required: false,
          unique: false,
          target: "user",
        },
        display: {
          id: "field:issue.display",
          type: "string",
          required: false,
          unique: false,
          computed: "title",
          materialized: true,
        },
        assignee_label: {
          id: "field:issue.assignee_label",
          type: "string",
          required: false,
          unique: false,
          computed: "assignee.name",
        },
      },
    },
    user: {
      id: "entity:user",
      fields: {
        name: { id: "field:user.name", type: "string", required: true, unique: false },
        email: { id: "field:user.email", type: "email", required: false, unique: false },
      },
    },
  },
  views: {
    default: "issue_list",
    navigation: [{ label: "Issues", view: "issue_list" }],
    pages: {
      issue_list: {
        type: "table",
        entity: "issue",
        title: "Issues",
        columns: [{ field: "title" }, { field: "status" }, { field: "display" }],
        actions: [
          { kind: "create", label: "New Issue", view: "issue_form" },
          { kind: "view", label: "Open", view: "issue_detail" },
          { kind: "edit", label: "Edit", view: "issue_form" },
          { kind: "delete", label: "Delete" },
        ],
      },
      issue_detail: {
        type: "card",
        entity: "issue",
        title: "Issue Detail",
        fields: [{ field: "title" }, { field: "status" }, { field: "display" }],
        actions: [
          { kind: "edit", label: "Edit", view: "issue_form" },
          { kind: "back", label: "Back", view: "issue_list" },
        ],
      },
      issue_form: {
        type: "form",
        entity: "issue",
        title: "Issue Form",
        fields: [{ field: "title" }, { field: "status" }],
        submit_label: "Save Issue",
        cancel_view: "issue_list",
      },
    },
  },
};

const historyEntry = {
  id: 1,
  entity: "issue",
  record_id: "issue-1",
  from: "open",
  to: "in_progress",
  actor_id: "admin-uuid",
  actor_role: "admin",
  occurred_at: "2026-12-20T00:00:00Z",
};

function sendJson(response, status, body) {
  response.writeHead(status, { "content-type": "application/json; charset=utf-8" });
  response.end(JSON.stringify(body));
}

function error(response, status, code, message) {
  sendJson(response, status, { error: { code, message } });
}

function authorized(request) {
  const header = request.headers.authorization;
  if (!header || !header.startsWith("Bearer ")) {
    return false;
  }
  const token = header.slice("Bearer ".length).trim();
  return validTokens.has(token);
}

async function readBody(request) {
  const chunks = [];
  for await (const chunk of request) {
    chunks.push(chunk);
  }
  const text = Buffer.concat(chunks).toString("utf8");
  if (!text) return {};
  try {
    return JSON.parse(text);
  } catch {
    return {};
  }
}

const contentTypes = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".svg": "image/svg+xml",
  ".png": "image/png",
};

function serveStatic(response, pathname) {
  const relative = pathname === "/" ? "index.html" : pathname.replace(/^\/+/, "");
  let filePath = path.resolve(distDir, relative);
  if (!filePath.startsWith(distDir) || !fs.existsSync(filePath) || fs.statSync(filePath).isDirectory()) {
    filePath = path.join(distDir, "index.html");
  }
  if (!fs.existsSync(filePath)) {
    response.writeHead(404);
    response.end("dist not built");
    return;
  }
  const contentType = contentTypes[path.extname(filePath)] ?? "application/octet-stream";
  response.writeHead(200, { "content-type": contentType });
  fs.createReadStream(filePath).pipe(response);
}

const server = http.createServer(async (request, response) => {
  const url = new URL(request.url ?? "/", `http://127.0.0.1:${port}`);
  const method = (request.method ?? "GET").toUpperCase();

  if (url.pathname === "/health") {
    response.writeHead(200, { "content-type": "text/plain" });
    response.end("ok");
    return;
  }
  if (method === "GET" && url.pathname === "/api/model") {
    sendJson(response, 200, model);
    return;
  }
  if (method === "POST" && url.pathname === "/api/auth/refresh") {
    const body = await readBody(request);
    if (body.refresh_token !== "e2e-refresh") {
      error(response, 401, "UNAUTHENTICATED", "invalid refresh token");
      return;
    }
    validTokens.add("e2e-access-2");
    sendJson(response, 200, {
      token_type: "Bearer",
      access_token: "e2e-access-2",
      refresh_token: "e2e-refresh-2",
      expires_in: 3600,
      actor_id: "admin-uuid",
    });
    return;
  }
  if (method === "POST" && url.pathname === "/api/auth/revoke") {
    const header = request.headers.authorization ?? "";
    const token = header.startsWith("Bearer ") ? header.slice(7).trim() : "";
    if (!validTokens.has(token)) {
      error(response, 401, "UNAUTHENTICATED", "missing or invalid token");
      return;
    }
    validTokens.delete(token);
    response.writeHead(204);
    response.end();
    return;
  }
  if (url.pathname.startsWith("/api/entities/")) {
    if (!authorized(request)) {
      error(response, 401, "UNAUTHENTICATED", "missing or invalid bearer token");
      return;
    }
    const segments = url.pathname.split("/").filter(Boolean);
    const entity = segments[2];
    const tail = segments[3];
    if (entity === "issue" && tail === "query" && method === "POST") {
      sendJson(response, 200, {
        items: [issueRecord],
        total: 1,
        limit: 20,
        offset: 0,
      });
      return;
    }
    if (entity === "issue" && !tail && method === "GET") {
      sendJson(response, 200, {
        items: [issueRecord],
        total: 1,
        limit: 100,
        offset: 0,
      });
      return;
    }
    if (entity === "issue" && tail === "issue-1" && segments[4] === undefined && method === "GET") {
      sendJson(response, 200, issueRecord);
      return;
    }
    if (entity === "issue" && tail === "issue-1" && segments[4] === "history" && method === "GET") {
      if (url.searchParams.get("format") === "csv") {
        response.writeHead(200, {
          "content-type": "text/csv; charset=utf-8",
          "content-disposition": 'attachment; filename="issue-issue-1-history.csv"',
        });
        response.end(
          "id,entity,record_id,from,to,actor_id,actor_role,occurred_at\n" +
            "1,issue,issue-1,open,in_progress,admin-uuid,admin,2026-12-20T00:00:00Z\n",
        );
        return;
      }
      sendJson(response, 200, {
        items: [historyEntry],
        total: 1,
        limit: 50,
        offset: 0,
      });
      return;
    }
    error(response, 404, "NOT_FOUND", "not found");
    return;
  }
  serveStatic(response, url.pathname);
});

server.listen(port, "127.0.0.1", () => {
  console.log(`DADL web E2E fixture listening on http://127.0.0.1:${port}`);
});
