---
id: 5eeb7d31-e07b-4685-8ab6-c9b1c8dfde6c
type: procedural
created: '2026-12-29T15:11:24Z'
modified: '2026-12-30T03:33:55Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to tell clients what changed"
description: "Let clients subscribe to changes."
tags:
  - how-to
  - mcp
  - report-changes
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /reference/command-line.md
  - type: relates-to
    target: /explanation/what-keeps-the-server-safe.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "How to tell clients what changed"
  entity_type: how-to-guide
---

# How to tell clients what changed

Do this when your own code provides resources or prompts that change while the server runs. A client can then subscribe
to the changes, and does not have to ask again and again. Mounted files need none of this, because they never change
while the server runs.

## Prerequisites

- The tools that [CONTRIBUTING.md](../../CONTRIBUTING.md) lists
- A project with the feature `subscriptions`
- A terminal in the root folder of the project

## Steps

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

The server now says in `server/discover` that the list can change, and a client that subscribes hears of each change.
When the server stops, the client gets `notifications/cancelled`, and then the result of its subscription.

[Command line](../reference/command-line.md) lists the options for each way to start the server.
<!-- only: auth -->

With authorization on, a subscription ends in the same way after an hour. The client then has to subscribe again with a valid token, and
read again what it needs. [Understanding what keeps the server safe](../explanation/what-keeps-the-server-safe.md#a-token-proves-who-calls)
says why.
<!-- end: auth -->
