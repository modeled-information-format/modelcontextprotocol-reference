---
diataxis_type: how-to
---

# Add a tool

You need the tools that [CONTRIBUTING.md](../../CONTRIBUTING.md) lists.

1. Create the tool. This makes one file and adds one line to the list in
   `crates/mcpref-custom/src/lib.rs`:

   ```bash
   just new tool get_forecast
   ```

2. Open `crates/mcpref-custom/src/get_forecast.rs`. Change:
   - `DESCRIPTION`, to say when to use the tool and what it returns. A model reads it to choose the tool.
   - `Input`, to the arguments. The comment of each field becomes its description.
     Types inside it have to refuse a misspelled name themselves, so every struct and enum there needs
     `#[serde(deny_unknown_fields)]`, except a struct that flattens a map to keep any name. If the server
     cannot check a type, it does not start, and the error lists the rules. The comment of `Input` in
     `mcpref-tools` explains them, with the few mistakes that the server cannot see. The most likely one
     is in an enum with a tag: write a variant without fields as `All {}`, not `All`.
   - `sample`, to arguments that give a result. The safety tests use them.
   - `run`, to the work itself. In an error, say what was wrong and what to do next. Each call has a
     thread of its own, so the work may block. After the time limit the client gets an answer, but work
     that blocks goes on until it ends.
   - `OPEN_WORLD`, to `true` if the tool reaches other systems.
3. Correct the tests at the end of the file.
4. Run the checks. The safety tests find the new tool by themselves:

   ```bash
   just check
   ```

## If the tool changes something

Implement `WriteTool` instead of `ReadTool`, here and in the `use` line, and add it with `registry.write`. It has no
`sample`. In its place you give:

- `target`: what a call changes, for the audit log, such as `event 42`. Never put private text in it.
- `stand_in`: the same tool with a harmless replacement for what it changes. The safety tests use only
  this, so that they never make a real change.

Clients see two more constants, and may ask the user because of them. Set `DESTRUCTIVE` to `false` if the tool only adds
something, and `IDEMPOTENT` to `true` if a second call with the same arguments changes nothing more.

The tool stays off until the server is started with `--allow-writes` and `--audit-file PATH`.

<!-- only: tasks -->
## If the work takes long

A call may take 30 seconds, or what the tool sets as `TIME_LIMIT`. For longer work,
[run it as a task](run-long-work.md).
<!-- end: tasks -->

<!-- only: apps -->
## If the result is better seen than read

[Show it as a page](show-a-page.md), such as a chart or a map.
<!-- end: apps -->

<!-- only: http -->
## If a proxy should see an argument

Over HTTP, a client can repeat an argument in a header, so that a proxy can send the call to the right place
without reading its body. Name the header on the field. This one becomes `Mcp-Param-Region`:

```rust
/// The region to look in.
#[schemars(extend("x-mcp-header" = "Region"))]
region: String,
```

The field has to be in `Input` itself, and be a text, a whole number, or a yes or no, but not an `Option`. No two
names may be the same, whatever their capital letters. Otherwise the server does not start, because clients would
leave the tool out. Never do this with private text: proxies often log headers.
<!-- end: http -->

## If the tool can return a lot

If the tool only reads, a result of more than 25,000 characters is refused, not shortened. The operator can change that
number with `--max-result-characters`. Add a `cursor` to `Input`, and use
`page_items` or `page_text` from `mcpref-tools`.

<!-- only: example -->
`mcpref_list_notes` in `crates/mcpref-example` shows how.

## Delete the samples

1. Delete the folder `crates/mcpref-example` and the file `crates/mcpref-server/tests/samples.rs`.
2. In `Cargo.toml`, delete the member `crates/mcpref-example` and the section
   `[workspace.dependencies.mcpref-example]`.
3. In `crates/mcpref-server/Cargo.toml`, delete:
   - the `[[test]]` section named `samples`
   - `"example"` from `default`
   - the line that starts with `example =`
   - the line that starts with `mcpref-example =`
   - `"example"` from the `[[test]]` sections named `subscriptions` and `telemetry`, if they are there
4. In `crates/mcpref-server/src/features.rs`, delete `mcpref_example::register,` and the line above it.
5. The files `subscriptions.rs` and `telemetry.rs` in `crates/mcpref-server/tests` call the samples, if you have
   these files. Put tools of your own there, with their arguments: one that only reads in place of
   `mcpref_list_notes`, and one that writes in place of `mcpref_save_note` and refuses a text of
   only spaces. The second file checks that no log holds private text, so keep it.
6. Delete this section and the sentence before it. Then run `just fmt` and `just check`.
<!-- end: example -->
