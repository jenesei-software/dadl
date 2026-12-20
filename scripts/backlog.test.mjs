import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import {
  checkBacklog,
  renderBacklogFiles,
  validateBacklog,
} from "./backlog.mjs";

const valid = {
  schema: 1,
  updated: "2026-12-20",
  snapshot: { en: "Snapshot", ru: "Снимок" },
  next_step: { en: "Next", ru: "Далее" },
  sections: [
    {
      id: "platform",
      title: { en: "Platform", ru: "Платформа" },
      priority: { en: "P1", ru: "P1" },
      items: [
        {
          id: "P-01",
          status: "done",
          priority: "P1",
          title: { en: "Kernel", ru: "Ядро" },
          notes: { en: "Done", ru: "Готово" },
          depends_on: [],
        },
        {
          id: "P-02",
          status: "planned",
          priority: "P1",
          title: { en: "Next", ru: "Следующее" },
          notes: { en: "Planned", ru: "Запланировано" },
          depends_on: ["P-01"],
        },
      ],
    },
  ],
};

test("valid backlog passes validation", () => {
  assert.deepEqual(validateBacklog(valid), []);
});

test("invalid backlog reports duplicate/status/localization/dependency errors", () => {
  const invalid = structuredClone(valid);
  invalid.sections[0].items[1].id = "P-01";
  invalid.sections[0].items[1].status = "wip";
  invalid.sections[0].items[1].title.ru = "";
  invalid.sections[0].items[1].depends_on = ["P-99"];
  const errors = validateBacklog(invalid);
  const joined = errors.join("\n");
  assert.match(joined, /duplicates item id "P-01"/);
  assert.match(joined, /status must be one of/);
  assert.match(joined, /title\.ru must be a non-empty string/);
  assert.match(joined, /unknown item "P-99"/);
});

test("render is deterministic and check detects stale or missing pages", () => {
  const root = mkdtempSync(join(tmpdir(), "dadl-backlog-"));
  try {
    mkdirSync(join(root, "docs"), { recursive: true });
    writeFileSync(join(root, "docs/backlog.json"), JSON.stringify(valid, null, 2));
    const written = renderBacklogFiles(root);
    assert.deepEqual(written, ["docs/en-US/roadmap.md", "docs/ru-RU/roadmap.md"]);
    assert.equal(checkBacklog(root).items, 2);
    const enPath = join(root, "docs/en-US/roadmap.md");
    const before = readFileSync(enPath, "utf8");
    assert.match(before, /^---\nnavTitle: "Roadmap"\n---\n/);
    assert.match(
      readFileSync(join(root, "docs/ru-RU/roadmap.md"), "utf8"),
      /^---\nnavTitle: "Дорожная карта"\n---\n/,
    );
    renderBacklogFiles(root);
    assert.equal(readFileSync(enPath, "utf8"), before);

    writeFileSync(enPath, `${before}\nmanual edit\n`);
    assert.throws(() => checkBacklog(root), /docs\/en-US\/roadmap\.md is stale/);
    assert.match(readFileSync(enPath, "utf8"), /manual edit/);

    rmSync(enPath);
    assert.throws(() => checkBacklog(root), /docs\/en-US\/roadmap\.md is missing/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
