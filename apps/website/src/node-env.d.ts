// Minimal Node typings for the parity test (the website app does not otherwise
// depend on @types/node).
declare module "node:child_process" {
  export function execFileSync(
    command: string,
    args: string[],
    options?: { cwd?: string; stdio?: "pipe" },
  ): unknown;
}

declare module "node:fs" {
  export function mkdtempSync(prefix: string): string;
  export function readFileSync(path: string, encoding: "utf8"): string;
  export function rmSync(
    path: string,
    options?: { recursive?: boolean; force?: boolean },
  ): void;
}

declare module "node:os" {
  export function tmpdir(): string;
}

declare module "node:path" {
  export function dirname(path: string): string;
  export function join(...paths: string[]): string;
  export function resolve(...paths: string[]): string;
}

declare module "node:url" {
  export function fileURLToPath(url: string): string;
}
