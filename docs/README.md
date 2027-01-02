---
id: 9505dbe0-8fd3-4729-82fe-ad5112b62519
type: semantic
created: '2026-12-29T13:22:30Z'
modified: '2027-01-01T06:30:00Z'
namespace: index/mcp-server
diataxis_type: reference
title: "Documentation"
description: "Where to find each page about the MCP server template."
tags:
  - index
  - mcp
  - readme
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
---

# Documentation

## Plan

| Page | Holds |
|---|---|
| [Requirements](specs/reference-server/requirements.md) | What the template must do |
| [Design](specs/reference-server/design.md) | How it is built, and every decision with its source |
| [Rules of the extensions](specs/reference-server/extension-rules.md) | Each rule for Events and Server Cards, and its test |
| [Rules of the specification](specs/reference-server/specification-rules.md) | Each rule for a server in the specification and the other extensions, and its test |
| [Evidence](specs/reference-server/evidence.md) | What shows that each requirement is met |
| [Tasks](specs/reference-server/tasks.md) | Six phases, each with a gate |
| [OCI artifacts: spike report](specs/content-oci/spike.md) | What a test of `composefs-oci` showed, and which way to load an artifact it recommends |
| [OCI artifacts: requirements](specs/content-oci/requirements.md) | What the optional feature `content-oci` must do |
| [OCI artifacts: design](specs/content-oci/design.md) | How it is built, what was checked in the source, and what is open |
| [OCI artifacts: tasks](specs/content-oci/tasks.md) | Five phases, each with a gate |
| [Spike report: immutable crates](specs/immutable-crates/spike.md) | What generation changes in each crate today, and which form of immutable crates to choose |
| [Requirements: immutable crates](specs/immutable-crates/requirements.md) | What generation, the check, and the update must do so that a project takes fixes without a merge |
| [Design: immutable crates](specs/immutable-crates/design.md) | How the program's crate, the record, the check, and the update are built |
| [Tasks: immutable crates](specs/immutable-crates/tasks.md) | Six phases, from the decision record to the pages |
| [Requirements: published crates](specs/published-crates/requirements.md) | What generation, scripts, manifests, and docs must do so projects pull `mcpref-*` from crates.io |
| [Design: published crates](specs/published-crates/design.md) | How the template, scripts, and update flow work with crates.io dependencies |
| [Tasks: published crates](specs/published-crates/tasks.md) | Five phases, from ADR-018 to verification |

## Tutorial

| Page | Teaches you to |
|---|---|
| [Build your first server](tutorials/first-server.md) | Make a server with a tool of your own, and use it |
| [Ship skills and resources in an image](tutorials/first-content-image.md) | Build content into an OCI image, publish it, mount it, and go back to an older version |

## How to

| Page | Helps you to |
|---|---|
| [Create a project](how-to/create-a-project.md) | Make your own server from this template |
| [Add a tool](how-to/add-a-tool.md) | Give the server something new to do |
| [Run the server in a container](how-to/run-in-a-container.md) | Build a minimal image, and connect a client to it |
| [Serve clients over HTTP](how-to/serve-over-http.md) | Let many clients use one server, safely |
| [Check who calls](how-to/check-callers.md) | Accept only callers with a token for this server |
| [Let a program in](how-to/let-programs-in.md) | Accept a job that runs with no user |
| [Let a company decide](how-to/let-a-company-decide.md) | Accept the people that a company's identity provider allows |
| [Watch the server](how-to/watch-the-server.md) | Send traces, and serve metrics |
| [Mount content](how-to/mount-content.md) | Serve files from an image of their own |
| [Serve a local layout](how-to/serve-a-local-layout.md) | Serve an OCI artifact from a folder, pinned by its digest |
| [Serve an artifact from a registry](how-to/serve-from-a-registry.md) | Let the server fetch an OCI artifact from a registry that you allow |
| [Ask the user](how-to/ask-the-user.md) | Let a tool ask a question before it goes on |
| [Run long work as a task](how-to/run-long-work.md) | Answer at once, and let the client fetch the result later |
| [Show a result as a page](how-to/show-a-page.md) | Link a tool to a page, such as a chart |
| [Tell clients about the server](how-to/publish-a-card.md) | Let clients find the server before they connect |
| [Tell clients what changed](how-to/report-changes.md) | Let clients subscribe to changes |
| [Tell clients about events](how-to/publish-events.md) | Let clients hear what happens in another system |
| [Send events to webhooks](how-to/send-events-to-webhooks.md) | Let the server call an address that the client names |
| [Add a feature](how-to/add-a-feature.md) | Add a crate that can be turned on and off, such as an extension |
| [Take an update from the template](how-to/update-from-the-template.md) | Update a project's `mcpref-*` crate dependencies to a newer version |
| [Release a version](how-to/release.md) | Run the release level with the pull request of the release, then tag |

