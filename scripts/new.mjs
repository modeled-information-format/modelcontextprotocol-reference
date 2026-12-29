// Adds a working sample of a tool or a feature to this project, with a test.
//
// usage: node scripts/new.mjs tool NAME
//        node scripts/new.mjs feature NAME
// exit:  0 ok, 2 usage, 3 it exists already, 4 a file is not as expected
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

const KEYWORDS = new Set(('abstract as async await become box break const continue crate do dyn else enum extern false final fn for gen '
  + 'if impl in let loop macro match mod move mut override priv pub ref return self static struct super trait true try type typeof '
  + 'unsafe unsized use virtual where while yield').split(' '));

class Stop extends Error {
  constructor(code, message, fix) {
    super(message);
    this.code = code;
    this.fix = fix;
  }
}

const read = (path) => {
  if (!existsSync(path)) throw new Stop(4, `cannot find ${path}`, 'run this in the root folder of the project');
  return readFileSync(path, 'utf8');
};

// Nothing is written until every change is known to fit.
const changes = new Map();
const created = [];
const text = (path) => changes.get(path) ?? read(path);
function insert(path, pattern, line, why) {
  const old = text(path);
  const match = pattern.exec(old);
  if (!match) throw new Stop(4, `cannot find ${why} in ${path}`, 'put it back as the template has it, or add the lines by hand');
  const at = match.index + match[0].length;
  changes.set(path, old.slice(0, at) + line + old.slice(at));
}
function create(path, content) {
  if (existsSync(path)) throw new Stop(3, `${path} exists already`, 'choose another name');
  changes.set(path, content.trimStart());
  created.push(path);
}

