---
diataxis_type: how-to
---

# Tell clients what changed

A client can subscribe to changes, so that it does not have to ask again and again. This needs the feature
`subscriptions`. Mounted files never change while the server runs, so this is for resources or prompts that your own code
provides.

1. Create a crate for them:

   ```bash
   just new feature forecasts
   ```

2. Replace everything in `crates/mcpref-forecasts/src/lib.rs`. The sample there is an extension, and you need a
   provider of resources, which keeps a `Changes`:

   ```rust
   //! Forecasts that change while the server runs.

   use std::sync::{Mutex, PoisonError};

   use mcpref_core::{Answer, CallContext, Change, Changes, ResourceProvider};
   use rmcp::model::{
       ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult, Resource, ResourceContents,
   };

   const OSLO: &str = "forecast:oslo";

   /// The forecasts.
   #[derive(Default)]
   pub struct Forecasts {
       changes: Changes,
       oslo: Mutex<String>,
   }

   impl Forecasts {
       /// Takes a new forecast, and then tells clients.
       pub fn set(&self, text: &str) {
           text.clone_into(&mut self.oslo.lock().unwrap_or_else(PoisonError::into_inner));
           self.changes.report(&Change::Resource {
               uri: OSLO.to_owned(),
           });
       }
   }

   impl ResourceProvider for Forecasts {
       fn resources(&self) -> Vec<Resource> {
           vec![Resource::new(OSLO, "oslo")]
       }

       fn owns(&self, uri: &str) -> bool {
           uri == OSLO
       }

       fn read(
           &self,
           request: ReadResourceRequestParams,
           _: CallContext,
       ) -> Answer<'_, ReadResourceResponse> {
           let text = self
               .oslo
               .lock()
               .unwrap_or_else(PoisonError::into_inner)
               .clone();
           let content = ResourceContents::text(text, request.uri);
           Box::pin(async move { Ok(ReadResourceResult::new(vec![content]).into()) })
       }

       fn changes(&self) -> Option<Changes> {
           Some(self.changes.clone())
       }
   }
   ```

   Report a change **after** you have made it. Use `Change::Resources` when the list itself changed. For prompts,
   implement `PromptProvider`, and use `Change::Prompts`.
3. In `crates/mcpref-server/src/features/forecasts.rs`, add the provider in place of the extension. For prompts, use
   `builder.prompts`:

   ```rust
   let forecasts = Arc::new(mcpref_forecasts::Forecasts::default());
   Ok(builder.resources(forecasts))
   ```

   Whatever learns of news, such as a thread that you start here, needs a clone of this `Arc` to call `set`.
4. Replace the sample test in `crates/mcpref-forecasts/tests/forecasts.rs` with one for your provider. In the
   crate's `Cargo.toml`, delete the dependencies that you no longer use.
5. Format the code, and run the checks:

   ```bash
   just fmt
   just check
   ```

6. Start the server with the new feature, which is off by default:

   <!-- only: stdio -->
   ```bash
   cargo run --features forecasts -- stdio
   ```

   <!-- end: stdio -->
   <!-- only: http -->
   Over HTTP, use `cargo run --features forecasts,http -- http`, with the options that you use there.
   <!-- end: http -->

The server then says in `server/discover` that the list can change. A report never waits for a client, and a
change that happens many times before the client hears of it is told once. When the server stops, each client gets
`notifications/cancelled` and then the result of its subscription, so it knows that it hears no more.
<!-- only: auth -->

With authorization on, a subscription ends in the same way after an hour, because the token may have expired. The client
subscribes again with a valid one, and reads again what it needs, because it may have missed a change in between.
<!-- end: auth -->
