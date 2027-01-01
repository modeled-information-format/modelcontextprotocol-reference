---
id: 59b73ab6-6bbf-45fa-942d-5f0e8afadc43
type: semantic
created: '2026-12-30T01:25:03Z'
modified: '2027-01-01T06:10:00Z'
namespace: reference/mcp-server
diataxis_type: reference
title: "Features"
description: "What each feature adds to a project, and what it needs."
tags:
  - reference
  - mcp
  - features
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /tutorials/first-server.md
  - type: relates-to
    target: /how-to/serve-over-http.md
  - type: relates-to
    target: /how-to/check-callers.md
  - type: relates-to
    target: /how-to/add-a-tool.md
  - type: relates-to
    target: /how-to/mount-content.md
  - type: relates-to
    target: /how-to/serve-a-local-layout.md
  - type: relates-to
    target: /how-to/serve-from-a-registry.md
  - type: relates-to
    target: /how-to/ask-the-user.md
  - type: relates-to
    target: /how-to/run-long-work.md
  - type: relates-to
    target: /how-to/show-a-page.md
  - type: relates-to
    target: /how-to/report-changes.md
  - type: relates-to
    target: /how-to/publish-events.md
  - type: relates-to
    target: /how-to/send-events-to-webhooks.md
  - type: relates-to
    target: /how-to/publish-a-card.md
  - type: relates-to
    target: /how-to/watch-the-server.md
  - type: relates-to
    target: /how-to/create-a-project.md
  - type: relates-to
    target: /explanation/how-the-server-is-built.md
  - type: relates-to
    target: /reference/server-card.md
  - type: relates-to
    target: /reference/http.md
  - type: relates-to
    target: /reference/authorization.md
  - type: relates-to
    target: /reference/telemetry.md
  - type: relates-to
    target: /reference/tools.md
  - type: relates-to
    target: /reference/tasks.md
  - type: relates-to
    target: /reference/events.md
  - type: relates-to
    target: /reference/webhooks.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "Features"
  entity_type: reference-document
---

# Features

A feature is a part of the server that a project is generated with or without.

The features are the answers to the question "Which features?" of `cargo generate`. A project has at least one of `stdio`
and `http`. A feature that needs another one brings it along. A project holds only the code of its own features, and no
command adds another one later.

In a project, each one is also a Cargo feature. A build with `--no-default-features` and `--features` has only the
features that it names, and those that they need. Two more Cargo features, `content` and `https`, serve nothing by
themselves, and come with the features that need them.

"Chosen at first" says whether the question starts with the feature selected.

| Feature | Adds | Needs | Chosen at first | Guide |
|---|---|---|---|---|
| `stdio` | A client starts the server on the same computer | None | Yes | [Build your first server](../tutorials/first-server.md) |
| `http` | Many clients use one server | None | No | [Serve clients over HTTP](../how-to/serve-over-http.md) |
| `auth` | Only callers with a token get in | `http` | No | [Check who calls](../how-to/check-callers.md) |
| `tools` | Tools that a model calls | None | Yes | [Add a tool](../how-to/add-a-tool.md) |
| `resources` | Files that an application reads | None | Yes | [Mount content](../how-to/mount-content.md) |
| `prompts` | Prompts that a person chooses | None | Yes | [Mount content](../how-to/mount-content.md) |
| `skills` | Steps that a model follows, with their files | `resources` | No | [Mount content](../how-to/mount-content.md) |
| `content-oci` | OCI artifacts in a folder that the operator names when the server starts, each pinned by its digest. It serves the kinds of content that are also chosen | None | No | [Serve a local layout](../how-to/serve-a-local-layout.md) |
| `content-oci-fetch` | Lets skopeo fetch such an artifact from a registry that the operator allows. The computer needs the program `skopeo` | `content-oci` | No | [Serve an artifact from a registry](../how-to/serve-from-a-registry.md) |
| `completion` | Suggested values while a person fills in a prompt or the address of a resource | `prompts` | No | [Mount content](../how-to/mount-content.md) |
| `input` | A tool asks the user before it goes on | `tools` | No | [Ask the user](../how-to/ask-the-user.md) |
| `tasks` | A tool goes on working after its answer | `tools` | No | [Run long work as a task](../how-to/run-long-work.md) |
| `apps` | A tool shows its result as a page | `tools`, `resources` | No | [Show a result as a page](../how-to/show-a-page.md) |
| `subscriptions` | Clients hear that a list or a resource changed | `resources` | No | [Tell clients what changed](../how-to/report-changes.md) |
| `events` | Clients hear what happens in another system | None | No | [Tell clients about events](../how-to/publish-events.md) |
| `events-webhook` | The server sends events to an address | `events`, `auth` | No | [Send events to webhooks](../how-to/send-events-to-webhooks.md) |
| `server-card` | Clients learn about the server before they connect | `http` | No | [Tell clients about the server](../how-to/publish-a-card.md), [Server card](server-card.md) |
| `telemetry` | Traces and metrics, each off unless an option turns it on | None | No | [Watch the server](../how-to/watch-the-server.md) |
| `example` | Two sample tools | `tools` | Yes | [Delete the samples](../how-to/add-a-tool.md#leave-the-samples-out) |

## Related pages

- [HTTP](http.md), [Authorization](authorization.md), [Traces and metrics](telemetry.md), [Tools](tools.md), [Tasks](tasks.md), [Events](events.md), and [Webhooks](webhooks.md): every fact about each of these features
- [Create a project from the template](../how-to/create-a-project.md): the steps
- [Why the server is built from small crates](../explanation/how-the-server-is-built.md#features-are-chosen-when-you-build):
  why features are chosen at build time