function tool(prefix, snake) {
  if (snake === 'register') throw new Stop(2, "'register' is used by the list of tools", 'choose another name');
  const name = `${prefix.replaceAll('-', '_')}_${snake}`;
  if (name.length > 128) throw new Stop(2, `the tool's name would have ${name.length} characters`, 'use at most 128');
  const list = `crates/${prefix}-custom/src/lib.rs`;
  if (!existsSync(list)) throw new Stop(4, 'this project was generated without tools', 'generate it again with the feature tools');
  create(`crates/${prefix}-custom/src/${snake}.rs`, `
//! The tool \`${name}\`.

use ${prefix.replaceAll('-', '_')}_core::CallContext;
use ${prefix.replaceAll('-', '_')}_tools::{ReadTool, Registry, Text, ToolError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Adds the tool to the server.
pub fn register(registry: &mut Registry) {
    registry.read(Tool);
}

struct Tool;

/// What the tool takes. The comment of each field tells the client what to put in it.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Input {
    /// The text to give back.
    text: String,
}

// For a tool that changes something, implement \`WriteTool\` and add it with \`registry.write\`.
impl ReadTool for Tool {
    const NAME: &'static str = "${name}";
    const DESCRIPTION: &'static str = "Gives a text back. Replace this with when to use the tool, \\
        and what it returns.";
    // Set this to \`true\` when the tool reaches systems outside this server.
    const OPEN_WORLD: bool = false;
    type Input = Input;
    type Output = Text;

    fn sample() -> Input {
        Input {
            text: "sample".to_owned(),
        }
    }

    async fn run(&self, input: Input, _: CallContext) -> Result<Text, ToolError> {
        if input.text.is_empty() {
            return Err(ToolError::new("the text is empty; give it some words"));
        }
        Ok(Text(input.text))
    }
}

#[cfg(test)]
mod tests {
    use ${prefix.replaceAll('-', '_')}_core::Caller;

    use super::*;

    async fn run(text: &str) -> Result<Text, ToolError> {
        let input = Input {
            text: text.to_owned(),
        };
        let context = CallContext::detached(1, Caller::claimed("test"));
        Tool.run(input, context).await
    }

    #[tokio::test]
    async fn the_text_comes_back() {
        assert_eq!(run("hello").await.unwrap(), Text("hello".to_owned()));
    }

    #[tokio::test]
    async fn an_empty_text_is_refused() {
        assert!(run("").await.unwrap_err().to_string().contains("empty"));
    }
}
`);
  insert(list, /_tools::tools! \{\n(?: {4}(?:\/\/.*|\w+,)\n)*/, `    ${snake},\n`, 'the list of tools');
  return `The tool is ${name}. Edit crates/${prefix}-custom/src/${snake}.rs, then run: just check`;
}

function feature(prefix, snake) {
  const kebab = snake.replaceAll('_', '-');
  const lib = prefix.replaceAll('-', '_');
  const pascal = snake.split('_').map((part) => part[0].toUpperCase() + part.slice(1)).join('');
  const root = `crates/${prefix}-${kebab}`;
  const server = `crates/${prefix}-server`;
  if (existsSync(root)) throw new Stop(3, `${root} exists already`, 'choose another name');
  const taken = /const TAKEN: [^=]+= \[([^\]]+)\]/.exec(read(`crates/${prefix}-core/src/server.rs`));
  if (!taken) throw new Stop(4, 'cannot find the list of protocol methods', 'put TAKEN back as the template has it');
  if (kebab === 'default' || taken[1].includes(`"${kebab}/"`) || taken[1].includes(`"${kebab}"`)) {
    throw new Stop(2, `'${kebab}' is used by the protocol or by Cargo`, 'choose another name');
  }
  const namespace = /NAMESPACE: &str = "([^"]+)"/.exec(read(`${server}/src/about.rs`))?.[1];
  if (!namespace) throw new Stop(4, `cannot find NAMESPACE in ${server}/src/about.rs`, 'put it back as the template has it');

  create(`${root}/Cargo.toml`, `
[package]
name = "${prefix}-${kebab}"
description = "The ${kebab} extension"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
repository.workspace = true
readme = "../../README.md"
keywords = ["mcp", "server", "protocol"]
categories = ["network-programming"]
publish = false

[lints]
workspace = true

[dependencies]
${prefix}-core.workspace = true
rmcp.workspace = true
serde_json.workspace = true

[dev-dependencies]
tokio = { workspace = true, features = ["macros"] }
`);
  create(`${root}/src/lib.rs`, `
//! The \`${kebab}\` extension, with one sample method.

use ${lib}_core::{Answer, CallContext, ExtensionProvider};
use rmcp::ErrorData;
use rmcp::model::JsonObject;
use serde_json::Value;

/// Answers the methods of the extension.
#[derive(Debug, Clone, Copy, Default)]
pub struct ${pascal};

impl ExtensionProvider for ${pascal} {
    fn identifier(&self) -> &'static str {
        "${namespace}/${kebab}"
    }

    fn methods(&self) -> &'static [&'static str] {
        &["${kebab}/echo"]
    }

    fn handle(
        &self,
        _: &'static str,
        params: Option<Value>,
        _: CallContext,
    ) -> Answer<'_, JsonObject> {
        Box::pin(async move {
            let text = params.as_ref().and_then(|params| params.get("text")).cloned();
            let text = text.ok_or_else(|| ErrorData::invalid_params("give a 'text'", None))?;
            Ok(JsonObject::from_iter([("text".to_owned(), text)]))
        })
    }
}
`);
  create(`${root}/tests/${snake}.rs`, `
//! The \`${kebab}\` extension.

#[cfg(test)]
mod ${snake} {
    use ${lib}_${snake}::${pascal};
    use ${lib}_core::{CallContext, Caller, ExtensionProvider};
    use serde_json::json;

    #[tokio::test]
    async fn the_text_comes_back_and_a_missing_one_is_refused() {
        let method = ${pascal}.methods()[0];
        let context = || CallContext::detached(1, Caller::claimed("test"));
        let params = Some(json!({"text": "hello"}));
        let answer = ${pascal}.handle(method, params, context()).await.unwrap();
        assert_eq!(answer["text"], "hello");
        let error = ${pascal}.handle(method, None, context()).await.unwrap_err();
        assert!(error.message.contains("text"));
    }
}
`);
  create(`${server}/src/features/${snake}.rs`, `
//! Joins the \`${kebab}\` extension to the program.

use std::sync::Arc;

use clap::ArgMatches;
use ${lib}_core::ServerBuilder;

use crate::{Feature, StartError};

/// The extension.
pub struct ${pascal};

impl Feature for ${pascal} {
    fn add(&self, _: &ArgMatches, builder: ServerBuilder) -> Result<ServerBuilder, StartError> {
        Ok(builder.extension(Arc::new(${lib}_${snake}::${pascal})))
    }
}
`);
  insert('Cargo.toml', /^members = \[\n(?: {4}"[^"]+",\n)*/m, `    "${root}",\n`, 'the list of crates');
  insert('Cargo.toml', /^\[workspace\.dependencies\]\n(?:[^\n]+\n)+/m, `\n[workspace.dependencies.${prefix}-${kebab}]\npath = "${root}"\nversion = "${version()}"\n`, 'the dependencies');
  insert(`${server}/Cargo.toml`, /^\[features\]\n(?:[^\n]+\n)*/m, `${kebab} = ["dep:${prefix}-${kebab}"]\n`, 'the features');
  insert(`${server}/Cargo.toml`, /^\[dependencies\]\n/m, `${prefix}-${kebab} = { workspace = true, optional = true }\n`, 'the dependencies');
  const list = `${server}/src/features.rs`;
  insert(list, /^use crate::\{Feature, Transport\};\n\n/m, `#[cfg(feature = "${kebab}")]\nmod ${snake};\n`, 'the modules');
  // At the end, because the first ones may prepare something for the others.
  insert(list, /^pub\(crate\) const FEATURES: [^=]+= &\[\n(?: {4}[^\n]+\n)*/m, `    #[cfg(feature = "${kebab}")]\n    &${snake}::${pascal},\n`, 'the list of features');
  return `The Cargo feature ${kebab} is off by default. Edit ${root}/src/lib.rs, then run: just check`;
}

const version = () => /^version = "([^"]+)"/m.exec(read('Cargo.toml'))?.[1] ?? '0.1.0';

