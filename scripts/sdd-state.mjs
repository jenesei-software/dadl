import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const projectRoot = process.env.SDD_PROJECT_ROOT
  ? path.resolve(process.env.SDD_PROJECT_ROOT)
  : path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const changesRoot = path.join(projectRoot, 'openspec', 'changes');
const config = JSON.parse(readFileSync(path.join(projectRoot, 'sdd.config.json'), 'utf8'));

// Generated and vendored directories never belong to the implementation fingerprint.
const ignoredDirectoryNames = new Set([
  '.build-staging',
  '.cache',
  '.data',
  '.output',
  '.pnpm-store',
  '.tanstack',
  'build',
  'coverage',
  'dist',
  'node_modules',
  'output',
  'pnpm-store',
  'screenshots',
  'storybook-static',
  'test-results',
]);

function listFiles(targetPath) {
  if (!existsSync(targetPath)) return [];
  if (statSync(targetPath).isFile()) return [targetPath];

  return readdirSync(targetPath, { withFileTypes: true })
    .filter((entry) => !(entry.isDirectory() && (ignoredDirectoryNames.has(entry.name) || entry.name.startsWith('.build-staging-'))))
    .sort((left, right) => left.name.localeCompare(right.name))
    .flatMap((entry) => listFiles(path.join(targetPath, entry.name)));
}

const textExtensions = new Set([
  '.cjs',
  '.css',
  '.html',
  '.js',
  '.json',
  '.md',
  '.mjs',
  '.prisma',
  '.ps1',
  '.sh',
  '.svg',
  '.toml',
  '.ts',
  '.tsx',
  '.txt',
  '.yaml',
  '.yml',
]);

