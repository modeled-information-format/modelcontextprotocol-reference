---
id: b3654e9c-4d15-4155-be04-48ae93cb9649
type: semantic
created: '2026-12-29T13:22:30Z'
modified: '2027-01-01T06:30:00Z'
namespace: specs/mcp-server
title: "Design: MCP reference server template"
description: "How it is built, and every decision with its source."
tags:
  - specs
  - mcp
  - design
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /specs/reference-server/requirements.md
  - type: relates-to
    target: /specs/immutable-crates/design.md
  - type: relates-to
    target: /specs/published-crates/design.md
---

# Design: MCP reference server template

The requirements are in [`requirements.md`](requirements.md). Numbers in parentheses refer to them.

## Approach

The template builds on `rmcp`, the official Rust SDK, and repeats what it does only where a rule here
needs more, as for the folders of skills (D33) and the check of `Origin`. `rmcp`
supplies the protocol types, both transports, and server support for Tasks and Skills. This
project adds the structure around it, mounted content, authorization, and the extensions for
which we found no server support in `rmcp`: Events and Server Cards. Apps needs only a small
crate, because it uses ordinary tools and resources.

## Crates

`mcpref` is a placeholder prefix. Generation replaces it with the project's name.

| Crate | Cargo feature | Needs | Holds | Phase |
|---|---|---|---|---|
| `mcpref-core` | always on | | Provider traits, server builder, request dispatch, errors, pagination of lists, caching hints, progress, cancellation, log events, audit log | 1 |
| `mcpref-server` | the program | | Command line, settings, start-up | 1 |
| `mcpref-tools` | `tools` | | Tool registry, argument checks, structured output, limits on time, size, and calls at once, pages of a result | 1 |
| `mcpref-stdio` | `stdio` | | Standard input/output | 1 |
| `mcpref-custom` | `tools` | | The project's own tools, built on `mcpref-tools`. Kept whenever `tools` is chosen, even without the samples, and empty in the template | 1 |
| `mcpref-testkit` | tests only | | The safety tests that every tool goes through | 1 |
| `mcpref-example` | `example` | `tools` | The samples | 1 |
| `mcpref-content` | through others | | Safe reading of a mounted folder | 2 |
| `mcpref-resources` | `resources` | | Resources and templates | 2 |
| `mcpref-prompts` | `prompts` | | Prompts from files or code | 2 |
| `mcpref-completion` | `completion` | `prompts` | Completion for prompt arguments and templates | 2 |
| `mcpref-input` | `input` | `tools` | Multi round-trip requests, elicitation, signed `requestState` | 2 |
| `mcpref-subscriptions` | `subscriptions` | `resources` | `subscriptions/listen` | 2 |
| `mcpref-https` | through others | | Requests to other systems, with the root certificates | 3 |
| `mcpref-http` | `http` | | Streamable HTTP, `Origin` and `Host` checks, health checks | 3 |
| `mcpref-telemetry` | `telemetry` | | OpenTelemetry export and the metrics endpoint | 3 |
| `mcpref-auth` | `auth` | `http` | Protected Resource Metadata, token and scope checks, and the two authorization extensions | 3 |
| `mcpref-skills` | `skills` | `resources` | The Skills extension | 4 |
| `mcpref-tasks` | `tasks` | `tools` | The Tasks extension | 4 |
| `mcpref-apps` | `apps` | `tools`, `resources` | The Apps extension: `ui://` resources and tool links | 4 |
| `mcpref-server-card` | `server-card` | `http` | The card and the AI Catalog | 5 |
| `mcpref-events` | `events` | | Poll and push delivery | 5 |
| `mcpref-custom-events` | `events` | | The project's own events, built on `mcpref-events`. Empty in the template | 5 |
| `mcpref-events-webhook` | `events-webhook` | `events`, `http`, `auth` | Webhook delivery | 5 |
| `mcpref-conformance` | not shipped | | The server that the conformance suite tests | 3 |

Default features: `stdio`, `tools`, `resources`, `prompts`, and `example`. No extension is on by default,
because the specification asks developers to choose each one.

## How crates join