// Formats the files, or the text if there is one.
function rustfmt(files, input) {
  const format = spawnSync('rustfmt', ['--edition', '2024', ...files], { encoding: 'utf8', input });
  if (format.status !== 0) throw new Stop(4, `rustfmt could not format the code: ${format.stderr ?? format.error}`, 'install rustfmt, then run: just fmt');
  return format.stdout;
}

function main([kind, name, ...rest]) {
  const make = { tool, feature }[kind];
  if (!make || !name || rest.length > 0) throw new Stop(2, 'usage: just new tool NAME, or just new feature NAME', 'give one kind and one name');
  const snake = name.replaceAll('-', '_');
  if (!/^[a-z][a-z0-9]*(?:_[a-z0-9]+)*$/.test(snake) || snake.length > 40) {
    throw new Stop(2, `'${name}' is not a name that can be used`, 'use at most 40 lower-case letters, digits, and single underscores, and start with a letter');
  }
  if (KEYWORDS.has(snake)) throw new Stop(2, `'${name}' is a word of the Rust language`, 'choose another name');
  read('Cargo.toml');
  const server = readdirSync('crates').find((folder) => folder.endsWith('-server') && existsSync(`crates/${folder}/src/about.rs`));
  if (!server) throw new Stop(4, 'cannot find the crate of the program', 'run this in the root folder of the project');
  const done = make(server.slice(0, -'-server'.length), snake);
  // The formatter also wants the modules in order, so a list gets its new line in the right place.
  for (const [path, content] of changes) {
    if (path.endsWith('.rs') && !created.includes(path)) changes.set(path, rustfmt([], content));
  }
  for (const [path, content] of changes) {
    mkdirSync(dirname(join('.', path)), { recursive: true });
    writeFileSync(path, content);
    console.log(`wrote ${path}`);
  }
  // The order of imports and the length of lines depend on the names.
  rustfmt(created.filter((path) => path.endsWith('.rs')));
  console.log(done);
}

try {
  main(process.argv.slice(2));
} catch (error) {
  if (!(error instanceof Stop)) throw error;
  console.error(`Error: ${error.message}\n  Fix: ${error.fix}`);
  process.exitCode = error.code;
}
