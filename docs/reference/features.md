---
diataxis_type: reference
title: Features
description: What each feature adds to a project, and what it needs.
---

# Features

These are the answers to the question "Which features?" when you
[create a project](../how-to/create-a-project.md). A project holds only the code of what you choose. A feature that
needs another one brings it along. Choose at least `stdio` or `http`. The choice
starts with `stdio`, `tools`, `resources`, `prompts`, and `example`.

A feature that you leave out cannot be added to the project by a command later.

In a project, each one is also a Cargo feature. To build without it, use `--no-default-features` and
`--features`.

| Feature | Adds | Needs | How to use it |
|---|---|---|---|
| `stdio` | A client starts the server on the same computer | | [Tutorial](../tutorials/first-server.md) |
| `http` | Many clients use one server | | [Serve clients over HTTP](../how-to/serve-over-http.md) |
| `auth` | Only callers with a token get in | `http` | [Check who calls](../how-to/check-callers.md) |
| `tools` | Tools that a model calls | | [Add a tool](../how-to/add-a-tool.md) |
| `resources` | Files that an application reads | | [Mount content](../how-to/mount-content.md) |
| `prompts` | Prompts that a person chooses | | [Mount content](../how-to/mount-content.md) |
| `skills` | Steps that a model follows, with their files | `resources` | [Mount content](../how-to/mount-content.md) |
| `completion` | Suggested values while a person fills in a prompt or the address of a resource | `prompts` | [Mount content](../how-to/mount-content.md) |
| `input` | A tool asks the user before it goes on | `tools` | [Ask the user](../how-to/ask-the-user.md) |
| `tasks` | A tool goes on working after its answer | `tools` | [Run long work as a task](../how-to/run-long-work.md) |
| `apps` | A tool shows its result as a page | `tools`, `resources` | [Show a result as a page](../how-to/show-a-page.md) |
| `subscriptions` | Clients hear that a list or a resource changed | `resources` | [Tell clients what changed](../how-to/report-changes.md) |
| `events` | Clients hear what happens in another system | | [Tell clients about events](../how-to/publish-events.md) |
| `events-webhook` | The server sends events to an address | `events`, `auth` | [Send events to webhooks](../how-to/send-events-to-webhooks.md) |
| `server-card` | Clients learn about the server before they connect | `http` | [Tell clients about the server](../how-to/publish-a-card.md) |
| `telemetry` | Traces and metrics, each off until you turn it on | | [Watch the server](../how-to/watch-the-server.md) |
| `example` | Two sample tools | `tools` | [Delete the samples](../how-to/add-a-tool.md#delete-the-samples) |