The "Needs" column lists the features that a feature turns on. Apart from those, a feature crate
depends only on `mcpref-core` and, where it reads files, on `mcpref-content`, or, where it calls other
systems, on `mcpref-https`. (2.3, 2.4)

Skills and Apps serve their files as resources, so the `resources` capability is advertised whenever
one of them is on. A program built with no transport stops at start-up and says so.

`mcpref-core` defines one small trait for each group of methods, such as `ToolProvider`,
`PromptProvider`, and `ResourceProvider`. The server builder has a slot for each. Several
resource providers can be added, because Skills and Apps also serve resources; each states the
URIs it owns, and two that claim the same URI stop the server at start-up.

One type implements `rmcp`'s `ServerHandler` and passes each request to its slot. An empty slot
means no capability and a `-32601` answer. (2.2)

Extensions that `rmcp` does not know use an `ExtensionProvider` trait: an identifier, its
settings, and a handler for its methods. `rmcp` passes unknown methods through
`on_custom_request`, which is where they arrive.

Only `mcpref-server` uses `#[cfg(feature)]`. The file `features.rs` is the list of what is on. Each
feature also has a small file of its own in `features/`, which adds its options to the command line, and which asks for
another feature where the two work together, such as HTTP and authorization.

## Adding your own features

The core does the safety work, so that the author of a tool writes only what the tool does.

| The author writes | The server supplies |
|---|---|
| One Rust type for the input | The JSON Schema, and refusal of unknown or invalid arguments (3.9, 10.3). A type inside the input has to refuse unknown names itself, or keep them all in a map. Otherwise the server does not start (D23) |
| A description, and one of two traits: `ReadTool` or `WriteTool` | The four annotations, and a build error if either is missing. A tool that writes is marked destructive, and not repeatable, and every tool is marked open to the outside, unless its author says otherwise (10.4) |
| A lifetime, for a tool that can return a task | A build error if it is missing, and the end of the task on time (6.11) |
| The audit target, for a tool that writes | The audit records, and a switch that starts off (9.3, 10.5) |
| A sample input for a read-only tool, or a stand-in for what a writing tool changes | The safety tests (10.7) |
| The work itself, returning a result or an error | The time limit, size limit, logs, traces, and error format (3.10, 10.6) |

- A project's own tools live in `mcpref-custom`, one file each, with one line each in its list. (10.1)
- A tool gets its input and a `CallContext`: the caller, the number of the request, a cancellation signal, progress,
  and ways to ask the user and to go on in the background. It never gets the caller's token.
- A tool that can return a lot has a `cursor` in its own input type, because MCP has none for tool
  results. `mcpref-tools` supplies helpers for it. (3.11)
- The release build uses `panic = "unwind"`, because with `abort` one faulty tool would stop the server
  for everyone. (10.6)
- `mcpref-testkit` reads the registry itself, so that it also tests tools that are switched off. (10.7)
- A new feature crate implements a provider trait. It is added to the main `Cargo.toml`, and in
  `mcpref-server` to `Cargo.toml`, to `features.rs`, and as a new file in `features/`. (10.8)

## Older clients

`rmcp` accepts older versions by default, so the server lists only 2026-07-28 as supported. Over
HTTP it also turns off the older session mode, and turns on `stateless_protocol_metadata_required`.
Without that option, `rmcp` treats a request with no version as an older one instead of refusing it. (3.2, 3.3)

## Mounted content

The platform mounts an OCI image as a read-only folder. The server reads a folder and does not
need to know where it came from, so local development uses plain folders. (5.1, 5.2)

```text
/content
├── skills/<name>/SKILL.md      and its supporting files
├── prompts/<name>.md           front matter: name, title, description, arguments
└── resources/...               any files, with an optional resources.toml for titles and types
```

- A symbolic link, a special file, and a hidden file are refused, and so is anything at the top that is
  not one of the folders the server can serve. That finds a misspelled folder. (5.3, 5.4)
- Use an OCI **image** built `FROM scratch`, not a generic artifact, because an image keeps its
  folder structure on the platforms we checked.
- `mcpref-skills` makes each skill from the files that `mcpref-content` read, with the types, digests, and
  checks of `rmcp`. It does not use `rmcp`'s `SkillCatalog`, which reads the folder again by rules of its own
  (D33). A skill is served whole or not at all. (5.3, 5.4)
