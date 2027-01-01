---
id: 07872b5c-bfad-45de-864a-f0185f6dfe8e
type: semantic
created: '2027-01-01T05:24:02Z'
modified: '2027-01-01T05:40:00Z'
namespace: reference/mcp-server
diataxis_type: reference
title: "Tasks"
description: "What runs as a task, the states and fields of a task, its limits, its store, and each error of the feature tasks."
tags:
  - reference
  - mcp
  - tasks
temporal:
  '@type': TemporalMetadata
  validFrom: '2027-01-01T05:24:02Z'
  recordedAt: '2027-01-01T05:24:02Z'
relationships:
  - type: relates-to
    target: /how-to/run-long-work.md
  - type: relates-to
    target: /explanation/how-the-server-is-built.md
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /reference/errors.md
  - type: relates-to
    target: /reference/logs.md
  - type: relates-to
    target: /reference/tools.md
  - type: relates-to
    target: /reference/authorization.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "Tasks"
  entity_type: reference-document
---

# Tasks

The feature `tasks` lets a [tool](tools.md) answer a call at once with a task. The work goes on after the answer,
and the client reads the result from the task later. The crate `mcpref-tasks` runs the tasks and keeps them in
memory.

Guide: [Run long work as a task](../how-to/run-long-work.md).
[Why the server is built from small crates](../explanation/how-the-server-is-built.md#little-is-remembered) says
why tasks are in memory.

## Synopsis

```text
mcpref TRANSPORT [--max-tasks NUMBER] [--max-task-seconds SECONDS]
```

## Options

Neither option has an environment variable. [Command line](command-line.md) lists them beside the options of the
other features.

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--max-tasks NUMBER` | 32 | From 1 to 128 | How many tasks may run at once |
| `--max-task-seconds SECONDS` | 3600 | From 1 to 604800, which is a week | The longest that a task may take, whatever its tool allows |

## What runs as a task

Only a call of a tool, `tools/call`, can run as a task. The type of the result of the tool decides:

| `Output` of the tool | Answer to the call |
|---|---|
| `Task<O>` | Always a task |
| `MaybeTask<O>` | A result, or a task. The tool chooses in each call |
| Any other type | Always a result |

`Task::new(LIFETIME, WORK)` takes the longest time that the work may take, and the work.

The server and the client both say that they take tasks, with the extension `io.modelcontextprotocol/tasks`:

| Who | Where |
|---|---|
| The server | In `capabilities.extensions` of the answer to `server/discover` |
| The client | In the capabilities that it sends with a request |

A client that does not name the extension gets [no task](#errors).

The call itself has the [time limit of the tool](tools.md#limits) until the tool gives the task. The time of the
task starts after that.

## Requests

| Method | Parameters | Does |
|---|---|---|
| `tools/call` | Those of a tool | Starts a task. The answer has `resultType` as `task`, and the [fields](#fields-of-a-task) of the task |
| `tasks/get` | `taskId` | Gives the task as it is now |
| `tasks/update` | `taskId`, `inputResponses` | Passes on the answers of the user to the questions of the task |
| `tasks/cancel` | `taskId` | Asks the task to stop |

The client asks how the task is with `tasks/get`, and finds the result there.

## States

| `status` | Meaning | Ended |
|---|---|---|
| `working` | The work runs | No |
| `input_required` | The work waits for answers of the user | No |
| `completed` | The work gave a result. The result can be an error of the tool, with `isError` as true | Yes |
| `failed` | The work took longer than its time, or its code failed | Yes |
| `cancelled` | The client cancelled the task | Yes |

### Moves between the states

| From | To | When |
|---|---|---|
| None | `working` | The tool gives a task, and a place is free |
<!-- only: input -->
| `working` | `input_required` | The work asks the user. When the answers are there, the work goes on |
<!-- end: input -->
| `working`, `input_required` | `completed` | The work ends with a result or with an error of its own |
| `working`, `input_required` | `failed` | The time of the task is over, or the code of the work fails |
| `working`, `input_required` | `cancelled` | The client sends `tasks/cancel` |

A task that has ended keeps its state and its `statusMessage`. Work that blocks can go on after that, and changes
neither.

If the work ends with an error of its own just after a `tasks/cancel`, the task is `completed` with that error, so
that the client learns what the work did.

## Fields of a task

| Field | In | Value |
|---|---|---|
| `taskId` | Every state | A random version-4 UUID, with 36 characters |
| `status` | Every state | One of the [states](#states) |
| `statusMessage` | When there is one | The last text that the work gave with `task.say`. After the task has failed or was cancelled, the message of the server. A model may read it |
| `createdAt` | Every state | The time at which the task started, in UTC, such as `2027-01-01T05:24:02.123+00:00` |
| `lastUpdatedAt` | Every state | The time of the last change to the task, in the same form |
| `ttlMs` | Every state | How long the client can read the task, counted from its start, in milliseconds. See [Limits](#limits) |
| `pollIntervalMs` | Every state | 1000. How long the client should wait between two `tasks/get` requests, in milliseconds |
| `result` | `completed` | The result of the tool, in the form of a [result of a call](tools.md#results) |
| `error` | `failed` | `code` is `-32603`. `message` is the same text as `statusMessage` |
<!-- only: input -->
| `inputRequests` | `input_required` | The questions that wait, each under a key |
<!-- end: input -->

The [limit for the length of a result](tools.md#length-of-a-result) also holds for the result of a task.

## Limits

| Limit | Default | Set with |
|---|---|---|
| Tasks that run at once | 32 | `--max-tasks`, from 1 to 128 |
| Tasks that run at once for one caller with a token | Half of `--max-tasks`, rounded up: 16 | Follows `--max-tasks` |
| Tasks that are kept, running or ended | 1,000 | Fixed |
| Tasks that are kept for one caller with a token | 100 | Fixed |
| Longest time of a task | The time that its tool gives, and at most 3,600 seconds | `--max-task-seconds`, from 1 to 604800 |
| Time that a task can be read after it has ended | 600 seconds | Fixed |

Callers without a token cannot be told apart, so only the limits for all callers count for them.

A call that would go over a limit starts no task. Its answer is an error of the tool:
`the server has too many tasks; try again later`.

Each task runs on a thread of its own. Work that blocks cannot be stopped: it keeps its place among the running
tasks until it really ends, also after its task has failed or was cancelled.

| When | `ttlMs` |
|---|---|
| The task runs | Its longest time and 600 seconds. By default, at most 4,200,000 |
| The task has ended | The time that the work took and 600 seconds |

The server drops a task 600 seconds after it has ended, also if no request comes.

## Store

| Fact | Value |
|---|---|
| Where tasks are kept | In the memory of the program, with their results and their questions |
| What a restart loses | Every task |
| Another copy of the server | Does not know the tasks of this one |
| Which store the feature adds | Always the one in memory, `MemoryTasks`. No option changes it |
| A second store | The server takes one `TaskProvider`. With a second one it stops at the start, with [`parts-invalid`](errors.md#parts-invalid) |

<!-- only: http -->
Over `http`, the header `Mcp-Name` of a `tasks/update` request holds the ID of the task.
<!-- end: http -->

## Who can use a task

| The call that made the task | Who can read it, answer it, or cancel it |
|---|---|
| Had a token | Only the caller with the same name |
| Had no token | Whoever knows the `taskId` |

<!-- only: auth -->
[Authorization](authorization.md#name-of-the-caller) describes the name. A `tasks/update` request for a task whose
tool may change something needs the [scope](authorization.md#scopes) of `--write-scope`.
<!-- end: auth -->

<!-- only: input -->
## Questions of a task

| Fact | Value |
|---|---|
| Where the questions are | In `inputRequests` of the task, each under a key of the form `KEY-NUMBER`, such as `a-0` |
| How the client answers | With `tasks/update`, and `inputResponses` that hold each answer under the key of its question |
| An answer under a key that no question has | Ignored |
| An answer that cannot be read, or that does not fit the question | The question is asked again, under a new key |
| Several questions that the work asks together | They go to the user together |
| A question that the client cannot show | Nothing is asked. The task is `completed` with an error of the tool |
| The time that the user takes | Counts toward the longest time of the task |
<!-- end: input -->

## Cancellation

`tasks/cancel` asks a task to stop.

| What | Effect |
|---|---|
| The task | Becomes `cancelled`. Its `statusMessage` is `the task was cancelled` |
| Work that waits with `await` | Stops there |
| Work that blocks | Goes on until it ends by itself. It can read `task.call().cancelled` to learn that it should stop |
| A task whose tool writes | The `statusMessage` ends with `; the change may have been made, so check before you try again` |
<!-- only: input -->
| Work that waits for the user | Gets an error in place of the answer, and ends |
<!-- end: input -->
| A second `tasks/cancel` for the same task | Succeeds, and changes nothing |
| `tasks/cancel` for a task that is `completed` or `failed` | Succeeds. The task keeps its state, and its result or its error |

If the client cancels the call at the moment when the tool gives the task, no task starts. The answer is an error
of the tool: `the call was cancelled`.

## Errors

| Case | Answer |
|---|---|
| The ID is unknown, the task has expired, or it belongs to another caller | An error with the code `-32602` and `unknown task; it may have expired`. All three get the same answer |
| The tool always answers with a task, and the client does not take tasks | An error with the code `-32021`, before the tool runs. Its `data.requiredCapabilities.extensions` names `io.modelcontextprotocol/tasks` |
| The tool chooses a task for a client that does not take tasks | The same error, after the tool ran. No task starts |
| `tasks/get` from a client that does not take tasks | The same error |
| Too many tasks run or are kept | A result with `isError` as true, and `the server has too many tasks; try again later` |
| The task took longer than its time | The task is `failed`, with `the task took too long` |
| The code of the work failed | The task is `failed`, with `the tool failed; this is a fault in the server` |
| The work gave an error of its own | The task is `completed`, and its `result` has `isError` as true and the message |

The message of a task that failed says what to do next:

| Tool | Added to the message |
|---|---|
| A tool that writes | `; the change may have been made, so check before you try again` |
| A tool that only reads, after the time of the task | `; ask for less` |
| A tool that only reads, after its code failed | Nothing |

A program that is built without the feature `tasks` answers `tasks/get`, `tasks/update`, and `tasks/cancel` with
the code `-32601`.

## Log

| Record | When | Outcome |
|---|---|---|
| `tool_finished` in the log | The call is answered | `task` when a task started. `refused` when there were too many tasks, or the client takes none |
| `task_finished` in the log | The work ends, or the server stops it | `ok`, `error`, `timed_out`, `panicked`, `cancelled`, or `aborted` |
| The second record in the audit log, for a tool that writes | The work really ends, and not when the call is answered | As in `task_finished`. `refused` when there were too many tasks, or the client takes none |

`aborted` says that the server stopped while the task ran. [Logs](logs.md) describes the events and the
[audit log](logs.md#the-audit-log).

## Errors at the start

| Case | Error | Exit code |
|---|---|---|
| `--max-tasks` or `--max-task-seconds` outside its range | [`usage-invalid`](errors.md#usage-invalid) | 2 |
| A second `TaskProvider`, or tasks without tools, in the source code | [`parts-invalid`](errors.md#parts-invalid) | 70 |

## Examples

A tool that always answers with a task of at most ten minutes:

```rust
type Output = Task<Text>;

async fn run(&self, _: Nothing, _: CallContext) -> Result<Task<Text>, ToolError> {
    Ok(Task::new(Duration::from_secs(600), |task| async move {
        task.say("reading the numbers");
        Ok(Text("the report".to_owned()))
    }))
}
```

A server that runs at most 8 tasks at once, each for at most ten minutes:

```text
mcpref TRANSPORT --max-tasks 8 --max-task-seconds 600
```
