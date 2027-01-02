---
id: aa3becbf-1418-4176-b524-ea4fb97cead7
type: procedural
created: '2026-12-29T15:11:24Z'
modified: '2026-12-30T03:33:55Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to ask the user"
description: "Let a tool ask a question before it goes on."
tags:
  - how-to
  - mcp
  - ask-the-user
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /how-to/add-a-tool.md
  - type: relates-to
    target: /how-to/serve-over-http.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /explanation/how-the-server-is-built.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "How to ask the user"
  entity_type: how-to-guide
---

# How to ask the user

Do this when a tool needs something from the user while it works, such as a yes before it goes on.

## Prerequisites

- A project with the feature `input`
- A tool of your own in `crates/mcpref-custom`. [Add a tool](add-a-tool.md) shows how to make one
- A client that can show the question
<!-- only: http -->
- For HTTP, a key, because the server does not start without one.
  [Serve clients over HTTP](serve-over-http.md#try-it-on-this-computer) shows how to make it
<!-- end: http -->

[Command line](../reference/command-line.md) describes `--state-key-file`, which names the file with the key that
signs the answers.

## Steps

1. Add `mcpref-input` (at the same version as `mcpref-server`) under `[workspace.dependencies]` in root `Cargo.toml`
   if it is not already listed, and add this line under `[dependencies]` in `crates/mcpref-custom/Cargo.toml`:

   ```toml
   mcpref-input.workspace = true
   ```

2. Describe the answer. Each field is a text, a number, a boolean, or an enum without data, and its comment is
   what the user reads. So is the comment of each choice in an enum:

   ```rust
   #[derive(Deserialize, JsonSchema)]
   struct Confirm {
       /// Also remove the copies.
       copies: bool,
   }
   ```

3. Add `use mcpref_input::Reply;` at the top of the file. In `run`, change the name of the last argument from `_` to
   `context`. Then ask there, before the tool changes anything:

   ```rust
   let reply = mcpref_input::form::<Confirm>(&context, "confirm", "Remove event 42?")?;
   let Reply::Accepted(confirm) = reply else {
       return Err(ToolError::new("not removed: the user said no"));
   };
   ```

   `"confirm"` names the question within the call. Give each question its own name. Pass the
   error on with `?` as it is: in an error of your own, the question would not reach the user.

When a client calls the tool now, the user sees "Remove event 42?", and the tool goes on only after a yes.

## What to keep in mind

- **Do not change anything before the last question.** The tool runs from the top again after each round of answers.
- **Do not put a time or another value that always changes in a question.** The user would be asked again each time.
- **Never ask for a password or another secret in a form**, because the client reads the answer. Send the user
  to a page of your own with `mcpref_input::page`. An accepted page means that the user agreed to open it, not
  that they finished there. Put nothing private in its address, and nothing that lets in whoever opens it. On
  the page, check that the person who opened it is the user who was asked.
- The user has ten minutes for each round. After that the call has to start again.
- If something may happen only once, check that in the system you change. A call can be repeated with the same answers.
- If the client cannot show the question, the call is refused with the code `-32021`.

[Why the server is built from small crates](../explanation/how-the-server-is-built.md#little-is-remembered) says where the state of a
question is kept.

Prompts and resources that you write in code can ask in the same way. Where the question has no answer yet, they
return `context.input.respond()`.
