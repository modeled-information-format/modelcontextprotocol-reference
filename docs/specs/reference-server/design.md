# Design: MCP reference server template

The requirements are in `requirements.md`. Numbers in parentheses refer to them.

## Approach

The template builds on `rmcp`, the official Rust SDK, and never repeats what it does. `rmcp`
supplies the protocol types, both transports, and server support for Tasks and Skills. This
project adds the structure around it, mounted content, authorization, and the extensions for
which we found no server support in `rmcp`: Events and Server Cards. Apps needs only a small
crate, because it uses ordinary tools and resources.

## Crates

`mcpref` is a placeholder prefix. Generation replaces it with the project's name.

| Crate | Cargo feature | Needs | Holds | Phase |
|---|---|---|---|---|
| `mcpref-core` | always on | | Provider traits, server builder, request dispatch, errors, tool result limits, pagination, caching hints, log events, audit log | 1 |
| `mcpref-server` | the program | | Command line, settings, start-up | 1 |
| `mcpref-tools` | `tools` | | Tool registry, argument checks, structured output | 1 |
| `mcpref-stdio` | `stdio` | | Standard input/output | 1 |
| `mcpref-testkit` | tests only | | The safety tests that every tool goes through | 1 |
| `mcpref-example` | `example` | `tools` | The samples | 1 |
| `mcpref-content` | through others | | Safe reading of a mounted folder | 2 |
| `mcpref-resources` | `resources` | | Resources and templates | 2 |
| `mcpref-prompts` | `prompts` | | Prompts from files or code | 2 |
| `mcpref-completion` | `completion` | `prompts` | Completion for prompt arguments and templates | 2 |
| `mcpref-input` | `input` | `tools` | Multi round-trip requests, elicitation, signed `requestState` | 2 |
| `mcpref-subscriptions` | `subscriptions` | `resources` | `subscriptions/listen` | 2 |
| `mcpref-http` | `http` | | Streamable HTTP, `Origin` and `Host` checks, health checks | 3 |
| `mcpref-telemetry` | `telemetry` | | OpenTelemetry export and the metrics endpoint | 3 |
| `mcpref-auth` | `auth` | `http` | Protected Resource Metadata, token and scope checks | 3 |
| `mcpref-skills` | `skills` | `resources` | The Skills extension | 4 |
| `mcpref-tasks` | `tasks` | `tools` | The Tasks extension | 4 |
| `mcpref-apps` | `apps` | `tools`, `resources` | The Apps extension: `ui://` resources and tool links | 4 |
| `mcpref-server-card` | `server-card` | `http` | The card and the AI Catalog | 5 |
| `mcpref-events` | `events` | | Poll and push delivery | 5 |
| `mcpref-events-webhook` | `events-webhook` | `events`, `http`, `auth` | Webhook delivery | 5 |
| `mcpref-conformance` | not shipped | | The server that the conformance suite tests | 3 |

Default features: `stdio`, `tools`, `resources`, `prompts`, and `example`. No extension is on by default,
because the specification asks developers to choose each one.

## How crates join

The "Needs" column lists the features that a feature turns on. Apart from those, a feature crate
depends only on `mcpref-core` and, where it reads files, on `mcpref-content`. (2.3, 2.4)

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

Only `mcpref-server` uses `#[cfg(feature)]`, in one file. That file is the list of what is on.

## Adding your own features

The core does the safety work, so that the author of a tool writes only what the tool does.

| The author writes | The server supplies |
|---|---|
| One Rust type for the input | The JSON Schema, and refusal of unknown or invalid arguments (3.9, 10.3) |
| A description, and `ReadOnly` or `Writes` | The four annotations, and a build error if either is missing (10.4) |
| The audit target, for a tool that writes | The audit record, and a switch that starts off (9.3, 10.5) |
| A sample input for a read-only tool, or a stand-in for what a writing tool changes | The safety tests (10.7) |
| The work itself, returning a result or an error | The time limit, size limit, logs, traces, and error format (3.10, 10.6) |

`Writes` takes the function that names the audit target, so a tool cannot say that it writes and
leave that out. A tool gets only what it declares: its input, the caller, a cancellation signal, and
the settings it asks for. It never gets the caller's token.

**A failing tool does not stop the server.** Each call runs in its own Tokio task, with a time limit
and a limit on calls at the same time. The release build uses `panic = "unwind"`, because with
`abort` one panic would end the server for everyone. The server replaces Rust's panic message, which
could hold private text, with a fixed log event that gives only the place in the code. (9.2, 10.6)

A time limit, a cancellation, or a closed HTTP connection first signals the call and then, after a
short wait, aborts it. Work that blocks a thread cannot be aborted: it keeps its place in the limit
until it ends, and its second audit record is written then.

**The safety tests find the tools themselves.** `mcpref-testkit` reads the registry itself, so it
also finds tools that are switched off. It fails if it tested fewer tools than are registered. It tests
each definition for a name, a description, and annotations.

It also calls each tool, to test unknown arguments, the size limit, and private text in logs. A
read-only tool runs with a sample input from its author, and with a very low size limit so that the
limit is always reached. A tool that writes never runs for real here:
its author supplies a stand-in for whatever it changes, and the build fails without one. A new tool is covered from its first build. (10.7)

