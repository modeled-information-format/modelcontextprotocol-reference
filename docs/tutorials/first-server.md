---
id: d1bacf30-7942-41d6-be3d-37a0ca307eac
type: procedural
created: '2026-12-30T01:25:03Z'
modified: '2026-12-30T03:33:55Z'
namespace: tutorials/mcp-server
diataxis_type: tutorial
title: "Build your first server"
description: "Make a server from the template, give it a tool of your own, and use it from a client."
tags:
  - tutorials
  - mcp
  - first-server
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /explanation/how-the-server-is-built.md
  - type: relates-to
    target: /how-to/add-a-tool.md
  - type: relates-to
    target: /how-to/run-in-a-container.md
  - type: relates-to
    target: /explanation/what-keeps-the-server-safe.md
  - type: relates-to
    target: /reference/features.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "Build your first server"
  entity_type: tutorial
---

# Build your first server

In this tutorial you make a server that plans walks, give it a tool that says how long a walk takes, and let a model use that
tool to answer a question.

## Prerequisites

Have these ready before you start:

- [`rustup`](https://rustup.rs) with stable Rust and Rust 1.95, and the Rust component `llvm-tools`
- [`just`](https://just.systems), `cargo-llvm-cov`, `cargo-deny`, `actionlint`, and ShellCheck
- Node 22 or later
- `cargo-generate` 0.26 or later
- [Claude Code](https://code.claude.com/docs), which is the client in this tutorial
- a connection to the internet

## 1. Make the project

```bash
cargo generate --git https://github.com/modeled-information-format/modelcontextprotocol-reference \
  --silent --allow-commands --name trails \
  -d description="Plans walks" -d namespace=com.example -d features=stdio,tools
cd trails
```

You should now see a list of files marked `Skipped`, which is expected, and be in the new folder `trails`. The project has two
features: `stdio` lets a client start the server on this computer, and `tools` lets the server have tools.

## 2. Add a tool

```bash
just new tool plan_walk
```

You should now see a last line that starts with `The tool is trails_plan_walk`. You have a working tool with a test. It only gives
a text back so far.

## 3. Give it something to do

Replace everything in `crates/trails-custom/src/plan_walk.rs` with this:

```rust
//! The tool `trails_plan_walk`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use trails_core::CallContext;
use trails_tools::{ReadTool, Registry, Text, ToolError};

/// Adds the tool to the server.
pub fn register(registry: &mut Registry) {
    registry.read(Tool);
}

struct Tool;

/// What the tool takes. The comment of each field tells the client what to put in it.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Input {
    /// The length of the walk in whole kilometers, from 1 to 100.
    kilometers: u32,
    /// How far it goes uphill in all, in meters. Leave it out for a flat walk.
    #[serde(default)]
    climb: u32,
}

impl ReadTool for Tool {
    const NAME: &'static str = "trails_plan_walk";
    const DESCRIPTION: &'static str = "Says how many minutes a walk takes without breaks. Use it to \
        plan a day outside.";
    const OPEN_WORLD: bool = false;
    type Input = Input;
    type Output = Text;

    fn sample() -> Input {
        Input {
            kilometers: 10,
            climb: 300,
        }
    }

    async fn run(&self, input: Input, _: CallContext) -> Result<Text, ToolError> {
        if !(1..=100).contains(&input.kilometers) {
            return Err(ToolError::new(
                "the length is not from 1 to 100 kilometers; plan one day at a time",
            ));
        }
        // Naismith's rule: 5 kilometers in an hour, and an hour more for each 600 meters uphill.
        let minutes = input.kilometers * 12 + input.climb / 10;
        Ok(Text(format!("{minutes} minutes")))
    }
}

#[cfg(test)]
mod tests {
    use trails_core::Caller;

    use super::*;

    async fn run(kilometers: u32, climb: u32) -> Result<Text, ToolError> {
        let context = CallContext::detached(1, Caller::claimed("test"));
        Tool.run(Input { kilometers, climb }, context).await
    }

    #[tokio::test]
    async fn a_climb_takes_longer() {
        assert_eq!(run(10, 0).await.unwrap(), Text("120 minutes".to_owned()));
        assert_eq!(run(10, 300).await.unwrap(), Text("150 minutes".to_owned()));
    }

    #[tokio::test]
    async fn a_walk_that_is_too_long_is_refused() {
        let error = run(101, 0).await.unwrap_err();
        assert!(error.to_string().contains("one day at a time"));
    }
}
```

You should now see `trails_plan_walk` in the first line of the file, and two tests at its end.

You wrote no schema, and no check for a missing or misspelled argument: the server takes both from `Input`.
[Why the server is built from small crates](../explanation/how-the-server-is-built.md#your-tools-have-a-crate-of-their-own)
explains how the work is shared. Only the rule about the length, from 1 to 100, is yours to check.

## 4. Check it

```bash
git add -A
just check
```

The first run builds everything, so it takes a while. It runs the lints, your two tests, and the safety tests that every tool has
to pass. You should now see that it ends without an error, and in its output your tests `a_climb_takes_longer` and
`a_walk_that_is_too_long_is_refused`, each with `ok`.

## 5. Use it

Build the program, and tell Claude Code where it is:

```bash
cargo build --release
claude mcp add trails -- "$PWD/target/release/trails" stdio
claude mcp list
```

You should now see `trails` in the list, as connected. Now ask a question that needs your tool:

```bash
claude -p "Use trails: how long do I walk for 14 km with 450 m uphill?" --allowedTools mcp__trails
```

You should now see the answer 213 minutes, or 3 hours and 33 minutes: 168 minutes for the way and 45 for the climb. The question
names `trails` because the model knows this rule and could answer without your tool.

## 6. See a mistake

Ask for something that the tool refuses:

```bash
claude -p "Use trails to plan one walk of 250 km." --allowedTools mcp__trails
```

You should now see that the model tells you to plan one day at a time, or splits the walk. It read that in your error: "plan one
day at a time".

## 7. Clean up

Take the server out of Claude Code again: run `claude mcp remove trails`. If you then run `claude mcp list`, you should no longer
see `trails`.

## What you have done

You made a server from the template, gave it a tool of your own with tests, and let a model use it. You also saw how the
model deals with an error that you wrote.

## Next

- [Add a tool](../how-to/add-a-tool.md) says what else a tool can do, such as change something.
- [Run the server in a container](../how-to/run-in-a-container.md) has the steps for a minimal image.
- [Why the server is built from small crates](../explanation/how-the-server-is-built.md) says what the parts of your project are for.
- [Understanding what keeps the server safe](../explanation/what-keeps-the-server-safe.md) says what the safety tests protect.
- [Features](../reference/features.md) lists what you can choose when you make a project.