- A prompt is Markdown with `{{argument}}` placeholders. Values are inserted once and never read
  again as a template, so a value cannot add a placeholder.
- Content is read once, at start-up. To change it, replace the container.
- A provider written in code can report that its list or a resource changed, and
  `subscriptions/listen` passes that on. `mcpref-conformance` uses this for the suite's two tests of
  list changes. (3.5)

**Tasks are not mounted.** A task is the state of running work, not content: it is created by a
request, changes, and expires. A mounted, read-only file cannot be one. Long instructions for a
workflow belong in a skill, and the tool that does the work can return a task.

## State

| State | Where |
|---|---|
| `requestState` | With the client, signed with a key but not encrypted, so it holds no secrets. When `input` is on, an HTTP server refuses to start without a long enough key in its settings, so that several copies can share it. Over standard input/output it makes one for each run |
| Tasks | In memory, with one of `rmcp`'s `TaskManager` for each task, so that each can be ended and dropped on time (D34). A restart loses them |
| Events | In memory, the latest ones of each type. A restart loses them, and a client that comes back is told that it missed something (D37) |
| Webhook subscriptions | In memory, for an hour at most. A restart loses them, and the client sees that when it renews (D39) |

In-memory state suits one copy of the server. The stores of tasks and of webhook subscriptions sit behind a trait, so that a project
can supply a durable one. Until it does, the documentation says to run one copy when Tasks or
webhooks are on. (3.4, 6.3)

## Security

- The program refuses to be open to other computers without authorization. That is so when it listens beyond
  this computer, and also when it accepts a public address or another host, because a proxy on the same
  computer can open a local address. (4.5, D24)
- A proxy in front of the server supplies HTTPS. The operator has to say so in the settings, so that
  tokens do not cross a network in clear text by accident. The public address says it: it has to be `https`,
  and the server has no HTTPS of its own. A separate option accepts plain HTTP, for
  example in a local container with no proxy. (4.9)
- A page that comes from the local address of the server itself is allowed, because no other program can listen
  there. The conformance suite asks for that. (4.4, D25)
- `rmcp` checks `Origin` only at the path of the protocol, and not at all when no origins are set. So `mcpref-http`
  checks it itself, at every path. (4.4)
- Tokens are checked for signature, issuer, audience, expiry, and scope. They are never passed on: what a
  tool gets holds no headers. (4.6)
- `mcpref-auth` decides, and `mcpref-http` asks it through the trait `Guard`, before anything reads the
  request's body. (4.6, 4.7)
- The HTTP headers say which tool is called, and so which scope the request needs. `rmcp` refuses a request whose
  body says something else. A tool that is not marked as only reading counts as one that writes. So does a reply to a
  question of such a tool's task, because the answer can let a change happen. (4.7, D26)
- Nobody can make the server flood an issuer: it asks for keys at most once in 10 seconds. (D28)
- A subscription of a caller with a token ends after an hour, as a stream of events does, because a token is checked only
  when a request arrives. (4.6, D42)
- `rmcp`'s `TaskManager` finds a task by its ID alone, so `mcpref-tasks` keeps the caller with each task
  and checks it on every task method. Another caller gets the same answer as for an unknown ID. A name that no
  token proves is not checked, because anyone can claim it: there, only the ID protects the task. (6.3)
- A webhook address is checked again at each delivery, and the server connects to the address that it
  checked. Redirects are not followed. (6.5)
- The server sends a new webhook address a signed, single-use challenge. The address confirms by
  sending the plain value back, unless an operator has listed it as trusted. (6.7)
- An event provider has to say who may see an event. There is no default. (6.9)

## Authorization extensions

Both are in `mcpref-auth`. They change how a client gets a token, not how this server checks it. (4.8)