function fingerprint(files) {
  const hash = createHash('sha256');

  for (const file of [...files].sort()) {
    const relativePath = path.relative(projectRoot, file).replaceAll('\\', '/');
    hash.update(relativePath);
    hash.update('\0');
    const rawContent = readFileSync(file);
    const basename = path.basename(file);
    const isText = textExtensions.has(path.extname(file).toLowerCase());

    // Checkboxes, package versions, and line endings are not implementation details:
    // normalize them so a release bump or a Windows checkout does not stale every
    // verification fingerprint compared with the Linux runner.
    let content = rawContent;

    if (isText) {
      let normalized = rawContent.toString('utf8').replace(/\r\n?/g, '\n');

      if (basename === 'tasks.md') {
        normalized = normalized.replace(/- \[[ xX]\]/g, '- [ ]');
      } else if (basename === 'package.json') {
        normalized = normalized.replace(/("version"\s*:\s*")[^"]*(")/, '$10.0.0$2');
      }

      content = Buffer.from(normalized);
    }

    hash.update(content);
    hash.update('\0');
  }

  return `sha256:${hash.digest('hex')}`;
}

function planningFiles(changeRoot) {
  const files = ['proposal.md', 'clarify.md', 'plan.md', 'tasks.md']
    .map((name) => path.join(changeRoot, name))
    .filter(existsSync);

  return [...files, ...listFiles(path.join(changeRoot, 'specs'))];
}

function repositoryFiles() {
  try {
    // Tracked and untracked-but-not-ignored files: generated artifacts never enter the
    // fingerprint, and a clean CI checkout matches a developer working tree.
    const output = execFileSync(
      'git',
      ['ls-files', '--cached', '--others', '--exclude-standard', '-z'],
      { cwd: projectRoot, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 },
    );

    return output
      .split('\0')
      .filter(Boolean)
      .map((file) => path.join(projectRoot, file))
      .filter(existsSync);
  } catch {
    return listFiles(projectRoot);
  }
}

function implementationFiles() {
  const targets = config.implementationPaths.map((target) => target.replace(/\/$/, ''));

  return repositoryFiles().filter((file) => {
    const relativePath = path.relative(projectRoot, file).split(path.sep).join('/');

    return targets.some(
      (target) =>
        target === '.' ||
        target === '**' ||
        relativePath === target ||
        relativePath.startsWith(`${target}/`),
    );
  });
}

// A change may pin its verification to the files it touched. Patterns are repository-relative
// paths, a directory ending in `/**`, or the word `none` for a historical verification that
// later changes are expected to outdate.
function scopeFiles(scope) {
  const patterns = scope
    .split(/[,\n]/)
    .map((pattern) => pattern.trim())
    .filter(Boolean);

  return repositoryFiles()
    .filter((file) => {
      const relativePath = path.relative(projectRoot, file).split(path.sep).join('/');

      return patterns.some((pattern) =>
        pattern.endsWith('/**') ? relativePath.startsWith(pattern.slice(0, -2)) : relativePath === pattern,
      );
    })
    .sort();
}

function fingerprints(changeRoot, scope) {
  return {
    planning: fingerprint(planningFiles(changeRoot)),
    implementation: scope ? fingerprint(scopeFiles(scope)) : fingerprint(implementationFiles()),
  };
}

function field(markdown, name) {
  return markdown.match(new RegExp(`^${name}:\\s*(?:\\x60)?([^\\x60\\r\\n]+)`, 'mi'))?.[1]?.trim();
}

function hasOpenBlocker(markdown) {
  const section = markdown.match(/## BLOCKER questions\s*([\s\S]*?)(?=\n## |$)/i)?.[1] ?? '';
  if (/^\s*None\.\s*$/i.test(section)) return false;

  const answers = [...section.matchAll(/^\s*- Answer:\s*(.*)$/gim)];
  return answers.length === 0 || answers.some((match) => match[1].trim() === '');
}

function reworkErrors(markdown) {
  const section = markdown.match(/## Rework history\s*([\s\S]*?)(?=\n## |$)/i)?.[1] ?? '';
  const rows = section
    .split(/\r?\n/)
    .filter((line) => /^\|\s*\d+\s*\|/.test(line));

  return rows.flatMap((row) => {
    const cells = row.split('|').slice(1, -1).map((cell) => cell.trim());
    if (cells.length < 6 || !cells[5] || /^none\.?$/i.test(cells[5])) {
      return [`Rework cycle ${cells[0] ?? '?'} must name a regression scenario.`];
    }
    return [];
  });
}

function activeChangeRoots() {
  if (!existsSync(changesRoot)) return [];

  return readdirSync(changesRoot, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && entry.name !== 'archive')
    .map((entry) => path.join(changesRoot, entry.name))
    .filter((changeRoot) => existsSync(path.join(changeRoot, '.openspec.yaml')));
}

function checkChange(changeRoot) {
  const errors = [];
  const name = path.basename(changeRoot);
  const metadata = readFileSync(path.join(changeRoot, '.openspec.yaml'), 'utf8');
  if (!new RegExp(`^schema:\\s*${config.schema}\\s*$`, 'mi').test(metadata)) return errors;

  const clarifyPath = path.join(changeRoot, 'clarify.md');
  const planPath = path.join(changeRoot, 'plan.md');
  const tasksPath = path.join(changeRoot, 'tasks.md');
  const verifyPath = path.join(changeRoot, 'verify.md');

  if (existsSync(planPath)) {
    if (!existsSync(clarifyPath)) {
      errors.push('plan.md exists without clarify.md.');
    } else {
      const clarify = readFileSync(clarifyPath, 'utf8');
      if (!/^Status:\s*CLOSED\s*$/mi.test(clarify)) {
        errors.push('clarify.md must have Status: CLOSED before planning.');
      }
      if (hasOpenBlocker(clarify)) {
        errors.push('clarify.md contains a BLOCKER without an explicit answer.');
      }
      errors.push(...reworkErrors(clarify));
    }
  }

  const tasks = existsSync(tasksPath) ? readFileSync(tasksPath, 'utf8') : '';
  const hasOpenTasks = /^\s*- \[ \]/m.test(tasks);
  const allTasksComplete = tasks !== '' && !hasOpenTasks;

  if (existsSync(verifyPath)) {
    const verify = readFileSync(verifyPath, 'utf8');
    const scope = field(verify, 'Implementation scope');
    const expected = fingerprints(changeRoot, scope && scope.toLowerCase() !== 'none' ? scope : undefined);

    if (hasOpenTasks) errors.push('verify.md exists while tasks.md has open tasks.');
    if (field(verify, 'Status') !== 'CURRENT') errors.push('verify.md must have Status: CURRENT.');
    if (!/^[1-9]\d*$/.test(field(verify, 'Cycle') ?? '')) {
      errors.push('verify.md must contain a positive integer Cycle.');
    }
    if (field(verify, 'Planning fingerprint') !== expected.planning) {
      errors.push(`Planning fingerprint is stale. Expected ${expected.planning}.`);
    }
    if (!scope) {
      errors.push('verify.md must declare an Implementation scope (paths, a directory/** pattern, or none).');
    }

    if (scope && scope.toLowerCase() !== 'none') {
      if (field(verify, 'Implementation fingerprint') !== expected.implementation) {
        errors.push(`Implementation fingerprint is stale. Expected ${expected.implementation}.`);
      }
    }
  } else if (allTasksComplete) {
    errors.push('All tasks are complete but verify.md is missing.');
  }

  return errors.map((error) => `${name}: ${error}`);
}

function changeScope(changeRoot) {
  const verifyPath = path.join(changeRoot, 'verify.md');
  if (!existsSync(verifyPath)) return undefined;

  const scope = field(readFileSync(verifyPath, 'utf8'), 'Implementation scope');
  return scope && scope.toLowerCase() !== 'none' ? scope : undefined;
}

function printFingerprints(changeName) {
  if (!changeName) throw new Error('Pass an active change name after "fingerprint".');
  const changeRoot = path.join(changesRoot, changeName);
  if (!existsSync(path.join(changeRoot, '.openspec.yaml'))) {
    throw new Error(`Active change '${changeName}' was not found.`);
  }

  const scope = changeScope(changeRoot);
  const result = fingerprints(changeRoot, scope);
  console.log(`Planning fingerprint: ${result.planning}`);
  console.log(`Implementation fingerprint: ${result.implementation}`);
}

function check() {
  const errors = activeChangeRoots().flatMap(checkChange);
  if (errors.length > 0) {
    console.error('SDD state check failed:');
    for (const error of errors) console.error(`- ${error}`);
    process.exitCode = 1;
    return;
  }

  console.log('SDD state check passed.');
}

try {
  const [command = 'check', argument] = process.argv.slice(2).filter((value) => value !== '--');
  if (command === 'check') check();
  else if (command === 'fingerprint') printFingerprints(argument);
  else throw new Error(`Unknown command '${command}'. Use 'check' or 'fingerprint'.`);
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
