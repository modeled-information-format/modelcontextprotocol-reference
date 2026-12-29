---
diataxis_type: how-to
---

# Tell clients what changed

A client can subscribe to changes, so that it does not have to ask again and again. This needs the feature
`subscriptions`. Mounted files never change while the server runs, so this is for resources, prompts, or tools
that a feature of your own provides in code. [Add a feature](add-a-feature.md) says how to make one.

1. Keep a `Changes` in your provider:

   ```rust
   #[derive(Default)]
   struct Forecasts {
       changes: mcpref_core::Changes,
   }
   ```

2. Return a copy of it from the provider's function `changes`:

   ```rust
   fn changes(&self) -> Option<Changes> {
       Some(self.changes.clone())
   }
   ```

3. Report each change **after** you have made it:

   ```rust
   self.changes.report(&Change::Resource { uri: "forecast:oslo".to_owned() });
   ```

   Use `Change::Resources`, `Change::Prompts`, or `Change::Tools` when the list itself changed.

The server then says in `server/discover` that the list can change. A report never waits for a client, and a
change that happens many times before the client hears of it is told once. When the server stops, each client gets
`notifications/cancelled` and then the result of its subscription, so it knows that it hears no more.
