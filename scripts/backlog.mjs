#!/usr/bin/env node
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const defaultRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const locales = ["en", "ru"];
const allowedStatuses = new Set(["planned", "in-progress", "done"]);
const sourceRelative = "docs/backlog.json";
const outputs = {
  en: "docs/en-US/roadmap.md",
  ru: "docs/ru-RU/roadmap.md",
};

const statusLabels = {
  planned: { en: "Planned", ru: "Запланировано" },
  "in-progress": { en: "In progress", ru: "В работе" },
  done: { en: "Done", ru: "Готово" },
};

function isNonEmptyString(value) {
  return typeof value === "string" && value.trim().length > 0;
}

function requireLocalized(value, path, errors) {
  if (!value || typeof value !== "object" || Array.isArray(value)) {
    errors.push(`${path} must be an object with en and ru strings`);
    return;
  }
  for (const locale of locales) {
    if (!isNonEmptyString(value[locale])) {
      errors.push(`${path}.${locale} must be a non-empty string`);
    }
  }
}

export function validateBacklog(data) {
  const errors = [];
  if (!data || typeof data !== "object" || Array.isArray(data)) {
    return ["backlog root must be a JSON object"];
  }
  if (data.schema !== 1) {
    errors.push("schema must be 1");
  }
  if (!isNonEmptyString(data.updated)) {
    errors.push("updated must be a non-empty date string");
  }
  requireLocalized(data.snapshot, "snapshot", errors);
  requireLocalized(data.next_step, "next_step", errors);
  if (!Array.isArray(data.sections) || data.sections.length === 0) {
    errors.push("sections must be a non-empty array");
    return errors;
  }
  const sectionIds = new Set();
  const itemIds = new Set();
  const dependencies = [];
  data.sections.forEach((section, sectionIndex) => {
    const sectionPath = `sections.${sectionIndex}`;
    if (!section || typeof section !== "object" || Array.isArray(section)) {
      errors.push(`${sectionPath} must be an object`);
      return;
    }
    if (!isNonEmptyString(section.id)) {
      errors.push(`${sectionPath}.id must be a non-empty string`);
    } else if (sectionIds.has(section.id)) {
      errors.push(`${sectionPath}.id duplicates section id "${section.id}"`);
    } else {
      sectionIds.add(section.id);
    }
    requireLocalized(section.title, `${sectionPath}.title`, errors);
    requireLocalized(section.priority, `${sectionPath}.priority`, errors);
    if (!Array.isArray(section.items) || section.items.length === 0) {
      errors.push(`${sectionPath}.items must be a non-empty array`);
      return;
    }
    section.items.forEach((item, itemIndex) => {
      const itemPath = `${sectionPath}.items.${itemIndex}`;
      if (!item || typeof item !== "object" || Array.isArray(item)) {
        errors.push(`${itemPath} must be an object`);
        return;
      }
      if (!isNonEmptyString(item.id) || !/^[A-Z]+-\d+$/u.test(item.id)) {
        errors.push(`${itemPath}.id must match ^[A-Z]+-\\d+$`);
      } else if (itemIds.has(item.id)) {
        errors.push(`${itemPath}.id duplicates item id "${item.id}"`);
      } else {
        itemIds.add(item.id);
      }
      if (!allowedStatuses.has(item.status)) {
        errors.push(
          `${itemPath}.status must be one of ${[...allowedStatuses].join(", ")}`,
        );
      }
      if (!isNonEmptyString(item.priority)) {
        errors.push(`${itemPath}.priority must be a non-empty string`);
      }
      requireLocalized(item.title, `${itemPath}.title`, errors);
      requireLocalized(item.notes, `${itemPath}.notes`, errors);
      if (!Array.isArray(item.depends_on)) {
        errors.push(`${itemPath}.depends_on must be an array of item ids`);
      } else {
        for (const dependency of item.depends_on) {
          if (!isNonEmptyString(dependency)) {
            errors.push(`${itemPath}.depends_on entries must be non-empty strings`);
          } else {
            dependencies.push({ itemId: item.id, dependency, path: itemPath });
          }
        }
      }
    });
  });
  for (const { itemId, dependency, path } of dependencies) {
    if (dependency === itemId) {
      errors.push(`${path}.depends_on item "${itemId}" cannot depend on itself`);
    } else if (!itemIds.has(dependency)) {
      errors.push(`${path}.depends_on references unknown item "${dependency}"`);
    }
  }
  return errors;
}

