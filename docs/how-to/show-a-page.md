---
id: da5d3de9-ee92-4c19-9d24-259287ced3ae
type: procedural
created: '2026-12-29T20:04:14Z'
modified: '2026-12-30T03:33:55Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to show a result as a page"
description: "Link a tool to a page, such as a chart."
tags:
  - how-to
  - mcp
  - show-a-page
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /how-to/add-a-tool.md
  - type: relates-to
    target: /reference/command-line.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "How to show a result as a page"
  entity_type: how-to-guide
---

# How to show a result as a page

Do this when the result of a tool is better seen than read, such as a chart or a map. A client that supports the Apps
extension shows the page. Every other client uses the text of the result.

## Prerequisites

- The tools that [CONTRIBUTING.md](../../CONTRIBUTING.md) lists
- A project with the feature `apps`
- A tool of your own in `crates/mcpref-custom`. [Add a tool](add-a-tool.md) shows how to make one

## Steps

1. In `crates/mcpref-custom/Cargo.toml`, add this line under `[dependencies]`:

   ```toml
   mcpref-apps.workspace = true
   ```

2. Copy [page.html](../../crates/mcpref-apps/tests/page.html) to `crates/mcpref-custom/src/forecast.html`. It
   connects to the client, waits for the result, and shows it. Change what it shows.
3. Describe the page, next to the tool. Start the address with `ui://`, and go on with letters, digits, and `-`, `_`,
   `.`, or `/`. Start the page with `<!doctype html>`. Otherwise the program does not compile:

   ```rust
   use mcpref_apps::{Page, Shown};

   struct Forecast;

   impl Page for Forecast {
       const URI: &'static str = "ui://weather/forecast";
       const NAME: &'static str = "forecast";
       const DESCRIPTION: &'static str = "Shows the forecast.";
       const HTML: &'static str = include_str!("forecast.html");
   }
   ```

4. Move the work into a function of its own, here `fn forecast(input: Input) -> Result<Text, ToolError>`. Then name
   the page in the type of the result:

   ```rust
   type Output = Shown<Forecast, Text>;

   async fn run(&self, input: Input, _: CallContext) -> Result<Shown<Forecast, Text>, ToolError> {
       Ok(Shown::new(forecast(input)?))
   }
   ```

5. In the tests at the end of the file, call `forecast(input)` in place of `Tool.run(input, context).await`, and
   delete the lines for `context` and `Caller`. The tests then need no `async`, `.await`, or `tokio`.
6. Run the checks:

   ```bash
   just check
   ```

The server now lists the page as a resource, and the tool links to it.

## Let the page reach other sites

A page reaches nothing outside its frame unless you say so. Name each origin in `SETTINGS`, inside
`impl Page`, and add `Settings` to the `use` line:

```rust
const SETTINGS: Settings = Settings {
    connect: &["https://api.example.com"],
    ..Settings::NONE
};
```

The other settings are `load` for scripts, images, and styles, `frames` for inner pages, `bases` for a `<base>`,
`permissions` for the camera and the like, `domain` for an origin of its own, and `border`.
The program does not compile with an origin that stands for every site, or that is not encrypted. A client may
still allow less, so make the page work without what it asked for.

## Add a tool for the page alone

A page can call the tools of its own server. For a tool that is of no use to a model, such as one that loads the
next part of a map, return `OnlyForPage` instead of `Shown`. A client with pages does not offer that tool to the
model. Other clients do, so make it as safe as any other tool.

## What to keep in mind

- The model reads the result and not the page, so make the result clear by itself.
- If the tool only reads, the limit on the length of a result also holds for one that a page shows. The operator sets it with
  [`--max-result-characters`](../reference/command-line.md).
- Show text from a result with `textContent`, never with `innerHTML`. It can hold words from anywhere.
- The page is part of the program. Anyone who can connect can read it, so put no secret in it.
