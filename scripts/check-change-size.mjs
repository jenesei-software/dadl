import { readdirSync, readFileSync, statSync } from 'node:fs';
import path from 'node:path';

/**
 * Keeps a change reviewable and fast to verify. A change that crosses the budget is split
 * before implementation instead of turning into a multi-hour test run.
 *
 * The budget applies to changes created on or after `budgetStart`; older active changes are
 * grandfathered so the check can be adopted without rewriting work already in flight.
 */
const budgetStart = '2026-11-09';
const maxCapabilities = 4;
const maxScenarios = 24;

const changesRoot = path.join(process.cwd(), 'openspec', 'changes');
const errors = [];
let checked = 0;

function createdDate(directory) {
  const metadata = path.join(directory, '.openspec.yaml');

  try {
    return readFileSync(metadata, 'utf8').match(/^created:\s*(\S+)/m)?.[1] ?? '';
  } catch {
    return '';
  }
}

function capabilityCount(proposal) {
  const lines = proposal.split(/\r?\n/);
  let inSection = false;
  let count = 0;

  for (const line of lines) {
    if (/^### (New|Modified) Capabilities/.test(line)) {
      inSection = true;
      continue;
    }

    if (inSection && /^## /.test(line)) {
      inSection = false;
    }

    if (inSection && /^-\s+`/.test(line.trim())) {
      count += 1;
    }
  }

  return count;
}

function scenarioCount(directory) {
  const specs = path.join(directory, 'specs');

  try {
    if (!statSync(specs).isDirectory()) {
      return 0;
    }
  } catch {
    return 0;
  }

  return (
    readdirSync(specs, { recursive: true })
      .filter((name) => String(name).endsWith('.md'))
      .map((name) => readFileSync(path.join(specs, String(name)), 'utf8'))
      .join('\n')
      .match(/^#### Scenario:/gm)?.length ?? 0
  );
}

for (const name of readdirSync(changesRoot)) {
  if (name === 'archive') {
    continue;
  }

  const directory = path.join(changesRoot, name);

  if (createdDate(directory) < budgetStart) {
    continue;
  }

  checked += 1;

  const proposal = readFileSync(path.join(directory, 'proposal.md'), 'utf8');
  const capabilities = capabilityCount(proposal);
  const scenarios = scenarioCount(directory);

  if (capabilities > maxCapabilities) {
    errors.push(`${name}: ${capabilities} capabilities (budget ${maxCapabilities}); split the change.`);
  }

  if (scenarios > maxScenarios) {
    errors.push(`${name}: ${scenarios} delta scenarios (budget ${maxScenarios}); split the change.`);
  }
}

if (errors.length > 0) {
  console.error('change-size: the change budget is exceeded');

  for (const error of errors) {
    console.error(`- ${error}`);
  }

  process.exit(1);
}

console.log(
  `change-size: ${checked} change(s) within the budget (${maxCapabilities} capabilities, ${maxScenarios} scenarios)`,
);
