// Asks a model the questions in `evaluation/questions.xml` through Claude Code, a real client. The model may use
// only this server, which serves the invented documents in `evaluation/content`. Each question has one right answer.
//
// It is not part of a gate: it needs a Claude account, costs usage, and a model can be wrong by chance.
//
// usage: node scripts/evaluate.mjs [--model NAME]      without it, the client chooses the model
// exit:  0 every answer is right, 1 one is wrong or missing, 2 usage, 4 the client or the server cannot be used
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const SERVER = 'mcpref';
// How long one question may take, in milliseconds.
const LONGEST = 300_000;
const AT_ONCE = 5;

function stop(code, message, fix) {
  console.error(`Error: ${message}\n  Fix: ${fix}`);
  process.exit(code);
}

const args = process.argv.slice(2);
if (args.length !== 0 && !(args.length === 2 && args[0] === '--model' && /^[\w.[\]-]+$/.test(args[1]))) {
  stop(2, 'usage: node scripts/evaluate.mjs [--model NAME]', 'give no option, or the name of one model');
}
if (spawnSync('claude', ['--version']).status !== 0) stop(4, 'cannot run claude', 'install Claude Code, and sign in');

const plain = (text) => text.replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&').trim();
const xml = readFileSync('evaluation/questions.xml', 'utf8');
const pairs = [...xml.matchAll(/<question>([^]*?)<\/question>\s*<answer>([^]*?)<\/answer>/g)].map((m) => ({ question: plain(m[1]), answer: plain(m[2]) }));
if (pairs.length !== xml.split('<qa_pair>').length - 1 || pairs.length === 0) stop(4, 'cannot read evaluation/questions.xml', 'give each qa_pair one question and one answer');

if (spawnSync('cargo', ['build', '-q', '-p', 'mcpref-server', '--features', 'skills'], { stdio: 'inherit' }).status !== 0) stop(4, 'the server cannot be built', 'read the message above');
const { target_directory: target } = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--no-deps'], { encoding: 'utf8', maxBuffer: 1 << 28 }));
// The client starts in an empty folder, so that it finds no instructions and cannot see the answers.
const folder = mkdtempSync(join(tmpdir(), 'evaluation-'));
process.on('exit', () => rmSync(folder, { recursive: true, force: true }));
const config = join(folder, 'mcp.json');
writeFileSync(config, JSON.stringify({ mcpServers: { [SERVER]: { command: join(target, 'debug', 'mcpref'), args: ['stdio', '--content', resolve('evaluation/content')] } } }));

const HOW = `Answer the question with what the MCP server '${SERVER}' offers, and with nothing that you only assume. `
  + 'List its resources first, and read each one that could matter. A resource whose name ends in SKILL.md says how to do a piece of work: '
  + "follow it when it fits. End with one line that holds only 'ANSWER: ' and the answer in the form that the question asks for.";

function ask({ question }) {
  const options = ['-p', '--mcp-config', config, '--strict-mcp-config', '--setting-sources', '', '--no-session-persistence',
    '--tools', 'ListMcpResourcesTool,ReadMcpResourceTool', '--allowedTools', `mcp__${SERVER},ListMcpResourcesTool,ReadMcpResourceTool`,
    '--append-system-prompt', HOW, '--output-format', 'json', ...args];
  return new Promise((done) => {
    const client = spawn('claude', options, { cwd: folder, stdio: ['pipe', 'pipe', 'inherit'], timeout: LONGEST });
    let output = '';
    client.stdout.on('data', (data) => (output += data));
    client.on('error', () => done({ text: '', turns: 0 }));
    client.on('close', () => {
      try {
        const { result, num_turns: turns } = JSON.parse(output);
        done({ text: result ?? '', turns: turns ?? 0 });
      } catch {
        done({ text: output, turns: 0 });
      }
    });
    client.stdin.end(question);
  });
}

const results = [];
const waiting = pairs.map((pair, at) => ({ ...pair, at }));
await Promise.all(Array.from({ length: AT_ONCE }, async () => {
  for (let next = waiting.shift(); next; next = waiting.shift()) results[next.at] = await ask(next);
}));
let right = 0;
for (const [at, { question, answer }] of pairs.entries()) {
  const { text, turns } = results[at];
  const given = [...text.matchAll(/^\W*ANSWER:\W*(.*?)\W*$/gm)].at(-1)?.[1];
  if (given === answer) right++;
  console.log(`${given === answer ? 'right' : 'WRONG'}  ${at + 1}. ${question}\n       ${given ?? `no answer: ${text.slice(0, 300)}`}${given === answer ? '' : `, and not ${answer}`} (${turns} turns)`);
}
console.log(`evaluation: ${right} of ${pairs.length} answers are right`);
process.exit(right === pairs.length ? 0 : 1);
