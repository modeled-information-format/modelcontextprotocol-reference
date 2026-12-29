// Runs the official conformance suite against `mcpref-conformance`. Every scenario has to pass, except those
// in the list below, and those have to fail, so that the list stays true.
//
// usage: node scripts/conformance.mjs
// exit:  0 ok, 1 a result is not the expected one, or the suite did not run
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { once } from 'node:events';
import { mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';

// Read what is new in the suite before you raise it.
const SUITE = '@modelcontextprotocol/conformance@0.2.0';
const REVISION = '2026-07-28';
// How many scenarios the revision names for a server. If one does not run, nothing else would say so.
const SCENARIOS = 50;
// The revision does not name these, so each one has to be asked for.
const MORE = ['sep-2640-skills-directory', 'sep-2640-skills-enumeration', 'sep-2640-skills-manifest'];
// How long the whole suite may take, in milliseconds. It usually takes a few seconds.
const LONGEST = 180_000;

// What does not pass, and why. The first four are the known gaps in design.md.
const EXPECTED = {
  'input-required-result-basic-sampling': ['FAILURE', 'needs Sampling'],
  'input-required-result-basic-list-roots': ['FAILURE', 'needs Roots'],
  'input-required-result-multiple-input-requests': ['FAILURE', 'needs Sampling and Roots'],
  'input-required-result-capability-check': ['FAILURE', 'needs Sampling'],
  // The suite sends an answer without the signed state, so the server cannot know which question the user saw.
  'input-required-result-ignore-extra-params': ['WARNING', 'the answer comes without its question'],
  // Not required for this revision.
  'json-schema-2020-12': ['FAILURE', 'the suite says that it cannot be passed yet'],
  'tasks-capability-negotiation': ['FAILURE', 'Phase 4'],
  'tasks-dispatch-and-envelope': ['FAILURE', 'Phase 4'],
  'tasks-lifecycle': ['FAILURE', 'Phase 4'],
  'tasks-mrtr-composition': ['FAILURE', 'Phase 4'],
  'tasks-mrtr-input': ['FAILURE', 'Phase 4'],
  'tasks-request-headers': ['FAILURE', 'Phase 4'],
  'tasks-request-state-removal': ['FAILURE', 'Phase 4'],
  'tasks-required-task-error': ['FAILURE', 'Phase 4'],
  'tasks-status-notifications': ['SKIPPED', 'the suite always skips it'],
  'tasks-wire-fields': ['FAILURE', 'Phase 4'],
};

// The worst first. A scenario counts as its worst check.
const ORDER = ['FAILURE', 'WARNING', 'SKIPPED', 'SUCCESS'];

function stop(why) {
  console.error(`conformance: ${why}`);
  process.exit(1);
}

function readResults(folder) {
  const results = new Map();
  for (const name of readdirSync(folder)) {
    const scenario = /^server-(.+)-\d{4}-\d\d-\d\dT[\d-]+Z$/.exec(name)?.[1];
    if (!scenario) stop(`cannot read the result '${name}'`);
    const checks = JSON.parse(readFileSync(join(folder, name, 'checks.json'), 'utf8')).filter((c) => c.status !== 'INFO');
    const unknown = checks.find((c) => !ORDER.includes(c.status));
    if (unknown) stop(`${scenario} has the unknown status '${unknown.status}'`);
    const status = ORDER.find((one) => checks.some((c) => c.status === one)) ?? 'SKIPPED';
    const reasons = checks.filter((c) => c.status === status && status !== 'SUCCESS').map((c) => `${c.id}: ${c.errorMessage ?? ''}`);
    results.set(scenario, { status, reasons });
  }
  return results;
}

function compare(results) {
  const faults = [];
  const all = SCENARIOS + MORE.length;
  if (results.size !== all) faults.push(`${results.size} scenarios ran, and not ${all}`);
  for (const [scenario, { status, reasons }] of results) {
    const [want] = EXPECTED[scenario] ?? ['SUCCESS'];
    if (status !== want) faults.push([`${scenario}: ${status}, and not ${want}`, ...reasons].join('\n    '));
  }
  for (const scenario of [...Object.keys(EXPECTED), ...MORE]) if (!results.has(scenario)) faults.push(`${scenario} is listed and did not run`);
  return faults;
}

const metadata = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--no-deps'], { encoding: 'utf8', maxBuffer: 1 << 28 }));
const build = spawnSync('cargo', ['build', '-q', '-p', 'mcpref-conformance'], { stdio: 'inherit' });
if (build.status !== 0) stop('the server cannot be built');

// Once by itself first: several `npx` at the same time could install the suite over each other.
const ready = spawnSync('npx', ['--yes', '--package', SUITE, 'node', '--version'], { stdio: ['ignore', 'ignore', 'inherit'], timeout: LONGEST });
if (ready.status !== 0) stop(`the suite cannot be installed: ${ready.error?.message ?? 'npm says why above'}`);
const folder = mkdtempSync(join(tmpdir(), 'conformance-'));
const server = spawn(join(metadata.target_directory, 'debug', 'mcpref-conformance'), { stdio: ['pipe', 'ignore', 'pipe'] });
const ended = once(server, 'exit');
let port;
const log = createInterface({ input: server.stderr });
const listening = new Promise((resolve) => {
  log.on('line', (line) => {
    if (port) return;
    port = JSON.parse(line).port;
    if (port) resolve();
  });
});
await Promise.race([listening, ended]);
if (!port) stop('the server did not start');

const url = `http://127.0.0.1:${port}/mcp`;
let output = '';
// `npx` starts more programs. They form a group, so that a suite that hangs can be ended as a whole.
function run(...which) {
  const args = ['--yes', SUITE, 'server', '--url', url, ...which, '--output-dir', folder];
  const suite = spawn('npx', args, { stdio: ['ignore', 'pipe', 'pipe'], detached: true });
  for (const stream of [suite.stdout, suite.stderr]) stream.on('data', (data) => (output += data));
  return suite;
}
const suites = [run('--requirements', REVISION), ...MORE.map((scenario) => run('--scenario', scenario))];
function endSuite() {
  for (const suite of suites) {
    try {
      process.kill(-suite.pid);
    } catch {
      // It has already ended.
    }
  }
}
let isLate = false;
const limit = setTimeout(() => {
  isLate = true;
  endSuite();
}, LONGEST);
process.on('exit', () => rmSync(folder, { recursive: true, force: true }));
for (const signal of ['SIGINT', 'SIGTERM']) {
  process.on(signal, () => {
    endSuite();
    server.kill();
    process.exit(1);
  });
}
await Promise.all(suites.map((suite) => once(suite, 'close')));
clearTimeout(limit);
server.stdin.end();
await ended;

if (isLate) {
  // The last lines say which scenario did not end.
  console.error(output);
  stop(`the suite took more than ${LONGEST / 1000} seconds. These scenarios began: ${readdirSync(folder).join(', ') || 'none'}`);
}
const results = readResults(folder);
const faults = compare(results);
if (results.size === 0) console.error(output);
faults.forEach((fault) => console.error(`failed: ${fault}`));
if (faults.length > 0) stop(`${faults.length} results are not the expected ones`);
const passed = [...results.values()].filter((one) => one.status === 'SUCCESS').length;
console.log(`conformance: ${passed} of ${results.size} scenarios pass, and the other ${results.size - passed} are listed`);
