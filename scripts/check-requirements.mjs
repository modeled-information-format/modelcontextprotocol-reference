// Checks that every requirement has a task and evidence, that every cited requirement exists, and that every
// test and file named as evidence exists. Each rule needs such a test, or a reason why it has none.
//
// usage: node scripts/check-requirements.mjs [--show]      --show also prints the evidence for each requirement
// exit:  0 ok, 1 something is missing
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const d = 'docs/specs/reference-server/';
const read = (f) => readFileSync(d + f, 'utf8');
const defined = new Set([...read('requirements.md').matchAll(/^- (\d+\.\d+) /gm)].map((m) => m[1]));
const cited = (text) => {
  const out = new Set();
  for (const [, body] of text.matchAll(/\(([^()]*\d+\.\d+[^()]*)\)/g)) {
    if (/v\d/.test(body)) continue;
    for (const m of body.matchAll(/(\d+)\.(\d+)(?: to (\d+)\.(\d+))?/g)) {
      const end = m[3] ? Number(m[4]) : Number(m[2]);
      for (let i = Number(m[2]); i <= end; i++) out.add(`${m[1]}.${i}`);
    }
  }
  return out;
};
const tasks = cited(read('tasks.md'));
const problems = [];
for (const r of defined) if (!tasks.has(r)) problems.push(`requirement ${r} has no task`);
for (const f of ['tasks.md', 'design.md']) for (const c of cited(read(f))) if (!defined.has(c)) problems.push(`${f} cites ${c}, which does not exist`);
const isTest = (span) => /^[\w-]+: \w+$/.test(span);
const isFile = (span) => /^(scripts|crates|docs|\.github)\/|^(justfile|[\w.]*Dockerfile)$/.test(span);
const NO_TEST = /^(Does|Do) not apply\. |^Known gap, accepted by the owner on \d{4}-\d\d-\d\d\. /;

// Whether a file holds a test function of this name.
const sources = new Map();
function hasTest(crate, test) {
  if (!sources.has(crate)) {
    const texts = ['src', 'tests'].flatMap((folder) => {
      const path = `crates/mcpref-${crate}/${folder}`;
      if (!existsSync(path)) return [];
      return readdirSync(path, { recursive: true }).filter((f) => f.endsWith('.rs')).map((f) => readFileSync(`${path}/${f}`, 'utf8'));
    });
    sources.set(crate, texts.join('\n'));
  }
  return new RegExp(`#\\[(?:tokio::)?test[^\\n]*\\n\\s*(?:async )?fn ${test}\\(`).test(sources.get(crate));
}

let tests = 0;
// Looks at one line of a table, and says what is wrong with its evidence.
function check(page, row, mayHaveReason) {
  const why = row.split(' | ').at(-1).replace(/ \|$/, '');
  const spans = [...why.matchAll(/`([^`]+)`/g)].map((m) => m[1]);
  let shown = 0;
  for (const span of spans) {
    // `conformance.mjs` knows the scenarios, and checks these.
    if (/^suite: [\w-]+$/.test(span)) shown++;
    else if (isTest(span)) {
      const [crate, test] = span.split(': ');
      if (hasTest(crate, test)) { shown++; tests++; } else problems.push(`${page} names the test ${span}, which does not exist`);
    } else if (isFile(span)) {
      if (existsSync(span)) shown++; else problems.push(`${page} names ${span}, which does not exist`);
    } else if (/(?<!:):(?!:)/.test(span) || /[a-z]+[_-][a-z]+[_-][a-z]+/.test(span)) problems.push(`${page}: '${span}' is not written as 'crate: test'`);
  }
  if (shown === 0 && !(mayHaveReason && NO_TEST.test(why))) problems.push(`${page}: this names no test, scenario, or file${mayHaveReason ? ', and gives no reason that starts with "Does not apply." or "Known gap, accepted by the owner on DATE."' : ''}: ${row}`);
}

for (const page of ['extension-rules.md', 'specification-rules.md']) {
  // A table of rules starts with "| Rule |". Other tables hold no rules.
  const tables = read(page).split(/\n\n/).filter((block) => block.startsWith('| Rule |'));
  if (tables.length === 0) problems.push(`${page} has no table of rules`);
  for (const row of tables.flatMap((table) => table.trimEnd().split('\n').slice(2))) check(page, row, true);
}
const evidence = new Map([...read('evidence.md').matchAll(/^\| (\d+\.\d+) \| .* \|$/gm)].map((m) => [m[1], m[0]]));
for (const [number, row] of evidence) {
  if (!defined.has(number)) problems.push(`evidence.md has ${number}, which does not exist`);
  check('evidence.md', row, false);
}
for (const r of defined) if (!evidence.has(r)) problems.push(`requirement ${r} has no evidence`);

if (process.argv.includes('--show')) for (const row of evidence.values()) console.log(row.slice(2, -2).replace(' | ', '  '));
console.log(problems.length ? problems.join('\n') : `ok: ${defined.size} requirements, all with a task and evidence, and ${tests} times a test is named`);
process.exit(problems.length ? 1 : 0);
