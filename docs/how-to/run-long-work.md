---
id: 2bd0dff8-02c8-44b1-bb8f-682ba0c80048
type: procedural
created: '2026-12-29T20:04:13Z'
modified: '2027-01-01T05:40:00Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to run long work as a task"
description: "Answer at once, and let the client fetch the result later."
tags:
  - how-to
  - mcp
  - run-long-work
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /how-to/add-a-tool.md
  - type: relates-to
    target: /how-to/ask-the-user.md
  - type: relates-to
    target: /reference/logs.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /explanation/how-the-server-is-built.md
  - type: relates-to
    target: /reference/tasks.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "How to run long work as a task"
  entity_type: how-to-guide
---

# How to run long work as a task

Do this when the work of a tool takes longer than a client waits, such as a report over a year of data. The tool
answers at once with a task, and the client finds the result there later.

## Prerequisites

- The tools that [CONTRIBUTING.md](../../CONTRIBUTING.md) lists
- A project with the feature `tasks`
- A tool of your own in `crates/mcpref-custom`. [Add a tool](add-a-tool.md) shows how to make one
- A client that takes tasks

## Steps

1. Add `mcpref-tasks` (at the same version as `mcpref-server`) under `[workspace.dependencies]` in root `Cargo.toml`
   if it is not already listed, and add this line under `[dependencies]` in `crates/mcpref-custom/Cargo.toml`:

   ```toml
   mcpref-tasks.workspace = true
   ```

2. Move the work into a function of its own, such as
   `async fn make_report(input: Input) -> Result<Text, ToolError>`.
3. Let the tool return a task that calls it. The first argument is the longest time that the work may take:

   ```rust
   use std::time::Duration;
   use mcpref_tasks::Task;
   ```

   ```rust
   type Output = Task<Text>;

   async fn run(&self, input: Input, _: CallContext) -> Result<Task<Text>, ToolError> {
       Ok(Task::new(Duration::from_secs(600), |task| async move {
           task.say("reading the numbers");
           make_report(input).await
       }))
   }
   ```

4. In the tests at the end of the file, call `make_report(input).await` in place of `Tool.run(input, context).await`,
   and delete the lines for `context` and `Caller`.
5. Run the checks. The safety tests also run the task of the sample arguments, for at most 30 seconds:

   ```bash
   just check
   ```

When the checks pass, the tool answers a call with a task, and the client finds the result in that task.

## If a client takes no tasks

A client that takes no tasks is refused with the code `-32021`, before `run` starts. If the tool can also answer
such a client, return `MaybeTask<Text>`, and give a task only when `context.background.is_offered()`.

<!-- only: input -->
## Ask the user while the task runs

Put the questions in `task.ask`. The task waits for the answers, and then goes on from there:

```rust
let reply = task
    .ask(|context| Ok(mcpref_input::form::<Confirm>(context, "confirm", "Send it?")?))
    .await?;
```

- The time that the user takes counts toward the longest time of the task, so allow for it.
- Only the questions run again when the answers are there, so do nothing else in `task.ask`.
- If the client cannot show the question, `task.ask` gives an error.
- To ask before the task starts, ask in `run` as [any other tool does](ask-the-user.md).
<!-- end: input -->

## What to keep in mind

- **Allow enough time.** After its longest time a task fails. The operator can allow less with `--max-task-seconds`.
- **Wait with `await` in the work.** The server cannot stop work that blocks, and that work keeps its place among the
  running tasks until it ends.
- **Run one copy of the server,** or send the requests for a task to the copy that made it. Over HTTP, the header
  `Mcp-Name` of those requests holds the ID of the task.
- **Do not count on a task after a restart.** A restart loses all tasks, and so does the end of the input over standard
  input and output.
- The result can be read for ten minutes after the task ends. The server keeps at most 1,000 tasks, with those
  that have ended, and refuses more until it can drop one.
- `task.say` is for the client, and a model may read it. Put nothing private in it.
- If the tool changes something, the second record in the [audit log](../reference/logs.md#the-audit-log) is written when
  the work ends, not when the call is answered.
- With authorization on, only the caller who made a task can read it, answer its questions, or cancel it. Without
  it, whoever knows the ID can.

[Command line](../reference/command-line.md) lists the options for tasks, with the limits for one caller.
[Tasks](../reference/tasks.md) lists the states, the fields, the limits, and the errors of a task.
[Why the server is built from small crates](../explanation/how-the-server-is-built.md#little-is-remembered) says why tasks are in memory.

The feature `tasks` always keeps the tasks in memory. The server takes one `TaskProvider` and refuses a second, so a
feature of your own cannot add another store beside it (`mcpref-server` comes from crates.io, so you cannot edit it in
place).
