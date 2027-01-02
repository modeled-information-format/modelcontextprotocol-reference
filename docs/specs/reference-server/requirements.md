---
id: 64067961-9c23-408a-aa1b-532cf1e77e2a
type: semantic
created: '2026-12-29T13:22:30Z'
modified: '2027-01-01T00:50:00Z'
namespace: specs/mcp-server
title: "Requirements: MCP reference server template"
description: "What the template must do."
tags:
  - specs
  - mcp
  - requirements
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /specs/reference-server/design.md
  - type: relates-to
    target: /specs/immutable-crates/requirements.md
  - type: relates-to
    target: /specs/published-crates/requirements.md
  - type: relates-to
    target: /specs/content-oci/requirements.md
---

# Requirements: MCP reference server template

A Rust template for Model Context Protocol (MCP) servers. It covers the server role of the
2026-07-28 specification and every official extension at the Stable or Beta stage. Each
feature is a crate that can be left out.

"The specification" below means revision 2026-07-28. The [design](design.md) says how each requirement is met.

[ADR-014](../../adr/ADR-014-template-crates-are-immutable.md) briefly amended requirement 1.2 while the crates were
copied into generated projects ([requirements for immutable crates](../immutable-crates/requirements.md)).
[ADR-018](../../adr/ADR-018-generated-projects-use-published-crates.md) supersedes ADR-014 and restores requirement
1.2: generated projects hold only their own crates and pull the published `mcpref-*` crates from crates.io. The
[requirements for published crates](../published-crates/requirements.md) say what holds now.

## 1. Template

*As a developer, I want to create a new server from the template, so that I start from
working code with only the features I need.*

- 1.1 WHEN a developer runs `cargo generate` on the repository, THE template SHALL ask for the
  project name, the description, a reverse-domain namespace such as `com.example`, and the features
  to include.
- 1.2 WHEN a feature is not chosen, THE generated project SHALL contain neither its crate nor
  any reference to it.
- 1.3 WHEN a project is generated, THE project SHALL pass its own `just check` with no edits.
- 1.4 THE template repository itself SHALL build and pass `just check` without being generated.
- 1.5 THE sample tool, prompt, resource, and skill SHALL sit in places that can be deleted
  without changing any other crate, apart from the lines that name them. A page SHALL list those lines.

## 2. Switching features

*As a developer, I want to turn features on and off, so that my server exposes only what it
uses.*

- 2.1 THE server SHALL have one Cargo feature for each optional crate.
- 2.2 WHEN a feature is off, THE server SHALL NOT advertise its capability, and SHALL answer its
  methods with `-32601`.
- 2.3 WHEN a feature is off, THE program SHALL NOT contain that crate.
- 2.4 IF a feature needs another one, THEN Cargo SHALL turn on both.
- 2.5 THE server SHALL build and pass its tests with no optional feature, with each one and
  the features it needs, and with all of them.

## 3. Core protocol

*As a client, I want the server to follow the specification, so that I can use it without
special cases.*

- 3.1 THE server SHALL answer `server/discover` with its versions, capabilities, and identity.
- 3.2 IF a request names another protocol version, THEN THE server SHALL refuse it with
  `UnsupportedProtocolVersionError` and list the version it supports.
- 3.3 IF a request lacks a required `_meta` field, THEN THE server SHALL refuse it with `-32602`.
- 3.4 THE server SHALL keep no protocol state between requests.
- 3.5 THE server SHALL support tools, resources, resource templates, prompts, completion,
  `subscriptions/listen`, pagination, caching hints, progress, and cancellation.
- 3.6 WHEN the server needs more input, THE server SHALL return an `InputRequiredResult`, and
  only for a kind of input that the client declared. IF it needs another kind, THEN THE server SHALL
  refuse the request with `-32021` and name what is missing.
- 3.7 IF `requestState` was changed, has expired, or belongs to another request, THEN THE server
  SHALL refuse it. WHERE authorization is on, the same applies when it belongs to another caller.
- 3.8 THE server SHALL list items in the same order each time.
- 3.9 IF a tool call has an argument the tool does not define, THEN THE server SHALL refuse the
  call and name the argument, except in the three cases that D23 in `design.md` names.
- 3.10 THE server SHALL limit the size of a read-only tool's result, to 25,000 characters by default.
  IF a result is larger, THEN THE server SHALL answer with an error that says how to ask for less,
  unless the tool asked the user for input during the call, when it SHALL return it whole. It
  SHALL never shorten a result, a resource, a prompt, or a skill file.
- 3.11 WHERE a tool returns its result in pages, all pages joined SHALL equal the whole result. IF the
  result changed between pages, THEN THE server SHALL answer with an error that says so.

## 4. Transports and authorization

*As an operator, I want to run the server locally or on a network, so that one program suits
both.*

