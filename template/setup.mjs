// Turns a copy of the template into a project: checks the answers, removes what was not chosen, gives the
// project's own crates its name, formats them, and writes the record. `cargo generate` runs it through
// `hook.rhai`, in a temporary copy.
//
// The template's crates keep their names and their files (ADR-014). The answers and the chosen features go
// into the program's crate, which belongs to the project. The record, `template.toml`, holds the version of the
// template, the answers, and a digest of each of its crates, so that a check can show that none has changed.
//
// exit: 0 ok, 2 an answer cannot be used, 4 a file is not as expected, 5 Cargo failed
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { RECORD, commitOf, digests, recordText, templateCrates } from '../scripts/check-template-crates.mjs';

const PREFIX = 'mcpref';
// The crates that hold the project's own code: the program, its tools, and its events. They take the
// project's name.
const PROGRAM = PREFIX;
const OWN = [PROGRAM, `${PREFIX}-custom`, `${PREFIX}-custom-events`];
// The crate of the template that the program calls. Its features say which crates each feature needs.
const SERVER = `${PREFIX}-server`;
// A name that starts with the template's, such as that of a crate, a sample tool, or a metric.
const TOKEN = new RegExp(`${PREFIX}((?:[-_][a-z0-9]+)*)`, 'g');
const TRANSPORTS = ['stdio', 'http'];
// The kinds of content, each with a folder of its own in `content` and a feature of the same name.
const KINDS = ['prompts', 'resources', 'skills'];
// These belong to the template and not to a project made from it.
const TEMPLATE_ONLY = [
  'cargo-generate.toml', 'template', 'docs/specs', 'docs/adr', 'docs/how-to/create-a-project.md', 'docs/how-to/release.md', 'docs/reference/features.md', 'docs/tutorials', '.github/social-preview.png', '.github/social-preview.svg',
  '.github/workflows/release.yml', 'scripts/check-new.sh', 'scripts/check-requirements.mjs', 'scripts/check-template.sh', 'scripts/conformance.mjs', 'scripts/evaluate.mjs', 'evaluation',
  'scripts/manifest-version.sh', 'scripts/pack-source.sh', 'scripts/publish-crates.sh', 'scripts/release-notes.sh',
];

class Stop extends Error {
  constructor(code, message, fix) {
    super(message);
    this.code = code;
    this.fix = fix;
  }
}

const read = (path) => readFileSync(path, 'utf8');
const remove = (path) => rmSync(path, { recursive: true, force: true });
function edit(path, change) {
  const old = read(path);
  const next = change(old);
  if (next !== old) writeFileSync(path, next);
}
const section = (toml, name) => new RegExp(`^\\[${name.replace('.', '\\.')}\\]\\n((?:[^\\[\\n][^\\n]*\\n)*)`, 'm').exec(toml)?.[1] ?? '';
const keys = (body) => [...body.matchAll(/^([\w-]+)\s*[.=]/gm)].map((m) => m[1]);

function readAnswers() {
  const answer = (name) => read(`template/answer-${name}`);
  const lines = (text) => text.split('\n').filter(Boolean);
  return { name: answer('name'), description: answer('description').trim(), namespace: answer('namespace'), features: lines(answer('features')) };
}

