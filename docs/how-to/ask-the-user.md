---
diataxis_type: how-to
---

# Ask the user

A tool can ask the user a question while it works, such as whether to go on. This needs the feature `input`,
and a client that can show the question.

1. In `crates/mcpref-custom/Cargo.toml`, add this line under `[dependencies]`:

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

<!-- only: http -->
Over HTTP, a server with this feature starts only with a key.
[Serve clients over HTTP](serve-over-http.md#try-it-on-this-computer) shows how to make one.
<!-- end: http -->

## What to keep in mind

- **The tool runs from the top each time.** At a question without an answer it stops at the `?`. The client
  asks the user and sends the call again with the answer. So do not change anything before the last question.
- **An answer counts only for the question that the user saw.** If the message, the fields, or the address
  are different when the tool runs again, the user is asked again. So do not put a time or another value that
  always changes in a question.
- **Never ask for a password or another secret in a form**, because the client reads the answer. Send the user
  to a page of your own with `mcpref_input::page`. An accepted page means that the user agreed to open it, not
  that they finished there. Put nothing private in its address, and nothing that lets in whoever opens it. On
  the page, check that the person who opened it is the user who was asked.
- The user has ten minutes for each round. After that the call has to start again.
- The answers travel through the client, signed but not encrypted. A changed one is refused, but a call can be
  repeated with the same answers. If something may happen only once, check that in the system you change.
- If the client cannot show the question, the call is refused with the code `-32021`.

Prompts and resources that you write in code can ask in the same way. Where the question has no answer yet, they
return `context.input.respond()`.