- 4.1 THE server SHALL support standard input/output and Streamable HTTP, each as a feature.
- 4.2 WHILE it uses standard input/output, THE server SHALL never write logs to standard output.
- 4.3 THE HTTP transport SHALL listen on `127.0.0.1` unless told otherwise.
- 4.4 IF an HTTP request has an `Origin` or `Host` that is not allowed, THEN THE server SHALL
  refuse it. Health checks (9.5) skip the `Host` check, and the server card and AI Catalog (6.6) skip
  the `Origin` check.
- 4.5 IF the server is told to listen beyond this computer without authorization, THEN THE server
  SHALL refuse to start, unless a separate option accepts that risk by name.
- 4.6 WHERE authorization is on, THE server SHALL publish Protected Resource Metadata, and SHALL
  accept only an unexpired token that a configured issuer made for this server.
- 4.7 IF a token lacks a needed scope, THEN THE server SHALL answer 403 and name the scope.
- 4.8 THE server SHALL accept tokens obtained through the OAuth Client Credentials and
  Enterprise-Managed Authorization extensions, under the same checks as any other token (4.6, 4.7).
- 4.9 The server does not encrypt HTTP itself. IF it is told to listen beyond this computer, THEN THE
  server SHALL refuse to start until a setting states that a proxy in front of it uses HTTPS, or a
  separate option accepts plain HTTP by name. A public address SHALL be `https`, except on this computer.
- 4.10 Each of the two authorization extensions SHALL have a setting, off by default. WHERE it is on, THE
  server SHALL list that extension in `server/discover`.
- 4.11 IF a token names no user, THEN THE server SHALL treat the client that it names as the caller, for
  tasks, events, `requestState`, and the audit log. IF it names neither, THEN THE server SHALL refuse it.

## 5. Content mounted from OCI

*As an operator, I want to ship skills, prompts, and resources separately from the server, so
that I can sign, approve, and roll back each one.*

- 5.1 WHEN the server starts, THE server SHALL load skills, prompts, and resources from the
  folders it was given.
- 5.2 THE server SHALL never write to a content folder, and SHALL work when it is read-only.
- 5.3 IF an entry is a symbolic link, a special file, or outside its folder, THEN THE server SHALL
  NOT serve it.
- 5.4 IF any content cannot be served, THEN THE server SHALL refuse to start and name each file
  and reason. An option SHALL let it start without that content.
- 5.5 THE repository SHALL build the sample content as an OCI image that holds only content.
- 5.6 THE documentation SHALL show the mount for Kubernetes and Docker, pinned by digest.

## 6. Extensions

*As a developer, I want the official extensions, so that I do not have to write them.*

- 6.1 THE template SHALL implement the server side of Tasks, Skills, Apps, Events, and Server
  Cards, each in its own crate. The two authorization extensions (4.8) share `mcpref-auth`, because they
  add almost no server code.
- 6.2 IF a client did not declare the Tasks extension, THEN THE server SHALL NOT return a task to it.
  IF the work can only run as a task, THEN THE server SHALL refuse the call with `-32021`.
- 6.3 WHERE authorization is on, THE server SHALL let only the caller who made a task or a webhook
  subscription use it.
- 6.4 THE Events extension SHALL support poll and push delivery, and webhook delivery as a separate
  feature.
- 6.5 IF a webhook address is not `https`, or leads to a private or local network, THEN THE server
  SHALL refuse it, both when subscribing and on each delivery.
- 6.6 WHERE HTTP is in use, THE server card SHALL be built from the same values as `server/discover`,
  and SHALL be valid against the published schema. IF it would not be, THEN THE server SHALL refuse to start.
  Any web page SHALL be able to read the card without a token.
- 6.7 THE server SHALL NOT deliver events to a webhook address until that address has confirmed that
  it wants them, or an operator has listed it as trusted.
- 6.8 THE server SHALL sign each webhook delivery, and SHALL refuse a signing secret that does not
  meet the Events specification.
- 6.9 WHERE authorization is on, THE server SHALL let a caller poll or subscribe only to an event
  type and arguments that the caller may see, and SHALL check this again while it delivers.
- 6.10 WHERE webhook delivery is built in, WHILE authorization is off, or over standard input/output, THE
  server SHALL NOT offer it, and SHALL answer `events/subscribe` and `events/unsubscribe` with `Forbidden`.
- 6.11 WHEN a tool returns a task, THE call's time limit SHALL end, and the task SHALL have a lifetime
  of its own, set by the tool's author and capped by the operator. A tool that can return a task SHALL
  NOT compile without one. The task SHALL end on time even if no further request arrives.

## 7. Container

*As an operator, I want a minimal container, so that there is little to attack or patch.*

- 7.1 THE server SHALL run from a `scratch` image as a numeric non-root user, with a read-only
  file system and no Linux capabilities.
- 7.2 THE program SHALL be static, for x86-64 and ARM64 Linux.
- 7.3 THE program SHALL hold the root certificates that it needs for outgoing HTTPS. A setting SHALL
  add more from a mounted file, for an issuer with a private certificate authority.

## 8. Quality

