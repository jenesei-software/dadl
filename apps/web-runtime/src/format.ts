import { ApiRequestError } from "./api";
import type { ViewActionKind } from "./model";

export function humanize(name: string): string {
  return name
    .split("_")
    .filter((part) => part.length > 0)
    .map((part) => part[0].toUpperCase() + part.slice(1))
    .join(" ");
}

export function formatValue(value: unknown): string {
  if (value === null || value === undefined) {
    return "—";
  }
  if (typeof value === "boolean") {
    return value ? "true" : "false";
  }
  if (typeof value === "object") {
    return JSON.stringify(value);
  }
  return String(value);
}

export function formatError(error: unknown): string {
  if (error instanceof ApiRequestError) {
    const code = error.code ? `${error.code}: ` : "";
    return `${code}${error.message}`;
  }
  if (error instanceof Error) {
    return error.message;
  }
  return String(error);
}

export function defaultActionLabel(kind: ViewActionKind): string {
  switch (kind) {
    case "create":
      return "Create";
    case "view":
      return "View";
    case "edit":
      return "Edit";
    case "delete":
      return "Delete";
    case "back":
      return "Back";
  }
}