function escapeTableCell(value) {
  return String(value).replace(/\|/g, "\\|").replace(/\r?\n/g, " ").trim();
}

export function renderRoadmap(data, locale) {
  const isRu = locale === "ru";
  const lines = [];
  lines.push("---");
  lines.push(`navTitle: ${JSON.stringify(isRu ? "Дорожная карта" : "Roadmap")}`);
  lines.push("---");
  lines.push("");
  lines.push(isRu ? "# Дорожная карта и оставшиеся задачи" : "# Roadmap and Remaining Tasks");
  lines.push("");
  lines.push("<!-- Generated from docs/backlog.json by scripts/backlog.mjs. Do not edit directly. -->");
  lines.push("");
  lines.push(data.snapshot[locale].trim());
  lines.push("");
  lines.push(isRu ? "## Бэклог" : "## Backlog");
  lines.push("");
  for (const section of data.sections) {
    lines.push(`### ${section.title[locale].trim()} (${section.priority[locale].trim()})`);
    lines.push("");
    lines.push(
      isRu
        ? "| ID | Статус | Задача | Примечания / зависимости |"
        : "| ID | Status | Task | Notes / dependencies |",
    );
    lines.push("|---|---|---|---|");
    for (const item of section.items) {
      lines.push(
        `| ${item.id} | ${statusLabels[item.status][locale]} | ${escapeTableCell(item.title[locale])} | ${escapeTableCell(item.notes[locale])} |`,
      );
    }
    lines.push("");
  }
  lines.push(isRu ? "## Рекомендуемый следующий шаг" : "## Recommended next step");
  lines.push("");
  lines.push(data.next_step[locale].trim());
  lines.push("");
  return lines.join("\n");
}

export function loadAndValidateBacklog(rootDir = defaultRoot) {
  const sourcePath = join(rootDir, sourceRelative);
  if (!existsSync(sourcePath)) {
    throw new Error(`missing canonical backlog source: ${sourceRelative}`);
  }
  let data;
  try {
    data = JSON.parse(readFileSync(sourcePath, "utf8"));
  } catch (error) {
    throw new Error(`cannot parse ${sourceRelative}: ${error.message}`);
  }
  const errors = validateBacklog(data);
  if (errors.length > 0) {
    throw new Error(`invalid backlog:\n- ${errors.join("\n- ")}`);
  }
  return data;
}

export function renderBacklogFiles(rootDir = defaultRoot) {
  const data = loadAndValidateBacklog(rootDir);
  const written = [];
  for (const locale of locales) {
    const relative = outputs[locale];
    const target = join(rootDir, relative);
    mkdirSync(dirname(target), { recursive: true });
    const content = renderRoadmap(data, locale);
    writeFileSync(target, content, "utf8");
    written.push(relative);
  }
  return written;
}

export function checkBacklog(rootDir = defaultRoot) {
  const data = loadAndValidateBacklog(rootDir);
  const errors = [];
  for (const locale of locales) {
    const relative = outputs[locale];
    const target = join(rootDir, relative);
    const expected = renderRoadmap(data, locale);
    if (!existsSync(target)) {
      errors.push(`${relative} is missing (run node scripts/backlog.mjs render)`);
      continue;
    }
    const actual = readFileSync(target, "utf8").replace(/\r\n?/g, "\n");
    if (actual !== expected) {
      errors.push(`${relative} is stale (run node scripts/backlog.mjs render)`);
    }
  }
  if (errors.length > 0) {
    throw new Error(`backlog check failed:\n- ${errors.join("\n- ")}`);
  }
  return { items: data.sections.reduce((sum, section) => sum + section.items.length, 0) };
}

function main() {
  const command = process.argv[2];
  try {
    if (command === "render") {
      const written = renderBacklogFiles();
      console.log(`backlog: rendered ${written.join(", ")}`);
    } else if (command === "check") {
      const result = checkBacklog();
      console.log(`backlog: ${result.items} items valid and generated roadmap pages are current`);
    } else {
      console.error("Usage: node scripts/backlog.mjs <check|render>");
      process.exitCode = 2;
    }
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main();
}