**A new feature crate** implements a provider trait. It is added in two places: `Cargo.toml` and the
one file in `mcpref-server` that lists the features. `just new feature` writes both. (10.2, 10.8)

**Long results come in pages, and the tool's author decides how.** MCP has no cursor for tool results,
so a tool that can return a lot has a `cursor` field in its own input type. The core supplies a helper
that splits a list or a text and makes the cursor, and the sample tool uses it. The limit counts text
and structured output together. The result of a tool that writes, or that asked the user for input, is
returned whole at any size, because running it again could repeat the change or the question. (3.10,
3.11, 10.3)

## Older clients

`rmcp` accepts older versions by default, so the server lists only 2026-07-28 as supported. Over
HTTP it also turns off the older session mode, and turns on `stateless_protocol_metadata_required`.
Without that option, `rmcp` treats a request with no version as an older one instead of refusing it.

Tests send an older `initialize` request, and a `tools/call` with no `_meta`, over each transport. The
second has to give `-32602`. Over HTTP it carries the version header, because `rmcp` answers a missing
header with `-32020`, which has its own test. (3.2, 3.3)

## Mounted content

The platform mounts an OCI image as a read-only folder. The server reads a folder and does not
need to know where it came from, so local development uses plain folders. (5.1, 5.2)

```text
/content
├── skills/<name>/SKILL.md      and its supporting files
├── prompts/<name>.md           front matter: name, title, description, arguments
└── resources/...               any files, with an optional resources.toml for titles and types
```

- Use an OCI **image** built `FROM scratch`, not a generic artifact, because an image keeps its
  folder structure on the platforms we checked.
- Skills use `rmcp`'s `SkillCatalog`, which skips a bad skill and gives the reason only as a log
  warning. So `mcpref-skills` first checks each skill itself and names the file and the reason. It
  then compares the folders with what the catalog loaded, and stops on any difference left. (5.4)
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
| Tasks | In memory, through `rmcp`'s `TaskManager`. A restart loses them |
| Webhook subscriptions | In memory, with a time limit. The server never grants one without expiry |

In-memory state suits one copy of the server. Each store sits behind a trait, so that a project
can supply a durable one. Until it does, the documentation says to run one copy when Tasks or
webhooks are on. (3.4, 6.3)

## Security

- The program refuses to listen beyond this computer without authorization. (4.5)
- `rmcp` does not check `Origin` when no origins are set, so `mcpref-http` always turns the check on.
  A test sends an unknown `Origin` with a valid `Host` and no origins set. (4.4)
- Tokens are checked for signature, issuer, audience, expiry, and scope. They are never passed on.
- The two authorization extensions change how a client gets a token, not how this server checks
  it. They need tests and documentation here, not crates. (4.8)
- A webhook address is resolved, checked, and then connected to at that same address, so that it
  cannot change in between. Redirects are not followed. (6.5)
- Before the first delivery, the server sends the address a signed, single-use challenge, which it has
  to return. Without this, a caller could flood someone else's address. An operator can also list
  trusted addresses, which skip the challenge. The result is kept for each caller and address. (6.7)
- The event provider trait has a function that says whether a caller may see an event type with given
  arguments. It has no default, so an author has to decide. It runs on every
  poll, when a push stream or webhook subscription starts, and at a set interval while that lasts. When
  access ends, so does the subscription. (6.9)
- Each delivery is signed as the Events specification describes, and signed again on each retry. (6.8)
- `rmcp`'s `TaskManager` finds a task by its ID alone. So `mcpref-tasks` stores the caller with each
  task and checks it before `tasks/get`, `tasks/update`, and `tasks/cancel`. Another caller gets the same answer as for an unknown ID. A test uses two callers. (6.3)
- Tools are read-only by default. The sample that writes sits behind a switch that starts off.

## Logs and telemetry

The server emits signals. Whoever runs the platform decides who hears about them.

**Logs** use `tracing`. Each event has a name and a fixed set of fields: `at`, `level`, `event`,
`request_id`, `method`, `outcome`, and `duration_ms`. Start-up and health events also have `file`, for
a content or settings file, and `reason`, from a fixed list. A panic
event has `location`, the place in the code. There is no free-text field, because that is
where private text leaks. Events from libraries are dropped, since some log whole requests. (9.1, 9.2)

**The audit log** is separate from the ordinary log and does not depend on its level. Each tool
that writes names its target through a function that the author supplies, so that no argument is
copied by default. The client is the token's subject, or `local` without authorization. Both can
identify a person, so the operator has to choose where the records go: `--audit-file <path>`, or
`--audit-file -` for standard error. (9.3, 9.4)

There are at most two records for a call, joined by an ID, because the outcome is not known until the
change is made. A first record without a second means that the outcome is unknown. When a call returns
a task, the second record is written when the task ends. If only the second one fails, the caller still gets the real result, the log reports the
failure, and the server refuses further writes until the audit log works again.

