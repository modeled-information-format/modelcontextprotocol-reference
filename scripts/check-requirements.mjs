// Checks that every requirement has a task, and that every cited requirement exists.
import { readFileSync } from 'node:fs';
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
console.log(problems.length ? problems.join('\n') : `ok: ${defined.size} requirements, all with a task`);
process.exit(problems.length ? 1 : 0);
