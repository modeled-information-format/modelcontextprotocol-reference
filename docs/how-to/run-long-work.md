---
diataxis_type: how-to
---

# Run long work as a task

A tool can answer at once with a task, and go on working. The client asks how the task is, and finds the result
there. Use this for work that takes longer than a client waits, such as a report over a year of data. It needs
the feature `tasks`.

1. In `crates/mcpref-custom/Cargo.toml`, add this line under `[dependencies]`:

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
   and delete the lines for `context` and `Caller`. A test cannot look into a task, so it tests the work itself.
5. Run the checks. The safety tests also run the task of the sample arguments, for at most 30 seconds:

   ```bash
   just check
   ```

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

- **A task ends on time.** After its longest time it fails, also if nobody asks for it. The operator can allow
  less with `--max-task-seconds`, which is an hour unless you change it.
- **Only work that waits with `await` can be stopped.** Work that blocks goes on until it ends, and keeps its
  place among the running tasks. The client is told in time that the task failed.
- **Tasks are in memory.** A restart loses them, and so does the end of the input over standard input and output.
  Another copy of the server does not know them, so run one copy, or send the requests for a task to the copy that
  made it. Over HTTP, the header `Mcp-Name` of those requests holds the ID of the task.
- The result can be read for ten minutes after the task ends. The server keeps at most 1,000 tasks, with those
  that have ended, and refuses more until it can drop one.
- With authorization on, one caller can keep at most 100 of them, and can use at most half of the places for running
  tasks, so that others can start one too.
- `task.say` is for the client, and a model may read it. Put nothing private in it.
- If the tool changes something, the second record in the audit log is written when the work ends, not when the
  call is answered.
- With authorization on, only the caller who made a task can read it, answer its questions, or cancel it. Without
  it, whoever knows the ID can.

To keep the tasks somewhere else, implement `TaskProvider` from `mcpref-core`, and give it to the server in
`crates/mcpref-server/src/features/tasks.rs`.