**Health checks** give only a status code. They skip the `Host` check, because Kubernetes calls them by
the pod's IP address. `/readyz` succeeds once the content has loaded. The
reasons for a failure go to the log. (9.5)

**Telemetry** is not in the default build, because OpenTelemetry brings many dependencies.
Export and the metrics endpoint have separate switches, both off. Metric names look like
`<server>_requests_total`, and no label holds a user, tenant, or document. The metrics endpoint has no token check, so listening
beyond this computer needs a separate option that accepts that risk by name. (9.6, 9.8)

`rmcp` reads `traceparent` and `tracestate` from a request's `_meta`. Both come from the client, so
a value that is not valid W3C Trace Context is ignored, and `baggage` is never recorded. (9.7)

One test proves 9.2: it puts a unique string in an argument, a document, and a token, runs at the
most detailed level with telemetry on, and looks for that string in every output. It also makes a tool
panic with that string in its message. In the audit log, the string may appear only as a target.

If a signal fails while the server runs, the server drops it and keeps serving. The audit log is
the exception, as described above.

## Server card

The card's schema is stricter than `server/discover`. Its `name` is `<namespace>/<project name>`, such
as `com.example/weather`, and its description is required and has at most 100 characters. The same
name and description are used in `server/discover`, so the two always agree. (6.6)

The card is at `<MCP address>/server-card`, and the AI Catalog is at `/.well-known/ai-catalog.json`. Both
are public, so they need no token, skip the `Origin` check, and send the CORS and caching headers that
the specification gives. They hold only the public address, name, version, and description. The
server cannot know its public address, so `server-card` needs it as a setting and refuses to start
without it.

## Known gaps in the conformance suite

Of the 37 server scenarios required for 2026-07-28, four pass only if the server requests Sampling
or Roots. The owner left those features out, so these four fail by design:

| Scenario | Needs |
|---|---|
| `input-required-result-basic-sampling` | Sampling |
| `input-required-result-basic-list-roots` | Roots |
| `input-required-result-multiple-input-requests` | Both |
| `input-required-result-capability-check` | Sampling: the test client declares nothing else |

The last one checks that the server never asks for input the client did not declare. A test of our
own covers that rule with elicitation. (3.6)

The project therefore says "2026-07-28, without the deprecated features", never "fully
conformant". The suite has no Events or Server Cards scenarios, so this project tests those itself.

**Task status notifications are a gap too.** `rmcp` drops `taskIds` from a subscription request and
refuses to send `notifications/tasks`, so clients ask for the status with `tasks/get` instead.
Phase 4 starts by checking the newest `rmcp`. If it still cannot send them, the owner decides whether
to add that to `rmcp` or to leave the gap.

## Template

`cargo-generate` normally fills in `{{ placeholders }}`, but those would stop the template itself
from compiling. Instead, `cargo-generate.toml` excludes every file from filling in, which also
protects `{{argument}}` in prompts and `${{ }}` in workflows. A hook script then does the work:

- It replaces `mcpref-` with the project's name and a hyphen, and `mcpref_` with the name in
  underscores and an underscore, because Rust code cannot use a hyphen.
- It writes the description and namespace into the project's settings and manifests, escaped for each
  file format. It first refuses a description that is empty or over 100 characters, and a namespace
  that the server card's schema does not allow, or that makes a name of over 200 characters with the
  project's name.
- It removes the crates that were not chosen.
- It removes `mcpref-conformance` and its step in `just check`. That suite tests the template, and
  needs features that a small project does not have.

The template stays a normal project that `just check` can test. (1.3, 1.4)

`cargo-generate` cannot bring later fixes into a project it created. The README says so.

## Testing

- Unit tests in each crate; behavior tests against the real program over both transports.
- The official conformance suite, at a pinned version, in the template's own `just check`. It needs
  Node.
- `just features` builds and tests no features, each alone, and all.
- `just template` generates three projects (smallest, default, everything), each with a hyphen in its
  name, and runs each one's own checks. It also compares prompts and workflows with the originals,
  and looks for any value left over from the template. One description holds quotes and backslashes.
- `just container` builds the `scratch` image and runs it with content mounted, with a read-only
  file system and a non-root user.

`just check` runs the first two on each part of a stack; conformance joins it in Phase 3, because
the suite needs HTTP. `just gate` runs all of them at the end
of a phase, because the last three are slow.

## Work without GitHub Actions

Actions is turned off in the repository's settings. The workflow files are kept correct with
`actionlint` and the pin check. After `just check` passes on a commit, its result is posted to
that commit as the status `local/just-check`, because the merge tool refuses a part with no check
result. The status says that it came from a local run.

## Risks

| Risk | What we do |
|---|---|
| Beta extensions change | One crate each, with the specification's commit recorded beside its tests |
| `rmcp` changes often | Exact version pinned; only `mcpref-core` and the transport crates touch its service types |
| Push delivery may not fit `rmcp`'s HTTP stream | Phase 5 starts with that one test. If it fails, stop and ask the owner |
| A cryptography library may not build for `scratch` | Phase 1 builds the container; Phase 3 repeats it before other authorization work |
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
| D8 | Resources are mounted too; tasks are not | Derived; the owner said "perhaps" for tasks |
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