function checkAnswers({ name, description, namespace, features }, known) {
  if (!/^[a-z][a-z0-9]*(-[a-z0-9]+)*$/.test(name) || name.length > 40) {
    throw new Stop(2, `the project name '${name}' cannot be used for Rust crates`, 'use at most 40 lower-case letters, digits, and single hyphens, and start with a letter');
  }
  if (['build', 'deps', 'examples', 'incremental'].includes(name)) {
    throw new Stop(2, `Cargo uses the name '${name}' for its own folders`, 'choose another name');
  }
  const label = '[a-z0-9]([a-z0-9-]*[a-z0-9])?';
  if (!new RegExp(`^${label}(\\.${label})+$`).test(namespace) || namespace.length > 100) {
    throw new Stop(2, `'${namespace}' is not a domain in reverse`, 'use a form such as com.example, with at most 100 characters');
  }
  const length = [...description].length;
  if (length < 1 || length > 100) {
    throw new Stop(2, `the description has ${length} characters`, 'use 1 to 100');
  }
  // Rust refuses invisible characters that change the direction of text, and a line break would end the string.
  if (/[\p{C}\p{Zl}\p{Zp}]/u.test(description)) {
    throw new Stop(2, 'the description has a line break or an invisible character', 'type it again as plain text');
  }
  for (const feature of features) {
    if (!known.has(feature)) throw new Stop(2, `there is no feature '${feature}'`, `choose from: ${[...known.keys()].join(', ')}`);
  }
  const on = closure(features, known);
  if (!TRANSPORTS.some((feature) => on.has(feature))) {
    throw new Stop(2, 'no transport was chosen, so no client could connect', 'add the feature stdio or http');
  }
  // The template's crates keep their names, and the project's own crates must not look like one of them.
  if (name.startsWith(PREFIX)) {
    throw new Stop(2, `the project name '${name}' starts with '${PREFIX}', as the crates of the template do`, 'choose another name');
  }
  const lock = new Set([...read('Cargo.lock').matchAll(/^name = "([^"]+)"/gm)].map((m) => m[1].replaceAll('_', '-')));
  // The program takes the name itself, and each crate of the project starts with it.
  for (const crate of OWN.map((folder) => folder.replace(PREFIX, name))) {
    if (lock.has(crate)) throw new Stop(2, `the crate ${crate} would have the name of a library that the server uses`, 'choose another project name');
  }
}

// Every feature that the chosen ones turn on, with the crates they need.
function closure(chosen, known) {
  const on = new Set();
  const add = (name) => {
    if (on.has(name)) return;
    on.add(name);
    (known.get(name) ?? []).forEach(add);
  };
  chosen.forEach(add);
  return on;
}

function readCrates() {
  const crates = new Map();
  for (const folder of readdirSync('crates')) {
    const toml = read(`crates/${folder}/Cargo.toml`);
    crates.set(folder, { needs: keys(section(toml, 'dependencies')), tests: keys(section(toml, 'dev-dependencies')) });
  }
  return crates;
}

// In the program's crate: the comment, the `cfg` line, and the item or statement that follows it.
function dropFeature(source, feature) {
  const lines = source.split('\n');
  for (let at = lines.length - 1; at >= 0; at -= 1) {
    if (lines[at].trim() !== `#[cfg(feature = "${feature}")]`) continue;
    let from = at;
    while (from > 0 && lines[from - 1].trim().startsWith('///')) from -= 1;
    let to = at + 1;
    if (/[[({]$/.test(lines[to])) {
      const indent = /^ */.exec(lines[to])[0];
      do to += 1; while (!(lines[to].startsWith(indent) && /^[\])}]/.test(lines[to].slice(indent.length))));
    }
    lines.splice(from, to - from + 1);
  }
  return lines.join('\n').replace(/\n{3,}/g, '\n\n').replace(/\n+$/, '\n');
}

// The documents of the template are MIF documents, each with an id of its own. A project must not repeat those ids.
function dropIdentity(source) {
  return source.replace(/^---\n[\s\S]*?\n---\n/, (head) => {
    const kept = head.split('\n').filter((line) => /^(diataxis_type|title|description): /.test(line));
    return ['---', ...kept, '---', ''].join('\n');
  });
}

// Lines between `only: NAME` and `end: NAME`, in a comment of any kind, stay only with that feature.
function dropMarked(source, on) {
  let skip = null;
  return source.split('\n').filter((line) => {
    const mark = /^\s*(?:#|\/\/|<!--) (only|end): ([\w-]+)(?: -->)?$/.exec(line);
    if (mark?.[1] === 'only' && skip === null && !on.has(mark[2])) skip = mark[2];
    else if (mark?.[1] === 'end' && skip === mark[2]) skip = null;
    else if (!mark) return skip === null;
    return false;
  }).join('\n').replace(/\n{3,}/g, '\n\n').replace(/\n+$/, '\n');
}

function removeFeatures(chosen, known) {
  const on = closure(chosen, known);
  const off = [...known.keys()].filter((feature) => !on.has(feature));
  const crates = readCrates();
  const program = `crates/${PROGRAM}`;
  // The server and the program name every crate, and each stays when one of those is gone.
  const hubs = [SERVER, PROGRAM];
  const optional = [...known.values()].flat().filter((need) => need.startsWith('dep:'));
  const gone = new Set(optional.filter((need) => !on.has(need)).map((need) => need.slice(4)));
  for (let before = -1; before !== gone.size;) {
    before = gone.size;
    for (const [crate, { needs }] of crates) if (!hubs.includes(crate) && needs.some((need) => gone.has(need))) gone.add(crate);
  }
  // A crate of the template stays, also when no chosen feature needs it. Nothing builds it then.
  const removed = new Set(OWN.filter((crate) => gone.has(crate)));
  for (const crate of removed) remove(`crates/${crate}`);
  for (const [crate, { tests }] of crates) {
    if (gone.has(crate) || hubs.includes(crate)) continue;
    const lost = tests.find((need) => gone.has(need));
    if (lost) throw new Stop(4, `the tests of ${crate} need ${lost}, which was not chosen`, 'report this fault in the template');
  }

  const withoutCrates = (toml) => toml.split('\n').filter((line) => !gone.has(/^([\w-]+)\s*[.=]/.exec(line)?.[1])).join('\n');
  // Only the program's crate changes. The server crate keeps every feature, and the program turns on the chosen ones.
  edit(`${program}/Cargo.toml`, (toml) => withoutCrates(toml)
    .replace(/^\[\[test\]\]\nname = "(\w+)"\nrequired-features = \[([^\]]*)\]\n\n/gm, (block, test, needs) => {
      if (!off.some((feature) => needs.includes(`"${feature}"`))) return block;
      remove(`${program}/tests/${test}.rs`);
      return '';
    })
    .replace(/^\[features\]\n(?:[^\n]+\n)+/m, (block) => block.split('\n')
      .filter((line) => !off.includes(/^([\w-]+) =/.exec(line)?.[1]))
      .map((line) => (line.startsWith('default =') ? `default = [${[...known.keys()].filter((f) => on.has(f)).map((f) => `"${f}"`).join(', ')}]` : line))
      .join('\n'))
    .replace(/\n\[dev-dependencies\]\n(?=\n|$)/, '')
    // The comment above the tests, when none of them is left.
    .replace(/^# Leaves out a test[^\n]*\n(?!\[\[test\]\])/m, ''));
  edit(`${program}/src/lib.rs`, (source) => off.reduce(dropFeature, source));

  // Cargo warns about a shared dependency that no crate uses.
  const used = new Set(readdirSync('crates').flatMap((folder) => {
    const toml = read(`crates/${folder}/Cargo.toml`);
    return [...keys(section(toml, 'dependencies')), ...keys(section(toml, 'dev-dependencies'))];
  }));
  edit('Cargo.toml', (toml) => toml
    .replace(/^ {4}"crates\/([\w-]+)",\n/gm, (line, crate) => (removed.has(crate) ? '' : line))
    .replace(/^\[workspace\.dependencies\.([\w-]+)\]\n(?:[^\n]+\n)+\n/gm, (block, crate) => (used.has(crate) ? block : ''))
    .replace(/^\[workspace\.dependencies\]\n(?:[^\n]+\n)+/m, (block) => block.split('\n').filter((line) => {
      const name = /^([\w-]+) =/.exec(line)?.[1];
      return !name || used.has(name);
    }).join('\n')));
  // The crates of the template that are in the project and that no chosen feature needs.
  return { on, unbuilt: new Set([...gone].filter((crate) => !removed.has(crate))) };
}

function files(folder = '.') {
  return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) return ['.git', 'target', 'template'].includes(entry.name) ? [] : files(path);
    return entry.isFile() && !path.endsWith('.png') ? [path] : [];
  });
}