| Extension | Who does the work | What this server does |
|---|---|---|
| [OAuth Client Credentials](https://modelcontextprotocol.io/extensions/auth/oauth-client-credentials) | A program with no user present gets its token from the authorization server | Checks the token as usual, and treats the program as the caller (4.11) |
| [Enterprise-Managed Authorization](https://modelcontextprotocol.io/extensions/auth/enterprise-managed-authorization) | The company's identity provider gives the client a grant, called an ID-JAG. The authorization server accepts it and issues the token | Checks the token as usual. The operator chooses an authorization server that accepts ID-JAGs |

Each has a setting that lists it in `server/discover`. It is a setting and not a Cargo feature, because
only the operator knows what the authorization server supports. (4.10) Turning it off hides the extension
but does not block its tokens: the authorization server decides which tokens to issue.

## Logs and telemetry

The server emits signals. Whoever runs the platform decides who hears about them.

- **Logs** use `tracing`. Each event has a name and typed fields from a fixed list. There is no
  free-text field, because that is where private text leaks. Events from libraries, and Rust's own
  panic message, are kept out. (9.1, 9.2)
- **The audit log** is separate from the ordinary log and does not depend on its level. The operator
  has to choose where it goes, because a client or target can identify a person. (9.3, 9.4)
- **Health checks** skip the `Host` check, because Kubernetes calls them by the pod's IP address. (9.5)
- **Telemetry** is not in the default build, because OpenTelemetry brings many dependencies. Export and
  the metrics endpoint have separate switches, both off. No label holds a user, tenant, or document.
  (9.6, 9.8)
- Traces and metrics are made from the events of the log, so they can hold nothing that it does not. (9.2)
- `traceparent` comes from the client, in a request's `_meta`. The core reads only its two numbers, and only
  the trace uses them. `tracestate`, `baggage`, and the client's choice to record nothing are ignored. (9.7)
- If a log or telemetry signal fails while the server runs, the server drops it and keeps serving. The
  audit log is the exception. (9.3)

## Server card

The card's schema is stricter than `server/discover`. Its `name` is `<namespace>/<project name>`, such
as `com.example/weather`, and its description is required and has at most 100 characters. Both use the
same name and description, so that they always agree. The server cannot know its public address, so
that is a setting. The card and the AI Catalog are public: they need no token and skip the `Origin`
check. (4.4, 6.6)

| The specifications say | Here |
|---|---|
| Hosts should limit how often a card is read | Not done. The answer is a short text from memory, so a refusal would cost as much |
| A card must be served over HTTPS, except for local development | `--public-url` accepts plain HTTP only on this computer |
| A catalog states the version that it follows. The Server Cards page shows `1.0`, and the AI Catalog specification `0.9` | `0.9`, because the catalog's own specification says that its producers must use it |
| The Server Cards page puts `mcp` before the name in an identifier, and the AI Catalog specification after it | After it |

## Events

An author describes a type of event with the trait `Event`, and publishes what happens to its `Feed`. Polls and
streams read the same feed, so a client can change from one to the other with its cursor. (6.4)

- `Event` has no default for who may hear of it. A build error says so. The server asks at each poll. For a stream
  it asks at the start, before each batch of events, and at least once for each heartbeat. (6.9)
- Every struct in the arguments has to refuse names that it does not know, or the server does not start. A
  misspelled filter would otherwise give a client more than it asked for.
- Streams have a limit of their own, and do not count as tool calls. A caller with a token may have a quarter of
  them, so that it does not keep the others out. (10.9)
- If the code of an event panics, or takes more than 5 seconds to say who may hear of it, the client gets an error and
  nothing else. A stream ends with that error. (6.9)
- A stream of a caller with a token ends after an hour. `mcpref-http` checks a token only when a request arrives, so the
  client has to come back with a valid one.
- The core gives an extension a way to send notifications for the request that it answers. It also compares the
  header `Mcp-Name` with the request, which `rmcp` does only for its own methods.

| The specification says | Here |
|---|---|
| The header `Mcp-Param-*` repeats an argument that has `x-mcp-header` in its schema | An event with that mark stops the server at the start, so there is no such header to compare |
| `notifications/events/list_changed` tells that the list of types changed | Not sent, and not declared. The list is part of the program |
| `notifications/events/error` tells of a failure that will pass | Not sent. The feed is in memory, so reading it does not fail |
| A server may give `null` as the cursor | Every cursor can be used again |

**Webhooks** are a crate of their own, `mcpref-events-webhook`. `mcpref-events` checks the caller, the event, and the
access, and gives the rest to the trait `Delivery`. (6.4, 6.9, D39)

- The server connects only to addresses of the public internet, by IANA's registries. The resolver of the HTTP client
  makes the check, so the client can connect only to a place that passed it. It uses no proxy, follows no redirect, and
  keeps no connection. (6.5)
- An address that leads inside gives the same error as one where nothing answers. Otherwise a client could find out
  which names exist in the operator's network. (6.5)
- An address that agreed counts for this caller while one of its subscriptions there lasts. How often the server asks
  is limited for each caller and each host. (6.7)
- Each message is signed when it is sent. After a change of the secret, both count for 10 minutes. (6.8)
- The access is asked before each attempt, also when a message is sent again. After a panic
  nothing more is sent, and the subscription ends with an internal error. (6.9)
- A caller has a limit for subscriptions and for requests on their way, so that a slow address holds up only its owner.

| The specification says | Here |
|---|---|
| A server may grant a subscription without an end | Never. An hour is the most, because the caller's token may expire |
| A server may suspend delivery after many failures | Not done. Each event has five attempts, and the subscription ends if it is not renewed |
| A receiver may publish a document that says which addresses accept events | Not read. The question to the address does the same |
| A server may also sign with a key of its own, and publish its IP addresses | Not done. Both need a part of the server card that its specification does not have yet |
| `lastError` has no word for a redirect | `http_4xx` |

## Known gaps in the conformance suite

The check runs 53 server scenarios: the 50 that the suite names for 2026-07-28, of which 37 are required, and three for
Skills. 46 pass. The other seven are four that fail by design, one with a warning, and two that are not required.

The four pass only if the server requests Sampling or Roots. The owner left those features out, so these four fail by design:

| Scenario | Needs |
|---|---|
| `input-required-result-basic-sampling` | Sampling |
| `input-required-result-basic-list-roots` | Roots |
| `input-required-result-multiple-input-requests` | Both |
| `input-required-result-capability-check` | Sampling: the test client declares nothing else |

The last one checks that the server never asks for input the client did not declare. A test of our
own covers that rule with elicitation. (3.6)

`server-stateless` also needs two special tools: one that asks for Sampling and is refused with
`-32021`, and `test_logging_tool`, which has to send no log message. Only `mcpref-conformance` has them.
Neither uses Sampling or Logging, so D3 still holds.

One more required scenario passes with a warning: `input-required-result-ignore-extra-params`. The suite sends
an answer without the signed state that came with the question. This server then asks again, because it cannot
know which question the user saw. (3.6)

Two scenarios that are not required do not pass either:

| Scenario | Result | Why |
|---|---|---|
| `json-schema-2020-12` | Fails | The suite itself says that it cannot be passed yet. A test of our own checks the schemas of the tools |
| `tasks-status-notifications` | Skipped | The suite always skips it |

The project therefore says "2026-07-28, without the deprecated features", never "fully
conformant". The suite has no Events or Server Cards scenarios, so this project tests those itself.

**Task status notifications are a gap too.** `rmcp` drops `taskIds` from a subscription request and
refuses to send `notifications/tasks`, so clients ask for the status with `tasks/get` instead.
For the same reason, the server cannot refuse such a request with `-32021`, as the Tasks specification
requires.
Checked again when Phase 4 started (2026-12-29): `rmcp` 3.17.1, the newest version, still cannot send them, and
neither can its main branch. The owner then chose to leave the gap (2026-12-29). An open pull request of the SDK,
[1702](https://github.com/modelcontextprotocol/rust-sdk/pull/1702), adds both the subscription by task ID and the refusal.
Check it again with each new version of `rmcp`. Once a release has it, this server still has to accept only the caller's own
tasks, and to report each change of their status.

## Template

`cargo-generate` normally fills in `{{ placeholders }}`, but those would stop the template itself from
compiling, and would damage prompts and workflows that use the same marks. So `cargo-generate.toml`
excludes every file from filling in, and a script does the work instead: it checks the answers,
renames the crates, writes the description and namespace, and removes what was not chosen. A hook cannot
read a file, so it only writes the answers to files and runs the script, which the developer has to
allow. No answer is ever part of a command, because `cargo-generate` passes commands to a shell. The template
stays a normal project that `just check` can test. (1.1 to 1.4)

A generated project does not get `mcpref-conformance`. That suite tests the template, and needs features
that a small project does not have.

`cargo-generate` cannot bring later fixes into a project it created. The README says so.

[ADR-014](../../adr/ADR-014-template-crates-are-immutable.md) briefly kept copied template crates in generated projects
([design for immutable crates](../immutable-crates/design.md)).
[ADR-018](../../adr/ADR-018-generated-projects-use-published-crates.md) supersedes ADR-014: generated projects remove
all `crates/mcpref-*` folders and depend on the published crates from crates.io through Cargo. The
[design for published crates](../published-crates/design.md) says how.

## Testing

- Unit tests in each crate; behavior tests against the real program over both transports.
- The official conformance suite, at a pinned version, in the template's own `just gate`. It needs
  Node. `scripts/conformance.mjs` lists each scenario that does not pass, with its result and the reason. It
  fails for any other result, also for one that is better than listed. (8.3)
- `just features` builds and tests no features, each alone, and all.
- `just check-new` adds tools, an event, and features to a copy of the project, checks that nothing else changed, and
  runs the copy's checks.
- `just template` generates five projects (smallest, small, HTTP without standard input and output, authorization with pages, a server card, and events, and
  everything), each
  with a hyphen in its name, and runs each one's own checks.
- `just container` builds the `scratch` image and runs it with content mounted, with a read-only
  file system and a non-root user.

There are three levels, and each holds the one before it. `just check` runs the tests, the lints, and the checks of
form, within 2 minutes. `just gate` adds coverage, the minimum Rust version, the licences, the
documentation build, the conformance suite, and `just features`, within 15 minutes. `just release` adds
`just container`, `just check-new`, `just template`, and the list of evidence, which take longest. The levels are
tools. One rule says when to run one: `just gate` runs once on the finished work, before it merges to `main`
([ADR-017](../../adr/ADR-017-checks-are-tools-and-one-run-precedes-a-merge.md)). `AGENTS.md` says what to run again
after a failure.

`gate` and `release` print how long each step took, because `just` is told to: the `justfile` sets `JUST_TIME`
for the commands that its recipes start.

## Settled when built

This plan states rules, not step-by-step behavior. The pull request that builds each part below decides
how it works, records that in its own documentation, and proves the rule with the tests named here.

| Part | Task | The tests have to show |
|---|---|---|
| Panics, time limits, and cancellation | 1.3 | A call that panics, takes too long, or is cancelled stops, or keeps its place in the limit until it ends. Other calls go on. No private text is logged (9.2, 10.6) |
| Audit records | 1.3, 4.2 | Each first record gets a second one after success, failure, panic, time limit, cancellation, and an expired task. A failed first record refuses the call, and a failed second one refuses further writes until the log works (9.3) |
| Lifetime of a task | 4.2 | A task runs past the call's time limit and past `rmcp`'s default of five minutes, and ends at its own lifetime with no further request, because `rmcp` stops an overdue task only when another task request arrives (6.11). Too many tasks are refused (10.9) |
| Pages of a tool result | 1.3 | The pages join to the whole, and changed data gives an error (3.11) |
| Safety tests | 1.3 | They fail for a bad tool, count every registered tool, and never make a real change (10.7) |
| Template answers | 1.6 | Hyphens, quotes, backslashes, and too long a name or description are handled or refused (1.3) |
| `requestState` key | 2.4, 3.1 | A key that is too short stops the server, and standard input/output needs none. From 3.1, an HTTP server with `input` refuses to start without a key (3.7) |
| Missing version or `_meta` | 1.3, 3.1 | Each transport refuses the request, with the code that the specification gives (3.2, 3.3) |
| Server card start-up | 5.1 | A missing public address stops an HTTP server, and has no effect on standard input/output (6.6) |
| Access to events | 5.2, 5.3 | Every poll, stream, and webhook is checked at the start and again while it lasts (6.9) |

## Work without GitHub Actions

Actions is turned off in the repository's settings. The workflow files are kept correct with
`actionlint` and the pin check. After `just check` passes on a commit, its result is posted to
that commit as the status `local/just-check`, because the merge tool refuses a part with no check
result. The status says that it came from a local run.

## Risks

| Risk | What we do |
|---|---|
| Beta extensions change | One crate each, with the specification's commit recorded beside its tests |
| `rmcp` changes often | Exact version pinned; only `mcpref-core`, the transport crates, and `mcpref-subscriptions` touch its service types |
| Push delivery may not fit `rmcp`'s HTTP stream | It does: the first test of 5.2 passed (2026-12-29) |
| A cryptography library may not build for `scratch` | Phase 1 builds the container; Phase 3 repeats it before other authorization work, with one outgoing HTTPS call to a test server whose root certificate is added through the setting (7.3) |
| Many clients do not support 2026-07-28 yet | Accepted by the owner's choice. The README states it first |

## Decision log

| # | Decision | Basis |
|---|---|---|
| D1 | Rust, built on `rmcp` | Owner, 2026-12-28 |
| D2 | Core specification plus every Stable and Beta official extension | Owner, 2026-12-28 |
| D3 | No Roots, Sampling, Logging, or older protocol versions | Owner, 2026-12-28 |
| D4 | `cargo-generate` | Owner, 2026-12-28 |
| D5 | Private repository. `just check` runs locally; workflows are written but do not run until the project is ready to be public | Owner, 2026-12-28 |
| D6 | Stacked pull requests; `health-review` before each phase release | Owner, 2026-12-28 |
| D7 | Skills and prompts are mounted from OCI | Owner, 2026-12-28 |
| D8 | Resources are mounted too; tasks are not | Derived; the owner left tasks open |
| D9 | Features are chosen when building, not while running | Derived from 2.3 |
| D10 | The platform mounts content; the server never downloads it | Derived from D7: no registry code or credentials in the server |
| D11 | The server stops when content is bad | Derived from 5.4 |
| D12 | The local result is posted as a commit status | Derived from D5 and the merge tool's rule |
| D13 | MIT license | Derived from the owner's standards |
| D14 | JSON logs, an audit log, health checks, and optional telemetry that is off by default | Owner, 2026-12-28 |
| D15 | A call that writes is refused when its first audit record cannot be written | Derived from 9.3 |
| D16 | The result must allow safe, rapid extension and implementation | Owner, 2026-12-28 |
| D17 | The release build unwinds on a panic, unlike the owner's usual `abort` | Derived from 10.6 |
| D18 | A tool's author designs its pages; the server refuses a read-only tool's result that is too long, unless the tool asked for input, and never cuts one | Derived from 3.10 |
| D19 | The plan holds rules; the pull request that builds a part settles its detailed behavior, with tests | Owner, 2026-12-28 |
| D20 | A proxy supplies HTTPS, not the server | Derived: platforms usually do this already, and the server then has no certificate or private key of its own to manage |
| D21 | The two authorization extensions share `mcpref-auth`, each with a setting | Derived from 4.8: the server's token checks are the same, and separate crates would be nearly empty |
| D22 | The `cargo-generate` hook runs one script and passes answers in files (ADR-008) | Derived from 1.2 and 1.4 while building 1.6: a hook cannot read a file. Owner agreed, 2026-12-28 |
| D23 | Every type inside a tool's input carries `deny_unknown_fields`, except a struct that keeps any name in a map. No choice is `untagged`. Both are checked at the start | Derived from 3.9 in the Phase 1 review: three checks from outside the type each refused valid calls or missed wrong names. Three exceptions to 3.9, because the schema looks the same: a variant without fields, written `All` and not `All {}`, ignores other names; an untagged choice between one struct and nothing refuses a wrong name without naming it; and a flattened `Option` takes a wrong name deeper inside as no value |
| D24 | A server at a local address counts as open to others when it accepts a public address or a host that is not this computer | Derived from 4.5 and 4.9 while building 3.1: a proxy on the same computer would otherwise open it with no decision |
| D25 | The origin of the local address that the server listens on is allowed, with exactly that address and port | Derived from 4.4 and 8.2 while building 3.2 |
| D26 | Two scopes: one that every request needs, if the operator names it, and one for tools that write | Derived from 4.7 while building 3.3: it follows the split between tools that read and tools that write (10.4) |
| D27 | Only signed JSON Web Tokens count, with a key that the issuer publishes | Derived from 4.6: asking the issuer about every token would need credentials for it in the server |
| D28 | The issuer's keys are read when the first token comes. They count as new for an hour, and for a day if the issuer is away | Derived from 4.6: the server starts and goes on without the issuer, and a withdrawn key stops counting |
| D29 | A caller's name holds the issuer, whether it is a user or a client, and its name there | Derived from 4.11 and 6.3: two issuers can give the same name to different people. A token names no user when `sub` is missing or repeats the client, as RFC 9068 asks |
| D30 | Traces and metrics are made from the events of the log. The core passes each event on, whatever the level of the log | Derived from 9.2 while building 3.5: a second set of signals would need its own proof that it holds nothing private |
| D31 | One crate, `mcpref-https`, makes every request to another system, and `--ca-file` counts for all of them | Derived from 7.3 while building 3.5: two features now make requests |
| D32 | The headers for a collector come from the variables of OpenTelemetry, and need `https`, except on this computer | Derived from 9.2: they can hold a credential, which has no place in a command line |
| D33 | Skills are built from the files that the server already read, and not by `SkillCatalog` as first planned | Derived from 5.3 and 5.4 while building 4.1: the catalog could serve a file that this server refused, gives its reasons only to a log, and brings a second reader of folders into the program |
| D34 | A tool returns a task as its output, with the longest time as an argument that cannot be left out. Each task has a `TaskManager` of its own | Derived from 6.11 and 10.8 while building 4.2: the two traits for tools stay as they are, and a manager for all tasks would drop old ones only when a request comes |
| D35 | A tool names its page in the type of its result, and the page is part of the program. The settings of a page are checked when it is compiled | Derived from 6.1 and 10.8 while building 4.3: no link can lead nowhere, no page can be forgotten, and nobody can change a page that a client trusts |
| D36 | The HTTP transport serves public documents that a feature gives it, and checks the `Host` for every path except the health checks | Derived from 4.4 and 6.6 while building 5.1: the metadata of 4.6 answered any host, and a second way to serve a public text would need its own checks |
| D37 | Events are published to a feed in memory, and have a crate for the project's own ones, as tools do. There is no trait for a durable source yet | Derived from 6.4 and 10.1 while building 5.2: a feed takes one line to use and never waits for a client. A project that needs a durable source can write an extension of its own |
| D38 | Requests to an address that a stranger names have a client of their own, `Outside` in `mcpref-https`, which checks the address where it is looked up | Derived from 6.5 while building 5.3: a check before the connection could be passed by a name that changes in between |
| D39 | `mcpref-events` gives webhooks to a trait, `Delivery`, and the subscriptions are in memory behind it | Derived from 3.4, 6.3, and 6.4 while building 5.3: the feature can be left out, and a project that needs subscriptions that outlast a restart can write its own |
| D40 | The template itself may add general hooks to `mcpref-core` and `mcpref-http` while it is built. Rule 10.8 holds for a feature that a developer adds | Derived from 10.8 while building phase 5: a stream needs notifications for its request, a sign that the server stops, and the check of `Mcp-Name`, and a card needs a path of its own. None of these hooks names a feature, so the next extension uses them as they are |
| D41 | When the server ends a subscription, it sends `notifications/cancelled` and then the result | Derived from 8.6 while building 6.1: the page on cancellation says that a server must send the first, and the page on subscriptions says that it should send the second. Both together break neither rule. The Rust client then reports the end as cancelled, and not as graceful |
| D42 | A subscription of a caller with a token ends after an hour | Derived from 4.6 on 2026-12-29, when the page about safety was reviewed: a withdrawn token went on hearing of changes for as long as the connection lasted. Streams of events had this limit already |
| D43 | Three levels of checks: `check`, `gate`, and `release`, with the longest checks. They are tools: no rule says when to run them, except one run of `just gate` on the finished work before it merges to `main`. There are no Git hooks (ADR-017, which supersedes ADR-015). The examples in the documentation run from `gate` on, and a feature alone runs in `release` only, as measured times showed | Owner, 2026-12-31. The rule on when to run them was removed on 2027-01-01 |