## Explanation

| Page | Helps you to understand |
|---|---|
| [Why the server is built from small crates](explanation/how-the-server-is-built.md) | Why there are many crates, and what happens to a request |
| [Understanding what keeps the server safe](explanation/what-keeps-the-server-safe.md) | Why the server refuses what it refuses, and what is left to you |
| [Why content travels in an image of its own](explanation/content-in-an-image.md) | What an OCI image is, and why content has one of its own |

## Reference

| Page | Holds |
|---|---|
| [Features](reference/features.md) | What each feature adds, and what it needs |
| [Command line](reference/command-line.md) | Options, defaults, and exit codes |
| [HTTP](reference/http.md) | Every path, header, status, check, and limit of the transport `http` |
| [Authorization](reference/authorization.md) | The rules for a token, the scopes, the metadata, and each refusal |
| [Traces and metrics](reference/telemetry.md) | Every option, metric, span, and attribute of the feature `telemetry` |
| [Tools](reference/tools.md) | What a tool declares, its arguments, limits, results, and errors |
| [Tasks](reference/tasks.md) | The states and fields of a task, its limits, its store, and its errors |
| [Events](reference/events.md) | The types of events, the methods of a client, their limits, and their errors |
| [Webhooks](reference/webhooks.md) | The subscription, the request and its signature, the retries, the limits, and the errors |
| [Mounts](reference/mounts.md) | Every key of a mount, its forms, and its limits |
| [Errors](reference/errors.md) | Each problem that stops the program, and what to do |
| [Logs](reference/logs.md) | The fields of the log and the audit log |
| [Server card](reference/server-card.md) | What a client can read before it connects, with the card of this server |
| [Names of the template](reference/template-names.md) | Where a project keeps the name `mcpref`, and what takes the project's name |

## Decisions

| Record | Decision | Status |
|---|---|---|
| [ADR-001](adr/ADR-001-rust-on-rmcp.md) | Rust, built on `rmcp` | Accepted |
| [ADR-002](adr/ADR-002-core-and-official-extensions.md) | The core and every Stable or Beta official extension | Accepted |
| [ADR-003](adr/ADR-003-no-deprecated-features.md) | No deprecated features or older protocol versions | Accepted |
| [ADR-004](adr/ADR-004-cargo-generate.md) | Projects are created with `cargo-generate` | Accepted |
| [ADR-005](adr/ADR-005-private-with-local-checks.md) | Private, with local checks, until it is ready to be public | Accepted |
| [ADR-006](adr/ADR-006-no-change-without-audit-record.md) | No change is made without an audit record | Accepted |
| [ADR-007](adr/ADR-007-unwind-on-panic.md) | The release build unwinds on a panic | Accepted |
| [ADR-008](adr/ADR-008-script-sets-up-a-project.md) | A script sets up a generated project | Accepted |
| [ADR-009](adr/ADR-009-platform-mounts-content.md) | The platform mounts the content, and the server never downloads it | Accepted |
| [ADR-010](adr/ADR-010-stop-on-bad-content.md) | The server stops when content is bad | Accepted |
| [ADR-011](adr/ADR-011-feature-loads-artifacts-named-by-argument.md) | An optional feature loads OCI artifacts named by argument | Accepted |
| [ADR-012](adr/ADR-012-operator-maps-artifact-content.md) | The operator maps the content of an artifact | Accepted |
| [ADR-013](adr/ADR-013-clients-mount-artifacts-at-run-time.md) | A client may mount an artifact at run time, within the operator's limits | Accepted |
| [ADR-014](adr/ADR-014-template-crates-are-immutable.md) | A project never edits the template's crates. It amends ADR-004 | Superseded by ADR-018 |
| [ADR-015](adr/ADR-015-three-levels-of-checks.md) | Three levels of checks, with the longest before a release only | Superseded by ADR-017 |
| [ADR-016](adr/ADR-016-run-time-mounting-over-http-for-a-server-with-one-copy.md) | Run-time mounting over HTTP for a server with one copy. It amends ADR-013 | Accepted |
| [ADR-017](adr/ADR-017-checks-are-tools-and-one-run-precedes-a-merge.md) | The checks are tools, and one run of `just gate` precedes a merge. It supersedes ADR-015 | Accepted |
| [ADR-018](adr/ADR-018-generated-projects-use-published-crates.md) | Generated projects depend on published crates from crates.io. It supersedes ADR-014 | Accepted |