// The names that the template's crates hold, with `_` for each `-`. A project keeps them as they are.
function fixedNames() {
  const names = new Set();
  for (const folder of readdirSync('crates')) {
    if (OWN.includes(folder)) continue;
    names.add(folder.replaceAll('-', '_'));
    for (const file of files(`crates/${folder}`)) {
      for (const [name] of read(file).matchAll(TOKEN)) names.add(name.replaceAll('-', '_'));
    }
  }
  for (const own of OWN) names.delete(own.replaceAll('-', '_'));
  names.delete(PREFIX);
  return names;
}

// Whether a name is one of the fixed ones, or starts with one, as `mcpref-core/src` does.
function isFixed(name, fixed) {
  const parts = name.replaceAll('-', '_').split('_');
  for (let count = parts.length; count > 1; count -= 1) if (fixed.has(parts.slice(0, count).join('_'))) return true;
  return false;
}

function cargo(...args) {
  const run = spawnSync('cargo', args, { encoding: 'utf8' });
  return { ok: run.status === 0, why: run.stderr || String(run.error) };
}

function setUp() {
  const toml = read(`crates/${SERVER}/Cargo.toml`);
  const features = section(toml, 'features').matchAll(/^([\w-]+) = \[([^\]]*)\]/gm);
  const known = new Map([...features].map(([, name, needs]) => [name, [...needs.matchAll(/"([^"]+)"/g)].map((m) => m[1])]));
  known.delete('default');
  const answers = readAnswers();
  checkAnswers(answers, known);
  // Of the template, before anything here changes. The commit is known only when this copy is a Git folder.
  const version = /^version = "([^"]+)"$/m.exec(section(read('Cargo.toml'), 'workspace.package'))?.[1];
  if (!version) throw new Stop(4, 'the workspace has no version', 'report this fault in the template');
  const commit = commitOf('.');

  // The samples include a skill, so the template tests them only with that feature. A project keeps only the
  // folders that it can serve.
  edit(`crates/${PROGRAM}/Cargo.toml`, (text) => text.replace('["content", "skills", "stdio"]', '["content", "stdio"]'));
  // First, because it needs crates that may be removed.
  remove(`crates/${PREFIX}-conformance`);
  const { on, unbuilt } = removeFeatures(answers.features, known);
  for (const file of files('template/project')) {
    const path = file.slice('template/project/'.length);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, read(file));
  }
  TEMPLATE_ONLY.forEach(remove);
  if (!on.has('http')) ['how-to/serve-over-http.md', 'reference/http.md'].forEach((page) => remove(`docs/${page}`));
  if (!on.has('auth')) ['check-callers', 'let-programs-in', 'let-a-company-decide'].map((page) => `docs/how-to/${page}.md`).concat('docs/reference/authorization.md', 'scripts/test-issuer.mjs').forEach(remove);
  if (!on.has('telemetry')) ['how-to/watch-the-server.md', 'reference/telemetry.md'].forEach((page) => remove(`docs/${page}`));
  if (!on.has('tools')) ['how-to/add-a-tool.md', 'reference/tools.md'].forEach((page) => remove(`docs/${page}`));
  if (!on.has('input')) remove('docs/how-to/ask-the-user.md');
  if (!on.has('tasks')) ['how-to/run-long-work.md', 'reference/tasks.md'].forEach((page) => remove(`docs/${page}`));
  if (!on.has('apps')) remove('docs/how-to/show-a-page.md');
  if (!on.has('server-card')) ['how-to/publish-a-card.md', 'reference/server-card.md'].forEach((page) => remove(`docs/${page}`));
  if (!on.has('subscriptions')) remove('docs/how-to/report-changes.md');
  if (!on.has('events')) ['how-to/publish-events.md', 'reference/events.md'].forEach((page) => remove(`docs/${page}`));
  if (!on.has('events-webhook')) ['how-to/send-events-to-webhooks.md', 'reference/webhooks.md'].forEach((page) => remove(`docs/${page}`));
  if (!on.has('content')) ['content', 'content.Dockerfile', 'docs/how-to/mount-content.md', 'docs/explanation/content-in-an-image.md'].forEach(remove);
  if (!on.has('content-oci')) ['how-to/serve-a-local-layout.md', 'reference/mounts.md'].forEach((page) => remove(`docs/${page}`));
  if (!on.has('content-oci-fetch')) ['fetch.Dockerfile', 'docs/how-to/serve-from-a-registry.md'].forEach(remove);
  KINDS.filter((kind) => !on.has(kind)).forEach((kind) => remove(`content/${kind}`));

  for (const file of files('docs')) edit(file, dropIdentity);
  const snake = answers.name.replaceAll('-', '_');
  const fixed = fixedNames();
  const names = (text) => text.replace(TOKEN, (all, tail, at) => {
    // An image is the project's, also when the rest of its name is that of a crate, as in `--tag mcpref-content`.
    // So is a metric that counts, as `mcpref_tasks_total`: the program gives its own name to each metric.
    if (isFixed(all, fixed) && !text.slice(0, at).endsWith('--tag ') && !all.endsWith('_total')) return all;
    // In Rust, a crate is named with `_`, as in `mcpref_custom::register` and `mcpref::app`.
    const under = tail ? tail.startsWith('_') : /^(?:_|::)/.test(text.slice(at + all.length));
    return (under ? snake : answers.name) + tail;
  });
  // An environment variable has the name of the project too, in upper case: `MCPREF_MOUNT` becomes `MY_SERVER_MOUNT`.
  const rename = (text) => names(text).replaceAll(`${PREFIX.toUpperCase()}_`, `${snake.toUpperCase()}_`);
  // No file of a template crate changes.
  const isTemplates = (file) => {
    // `join` builds a path with the separator of the system, which is not `/` everywhere.
    const crate = /^crates[\\/]([^\\/]+)[\\/]/.exec(file)?.[1];
    return crate !== undefined && !OWN.includes(crate);
  };
  // One page lists where the template's name stays in a project, so it keeps that name.
  const isKept = (file) => file === join('docs', 'reference', 'template-names.md');
  for (const file of files()) if (!isTemplates(file)) edit(file, (text) => (isKept(file) ? dropMarked(text, on) : rename(dropMarked(text, on))));
  const own = OWN.filter((folder) => existsSync(`crates/${folder}`)).map((folder) => folder.replace(PREFIX, answers.name));
  for (const crate of own) renameSync(`crates/${crate.replace(answers.name, PREFIX)}`, `crates/${crate}`);
  // The checks name the project's crates, and the crates of the template that a chosen feature needs, so that no
  // other crate is ever built. The server crate is built for the program, with the chosen features alone. Naming
  // it here would turn all of its features on, and its tests need crates that the project may not have chosen.
  // Only the project's own code is formatted.
  const named = (crates) => crates.map((crate) => `-p ${crate}`).join(' ');
  const checked = named([...own, ...readdirSync('crates').filter((crate) => crate !== SERVER && !own.includes(crate) && !unbuilt.has(crate))]);
  edit('justfile', (text) => {
    if (!text.includes('--workspace') || !text.includes('cargo fmt --all')) throw new Stop(4, 'the justfile does not name the whole workspace', 'report this fault in the template');
    return text.replaceAll('--workspace', checked).replaceAll('cargo fmt --all', `cargo fmt ${named(own)}`);
  });

  // Last, so that nothing above changes the developer's own words.
  const rust = (text) => text.replaceAll('\\', '\\\\').replaceAll('"', '\\"');
  edit(`crates/${answers.name}/src/lib.rs`, (source) => source
    .replace(/(NAMESPACE: &str = )"[^"]*"/, (_, start) => `${start}"${answers.namespace}"`)
    .replace(/(DESCRIPTION: &str = )"[^"]*"/, (_, start) => `${start}"${rust(answers.description)}"`));
  // The page shows the card of the project, and not that of the template.
  if (on.has('server-card')) edit('docs/reference/server-card.md', (text) => text
    .replace(/("name": ")com\.example\//, (_, start) => `${start}${answers.namespace}/`)
    .replace('urn:air:example.com:', () => `urn:air:${answers.namespace.split('.').reverse().join('.')}:`)
    .replace(/("description": )"[^"\n]*"/, (_, start) => start + JSON.stringify(answers.description)));
  edit('README.md', (text) => text.replace('DESCRIPTION', () => answers.description.replace(/[\\`*_<>[\]#|~&!]/g, '\\$&')));
  // The address of a project that does not exist yet is not known.
  edit('Cargo.toml', (text) => text.replace(/^repository = "[^"]*"/m, 'repository = ""'));

  // The names in the lock file changed. The versions stay as they were tested.
  let lock = cargo('update', '--workspace', '--offline');
  if (!lock.ok) lock = cargo('update', '--workspace');
  if (!lock.ok) throw new Stop(5, `Cargo could not read the new project: ${lock.why}`, 'install a current stable Rust and try again');
  const format = cargo('fmt', ...own.flatMap((crate) => ['-p', crate]));
  if (!format.ok) throw new Stop(5, `Cargo could not format the new project: ${format.why}`, 'install rustfmt and try again');

  // Last of all, so that the record holds each crate of the template as the project gets it.
  writeFileSync(RECORD, recordText({ version, commit, ...answers, crates: digests('.', templateCrates('.')) }));
}

try {
  if (!existsSync('template/answer-name')) throw new Stop(4, 'there are no answers', 'use cargo generate, which runs this script');
  setUp();
} catch (error) {
  if (!(error instanceof Stop)) throw error;
  console.error(`Error: ${error.message}\n  Fix: ${error.fix}\n  First delete the empty folder of the new project, which cargo-generate leaves behind.`);
  process.exitCode = error.code;
}
