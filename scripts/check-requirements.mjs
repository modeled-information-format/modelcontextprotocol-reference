// Checks that every requirement has a task, that every cited requirement exists, and that every test that
// `extension-rules.md` names exists. Each rule there needs such a test, or a reason why it has none.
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
const named = [...read('extension-rules.md').matchAll(/`([\w-]+): (\w+)`/g)];
for (const row of read('extension-rules.md').split('\n').filter((line) => /^\| (?!Rule \|)/.test(line))) {
  const why = row.split(' | ').at(-1);
  const spans = [...why.matchAll(/`([^`]+)`/g)].map((m) => m[1]);
  const isTest = (span) => /^[\w-]+: \w+$/.test(span);
  for (const span of spans) if (!isTest(span) && (/(?<!:):(?!:)/.test(span) || /[a-z]+[_-][a-z]+[_-][a-z]+/.test(span))) problems.push(`extension-rules.md: '${span}' is not written as 'crate: test'`);
  for (const span of spans) if (span.startsWith('scripts/') && !existsSync(span)) problems.push(`extension-rules.md names ${span}, which does not exist`);
  if (!spans.some(isTest) && !/^(Does|Do) not apply|^`scripts\//.test(why)) problems.push(`extension-rules.md: this rule names no test, and gives no reason that starts with "Does not apply" or a file in scripts/: ${row}`);
}
if (named.length === 0) problems.push('extension-rules.md names no test');
for (const [, crate, test] of named) {
  const files = ['src', 'tests'].flatMap((folder) => {
    try { return readdirSync(`crates/mcpref-${crate}/${folder}`).filter((f) => f.endsWith('.rs')).map((f) => `crates/mcpref-${crate}/${folder}/${f}`); } catch { return []; }
  });
  const found = files.some((file) => new RegExp(`#\\[(?:tokio::)?test[^\\n]*\\n\\s*(?:async )?fn ${test}\\(`).test(readFileSync(file, 'utf8')));
  if (!found) problems.push(`extension-rules.md names the test ${crate}: ${test}, which does not exist`);
}
console.log(problems.length ? problems.join('\n') : `ok: ${defined.size} requirements, all with a task, and ${named.length} named tests`);
process.exit(problems.length ? 1 : 0);
