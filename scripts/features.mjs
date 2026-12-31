// Builds and tests the program with no feature, with each one alone, and with all of them. For each,
// checks that the program holds only the crates it should, and that a feature that is off does not
// answer. The list of features comes from Cargo, so there is none to keep up to date.
//
// usage: node scripts/features.mjs
// exit:  0 ok, 1 a check failed
import { execFileSync, spawnSync } from 'node:child_process';
import { join } from 'node:path';

const cargo = (...args) => execFileSync('cargo', args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], maxBuffer: 1 << 28 });
const metadata = JSON.parse(cargo('metadata', '--format-version', '1', '--no-deps'));
const program = metadata.packages.find((p) => p.targets.some((t) => t.kind.includes('bin')));
const binary = program.targets.find((t) => t.kind.includes('bin')).name;
const own = new Set(metadata.packages.map((p) => p.name));
const always = program.dependencies.filter((d) => own.has(d.name) && !d.optional && d.kind === null).map((d) => d.name);
// The crates for the developer's own tools and events may use other crates here, such as the one that asks the user.
const custom = metadata.packages.filter((p) => /-custom(-events)?$/.test(p.name) && program.dependencies.some((d) => d.name === p.name));
const used = (crate) => crate.dependencies.filter((d) => own.has(d.name) && !d.optional && d.kind === null).map((d) => d.name);
const features = Object.keys(program.features).filter((f) => f !== 'default');
const transports = features.filter((f) => ['stdio', 'http'].includes(f));

// The methods of each feature that has some. The first one needs no arguments.
const methods = Object.entries({
  tools: ['tools/list'],
  resources: ['resources/list'],
  prompts: ['prompts/list'],
  skills: ['skills/list'],
  events: ['events/list', 'events/poll', 'events/stream', 'events/subscribe', 'events/unsubscribe'],
}).flatMap(([feature, all]) => all.map((method, at) => ({ feature, method, isFirst: at === 0 })));

function needs(names, found = new Set()) {
  for (const name of names) {
    if (found.has(name)) continue;
    found.add(name);
    needs(program.features[name] ?? [], found);
  }
  return found;
}

// The crates that read archives.
const ARCHIVES = ['flate2', 'miniz_oxide', 'tar'];

let failed = 0;
function check(ok, set, what) {
  if (ok) return;
  failed += 1;
  console.error(`failed: with ${set}: ${what}`);
}

function talk(name) {
  const _meta = {
    'io.modelcontextprotocol/protocolVersion': '2026-07-28',
    'io.modelcontextprotocol/clientInfo': { name: 'features', version: '1' },
    'io.modelcontextprotocol/clientCapabilities': {},
  };
  const input = methods.map(({ method }, id) => JSON.stringify({ jsonrpc: '2.0', id, method, params: { _meta } }));
  const run = spawnSync(join(metadata.target_directory, 'debug', binary), [name], { input: `${input.join('\n')}\n`, encoding: 'utf8', timeout: 20000 });
  return run.stdout.trim().split('\n').filter(Boolean).map((line) => JSON.parse(line));
}

for (const chosen of [[], ...features.map((f) => [f]), features]) {
  const set = chosen.length === 0 ? 'no features' : chosen.length === 1 ? chosen[0] : 'all features';
  const args = ['-p', program.name, '--no-default-features', '--features', chosen.join(',')];
  const on = needs(chosen);

  const lint = spawnSync('cargo', ['clippy', '-q', ...args, '--all-targets', '--', '-D', 'warnings'], { encoding: 'utf8' });
  check(lint.status === 0, set, `clippy\n${lint.stderr}`);
  const test = spawnSync('cargo', ['test', '-q', ...args], { encoding: 'utf8' });
  check(test.status === 0, set, `tests\n${test.stdout}${test.stderr}`);

  const expected = new Set([program.name, ...always, ...[...on].filter((n) => n.startsWith('dep:')).map((n) => n.slice(4))]);
  // Twice, because the tools may use the events.
  for (const crate of [...custom, ...custom]) if (expected.has(crate.name)) used(crate).forEach((name) => expected.add(name));
  const tree = cargo('tree', ...args, '-e', 'normal', '--prefix', 'none', '--format', '{p}');
  const held = new Set(tree.split('\n').map((line) => line.split(' ')[0]).filter((name) => own.has(name)));
  for (const name of held.difference(expected)) check(false, set, `the program holds ${name}`);
  for (const name of expected.difference(held)) check(false, set, `the program lacks ${name}`);
  // Only the feature for OCI artifacts may bring code that reads archives. A project without that feature
  // decides for itself what it holds.
  const all = new Set(tree.split('\n').map((line) => line.split(' ')[0]));
  if (features.includes('content-oci') && !on.has('content-oci')) for (const name of ARCHIVES) check(!all.has(name), set, `the program holds ${name}, which reads archives`);

  if (test.status !== 0) continue;
  if (chosen.some((name) => transports.includes(name)) && on.has('stdio')) {
    const answers = talk('stdio');
    methods.forEach(({ feature, method, isFirst }, id) => {
      if (on.has(feature) && !isFirst) return;
      const answer = answers.find((a) => a.id === id);
      const good = on.has(feature) ? answer?.result : answer?.error?.code === -32601;
      check(good, set, `${method} answered ${JSON.stringify(answer)}`);
    });
  } else if (!transports.some((name) => on.has(name))) {
    const run = spawnSync(join(metadata.target_directory, 'debug', binary), [], { encoding: 'utf8', timeout: 20000 });
    check(run.status === 70 && run.stderr.includes('no-transport'), set, 'a program with no transport does not say so');
  }
  console.log(`tested: ${set}`);
}
process.exitCode = failed > 0 ? 1 : 0;
