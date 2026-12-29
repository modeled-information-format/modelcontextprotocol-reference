---
diataxis_type: how-to
---

# Show a result as a page

A tool can link to a page that shows its result, such as a chart or a map. A client that supports the Apps
extension puts the page in a closed frame. Every other client uses the text of the result. This needs the
feature `apps`.

1. In `crates/mcpref-custom/Cargo.toml`, add this line under `[dependencies]`:

   ```toml
   mcpref-apps.workspace = true
   ```

2. Copy [page.html](../../crates/mcpref-apps/tests/page.html) to `crates/mcpref-custom/src/forecast.html`. It
   connects to the client, waits for the result, and shows it. Change what it shows.
3. Describe the page, next to the tool:

   ```rust
   struct Forecast;

   impl Page for Forecast {
       const URI: &'static str = "ui://weather/forecast";
       const NAME: &'static str = "forecast";
       const DESCRIPTION: &'static str = "Shows the forecast.";
       const HTML: &'static str = include_str!("forecast.html");
   }
   ```

4. Name the page in the type of the result:

   ```rust
   type Output = Shown<Forecast, Text>;

   async fn run(&self, input: Input, _: CallContext) -> Result<Shown<Forecast, Text>, ToolError> {
       Ok(Shown::new(Text(forecast(input)?)))
   }
   ```

5. Run the checks:

   ```bash
   just check
   ```

The server now lists the page as a resource, and the tool links to it.

## Let the page reach other sites

A page reaches nothing outside its frame unless you say so. Name each origin in `SETTINGS`:

```rust
const SETTINGS: Settings = Settings {
    connect: &["https://api.example.com"],
    ..Settings::NONE
};
```

The other settings are for scripts and images, inner pages, the camera and similar permissions, and the border.
The program does not compile with an origin that stands for every site, or that is not encrypted. A client may
still allow less, so the page has to work without what it asked for.

## Add a tool for the page alone

A page can call the tools of its own server. For a tool that is of no use to a model, such as one that loads the
next part of a map, return `OnlyForPage` instead of `Shown`. A client with pages does not offer that tool to the
model. Other clients do, so make it as safe as any other tool.

## What to keep in mind

- The model reads the result and not the page, so the result has to make sense by itself.
- Show text from a result with `textContent`, never with `innerHTML`. It can hold words from anywhere.
- The page is part of the program. Anyone who can connect can read it, so put no secret in it.
