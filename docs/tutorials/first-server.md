---
diataxis_type: tutorial
title: Build your first server
description: Make a server from the template, give it a tool of your own, and use it from a client.
---

# Build your first server

In this tutorial you make a server that plans walks. It has one tool, which says how long a walk takes. At the
end, a model uses it to answer a question.

You need the tools that [CONTRIBUTING.md](../../CONTRIBUTING.md) lists, `cargo-generate` 0.26 or later, and
[Claude Code](https://code.claude.com/docs) as the client. Another client works too, if it knows the
2026-07-28 version of the protocol.

## 1. Make the project

```bash
cargo generate --git https://github.com/modeled-information-format/modelcontextprotocol-reference \
  --silent --allow-commands --name trails \
  -d description="Plans walks" -d namespace=com.example -d features=stdio,tools
cd trails
```

`stdio` lets a client start the server on this computer, and `tools` lets the server have tools. The code of
all other features is left out. The list of files marked `Skipped` is expected.

## 2. Add a tool

```bash
just new tool plan_walk
```

You now have a working tool with a test. Its last line of output says that it is called `trails_plan_walk`. The first
part of the name keeps it apart from the tools of other servers.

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

There is no schema to write, and the server refuses a missing, misspelled, or mistyped argument by itself. It takes both
from `Input`. Only the rule about the length, from 1 to 100, is yours to check.

## 4. Check it

```bash
git add -A
just check
```

This formats nothing for you, but it runs the lints, your two tests, and the safety tests that every tool has to
pass. The first run also builds everything, so it takes a while.

## 5. Use it

Build the program, and tell Claude Code where it is:

```bash
cargo build --release
claude mcp add trails -- "$PWD/target/release/trails" stdio
claude mcp list
```

The list shows `trails` as connected. Now ask a question that needs your tool:

```bash
claude -p "Use trails: how long do I walk for 14 km with 450 m uphill?" --allowedTools mcp__trails
```

The answer is 213 minutes, or 3 hours and 33 minutes: 168 minutes for the way and 45 for the climb. The question
names `trails` because the model knows this rule and could answer without your tool.

## 6. See a mistake

Ask for something that the tool refuses:

```bash
claude -p "Use trails to plan one walk of 250 km." --allowedTools mcp__trails
```

The model reads your error, "plan one day at a time", and tells you so or splits the walk. That is why an
error says what to do next.

To take the server out of Claude Code again, run `claude mcp remove trails`.

## Next

- [Add a tool](../how-to/add-a-tool.md) says what else a tool can do, such as change something.
- [Features](../reference/features.md) lists what you can choose when you make a project.
- [Run the server in a container](../how-to/run-in-a-container.md) when others are to use it.