- 8.1 THE checks SHALL have three levels, and each level SHALL hold the one before it. `just check` SHALL run the
  format check, the lints, the tests without the examples in the documentation, and the checks of the pages and the scripts. `just gate` SHALL add coverage,
  and SHALL fail below 90% line coverage. It SHALL also add the minimum Rust version, the licences, the
  examples in the documentation, the documentation build, the conformance suite, and two feature sets: no feature,
  and all of them. `just release` SHALL add every feature alone, the container, the
  copy that `just check-new` makes, the generated projects, and the list of evidence. Together they SHALL cover
  every check that needs no GitHub service.
- 8.2 THE server SHALL pass every server scenario that the official conformance suite requires for
  2026-07-28, except the four in the list of known gaps in `design.md`.
- 8.3 THE conformance check SHALL fail when a scenario outside the lists in `design.md` fails, and when
  one on them passes. It SHALL also fail when a scenario is skipped, unless the skip is listed.
- 8.4 THE server SHALL pass the suite's Tasks and Skills server scenarios. The suite always skips
  `tasks-status-notifications`, which is a known gap in `design.md`.
- 8.5 THE repository SHALL contain CI and release workflows. They SHALL NOT run while the
  repository is private.
- 8.6 A traceability page SHALL map each server "MUST" in the specification and the included
  extensions to a test, say why it does not apply, or name it as a known gap that
  the owner accepted.

## 9. Logs and telemetry

*As an operator, I want to see what the server is doing, so that I can run it safely without
exposing private data.*

- 9.1 THE server SHALL write logs as one JSON event per line, to standard error or to the file
  named by `--log-file`, at the level set by `--log-level`, which is `info` by default.
- 9.2 THE server SHALL NOT put arguments, content, credentials, or personal data in a log, trace,
  or metric at any level. The audit log is separate, and 9.3 says what it holds.
- 9.3 WHERE tools that write are on, THE server SHALL write an audit record before each call to one,
  with the time, client, action, and target, and another with the outcome when the work ends, also when
  it fails, is stopped, or expires. It SHALL hold no other argument, content, or credential. IF the
  first record cannot be written, THEN THE server SHALL refuse the call. IF a second record
  cannot be written, THEN THE server SHALL refuse further writes until the audit log works again.
- 9.4 IF the log or audit file cannot be opened, or tools that write are on and no place for the audit
  log is set, THEN THE server SHALL refuse to start.
- 9.5 THE HTTP transport SHALL answer `/livez` and `/readyz` without a token, whatever the `Host`,
  and without giving reasons.
- 9.6 WHERE the `telemetry` feature is built in, THE server SHALL export nothing and open no
  metrics endpoint until the settings turn each one on.
- 9.7 WHERE trace export is on, WHEN a request carries valid trace context, THE server SHALL link its
  trace to it. THE server SHALL never use those values for anything else, whether export is on or off.
- 9.8 THE metrics endpoint SHALL listen on `127.0.0.1`, unless a separate option accepts by name the
  risk of opening it further.

## 10. Extending the server

*As a developer, I want to add my own features quickly and without weakening the server, so that
the safe way is also the easy way.*

- 10.1 WHEN a developer adds a tool, THE change SHALL need one new file and one line in one existing
  file. A prompt, resource, or skill SHALL need only its own files.
- 10.2 WHEN a developer runs `just new tool <name>`, `just new event <name>`, or `just new feature <name>`, THE project SHALL
  gain a working sample with a test, and SHALL still pass `just check`.
- 10.3 THE server SHALL derive a tool's input schema and argument checks from one Rust type.
- 10.4 A tool SHALL NOT compile without a description and a statement of whether it writes. A tool
  that writes SHALL NOT compile without naming its audit target.
- 10.5 A tool that writes SHALL be off until the settings turn it on.
- 10.6 IF a tool fails, panics, or passes its time limit, THEN THE server SHALL answer that call with
  an error and keep serving the others.
- 10.7 THE project SHALL run one set of safety tests against every registered tool, with no list to
  keep up to date. They SHALL NOT make a real change.
- 10.8 WHEN a developer adds a feature crate, THE change SHALL NOT edit `mcpref-core` or another
  feature crate.
- 10.9 THE server SHALL limit how many tool calls run at once. IF the limit is reached, THEN THE server
  SHALL refuse the next call with an error that says to try again. Event streams and subscriptions
  SHALL NOT count. Running tasks SHALL have a limit of their own, with the same kind of error.

## Out of scope

- Roots, Sampling, Logging, and protocol versions before 2026-07-28 (owner's decision).
- Experimental extensions, including DPoP and Workload Identity Federation.
- Sending alerts, or choosing who receives them. The server only emits signals.
- An MCP client, and an OAuth authorization server.
- Downloading content from a registry inside the server. The container platform mounts it. The one exception is the
  optional feature `content-oci-fetch`, which is off by default and has
  [requirements of its own](../content-oci/requirements.md).
