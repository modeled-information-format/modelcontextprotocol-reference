# Changelog

This file follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

An entry that starts with **Breaking:** changes an interface that generated projects depend on, so a project has to
change when it updates its `mcpref-*` crate versions.

## [Unreleased]

## [0.2.1] - 2027-01-02

### Fixed

- `mcpref-core`: `Changes::listen` now deduplicates repeated registrations of the same listener so a provider sharing
  one `Changes` across multiple traits does not send duplicate `list_changed` notifications.
- `.github/workflows/ci.yml`: granted `actions: read` to `secrets` and `pull-requests: write` to `dependencies` so
  reusable workflows start cleanly without `startup_failure`.
- `.github/workflows/release.yml`: installed checksum-verified `cosign` v3.1.7 and pulled `registry:2` before
  `just release` so `fetch_real` passes on `ubuntu-latest`.
- `docs/adr/`: normalized audit entry headings and status values in ADR-001, ADR-004, ADR-009, ADR-010, ADR-015, and
  ADR-018 for strict `structured-madr` validation.

## [0.2.0] - 2027-01-02

### Added

- `mcpref_server::App`, the entry point of the server's library: the program's crate of a project gives it the name, the
  namespace, the description, the version, and the tools, events, and features to register. Generated projects depend on
  this interface. From now on, a change to it is an entry that starts with **Breaking:**.
- `scripts/publish-crates.sh` (and `just publish-crates`) publishes the 23 reusable `mcpref-*` crates to crates.io in
  dependency order, skipping already-published versions and handling HTTP 429 rate limits automatically.
- `.github/workflows/publish.yml` publishes the reusable `mcpref-*` crates via crates.io Trusted Publishing (OIDC) with
  SLSA provenance attestation on version tags, paired with `scripts/check-publishable.sh` (`just check-publishable`,
  `just test-release-check`) and `just check-versions`.
- A page on how to take an update from the template, and an `update-template` skill in each generated project that
  bumps the `mcpref-*` versions in `Cargo.toml`, runs `cargo update`, and checks the project on a branch.
- Seven reference pages, one for each of these features: HTTP, authorization, traces and metrics, tools, tasks, events,
  and webhooks. Each lists the options, the limits, and the errors of its feature. A project gets the pages of the
  features that it chose.

### Changed

- The rule on when to run `just check`, `just gate`, and `just release` is gone. One rule remains: run `just gate`
  once on the finished work, before it merges to `main`. The Git hooks, `just hooks`, and `scripts/check-hooks.sh`
  are removed, also from generated projects. ADR-017 records it and supersedes ADR-015.
- The 23 reusable `mcpref-*` crates are published to crates.io (removing `publish = false` from their manifests), and
  generated projects no longer copy `crates/mcpref-*` folders or track them with `template.toml`. Instead, generated
  projects hold only their own crates (`<name>`, `<name>-custom`, `<name>-custom-events`) and depend on `mcpref-*` by
  version through Cargo. `scripts/check-template-crates.mjs` and `scripts/update-template.mjs` are removed. ADR-018
  records this and supersedes ADR-014.
- The features `content-oci` and `content-oci-fetch`, for OCI artifacts that an operator names. They serve nothing yet.
  `mcpref-content-oci` has the digest that names an artifact, and checks bytes against it.
- `mcpref-content-oci` reads an OCI layout folder: it finds the manifest by its digest, checks every blob against its
  digest before use, unpacks gzip up to a limit, and never writes. `just features` checks that only this feature brings
  code that reads archives.
- `mcpref-content-oci` turns the layers of an artifact into files. It refuses a symbolic link, a hard link, a device, a
  pipe, a hidden file, and a path that has `..` or starts with `/`, with the words that a content folder uses.
- `mcpref-content-oci` limits what it loads: 16 artifacts, each with 10,000 files and 64 MiB, unless the caller raises a limit.
- With `content-oci`, the options `--mount` and `--mounts FILE` name OCI artifacts in a local layout, and
  `--max-mounts`, `--max-mount-files`, and `--max-mount-bytes` raise the limits. One check reads the argument and the
  TOML file, and one start names every mount that breaks a rule. The artifacts are loaded and checked, and not served yet.
- With `content-oci`, the variable `MCPREF_MOUNT` holds mounts with `;` between them and is read only without
  `--mount`, and `MCPREF_MOUNTS_FILE` names the file of mounts. The help names both and never shows a value. A
  generated project names them after itself. `clap` has the feature `env` for this. No other option reads a variable.
- `mcpref-content-oci` maps the files of a mount: `path` and `kind` decide what each file becomes, a mount without a
  `kind` has the folders of a content folder, and each path gets the domain. Nothing inside an artifact decides it. A
  mount that holds a kind whose feature is not built in stops the server, and the error names the kind.
- With `content-oci`, the server serves what its mounts hold: a resource as `content:///DOMAIN/PATH`, a skill as
  `skill://DOMAIN/NAME/SKILL.md`, and a prompt as `DOMAIN_NAME`. One provider holds every domain. A mount that gives a
  URI or a name that the content folder also gives stops the server with the error `content-clash`.
- The pages [Serve a local layout](docs/how-to/serve-a-local-layout.md) and [Mounts](docs/reference/mounts.md), and a
  check in `just gate` that the image serves a layout as a user without rights, from a read-only folder.
- With `content-oci`, one start names every bad file of the content folder and of every mount, and
  `--skip-bad-content` starts the server without them. It never excuses a wrong mount, manifest, or digest. The log
  has the event `mount_loaded`, with the domain, the digest, and the count of files of each kind, and no content.
- `mcpref-content-oci` has `Limits::tree`, which gives the checked files of a checked mount to any crate.
- With `content-oci`, a mount can name a public key with `key=FILE`. The server then serves the artifact only with a
  cosign signature under that key: the older format with a simple signing payload, and an ECDSA P-256 key. Without a
  valid signature the server stops with `artifact-invalid`, and `--skip-bad-content` does not help.
- With `content-oci`, `--allow-runtime-mounts` offers the tools `mount_artifact` and `unmount_artifact` over standard
  input and output. It needs `--allow-writes` and at least one `--runtime-source`, and `--runtime-key` requires a
  signature. A client that subscribed is told which lists changed, and each change has a record in the audit log. The
  variable `MCPREF_ALLOW_RUNTIME_MOUNTS` turns the switch on too. The new start error is `runtime-mounts-refused`.
  It also stops a `--runtime-source` that is no folder, and a `--runtime-key` that cannot be used. The server
  reads one artifact at a time for its clients.
- With `content-oci`, `--single-instance`, or the variable `MCPREF_SINGLE_INSTANCE`, states that one copy of the
  program serves the clients. With it and with `--issuer`, `--allow-runtime-mounts` also works over HTTP, and a caller
  needs the scope for writing for the two tools. Without either, the server still refuses the switch over HTTP.
- With `content-oci-fetch`, a client can mount from a registry while the server runs. `--runtime-source` takes a
  registry with a repository, which `--mount-registry` has to allow too. The server needs `--runtime-key` or
  `--mount-policy` for it, and with the key it writes the signature policy of each fetch itself. One fetch runs at a
  time, and a call of `mount_artifact` may take 360 seconds in such a program.
  ADR-016 records the decision.
- With `content-oci-fetch`, a mount can name a registry as its source. The server starts skopeo for each registry that
  `--mount-registry` allows, with a cleared environment and a home folder of its own, a time limit, and a size limit, and keeps nothing that skopeo
  prints. The options `--mount-scratch`, `--mount-auth-file`, `--mount-policy`, `--mount-registries-d`, and
  `--mount-fetch-seconds` steer the fetch. A client cannot mount from a registry at run time. For a mount with a
  `key`, the server writes the signature policy for skopeo from that key, and uses no policy of the operator.
- `fetch.Dockerfile` builds a second image with the program and skopeo, and the page
  [Serve an artifact from a registry](docs/how-to/serve-from-a-registry.md) gives the steps. No check builds or scans
  that image yet.
- `just release` runs a test that fetches a signed artifact with the real skopeo. It needs skopeo, cosign, and Docker.
- The image of the program gets its C compiler step whenever Cargo lists `aws-lc-sys`, also without `https`.
- A reference page for the server card and the catalog. It shows the card of this server, or in a generated project the card of
  that project.
- Every page under `docs` is a MIF document, and has the form of its kind: prerequisites and a result in each guide, one
  shape for each entry in the reference, and the reasons on the pages that explain. Generated projects get the pages without
  the ids.
- Three pages that explain how the server is built, what keeps it safe, and why content travels in an image, and a
  tutorial that ships skills and resources in one.
- The workspace, its checks, and the first decision records.
- `mcpref-core`, with the server's identity and the limits that the Server Cards schema sets for it.
- `mcpref-core` answers `server/discover`, refuses older protocol versions, and passes requests to the
  features that are built in. It also holds the log and the audit log.
- Tools: an author writes one type for the arguments and one function, and the server derives the schema,
  checks the arguments, and limits the time, the size, and how many calls run at once.
- Tools that change something are off until `--allow-writes` and `--audit-file` are given.
- `cargo generate` makes a project that holds only the chosen features, and passes its own checks.
- One Cargo feature for each optional crate, and `just features` to test every one of them.
- `just new tool NAME` and `just new feature NAME` add a working sample with a test.
- An image that holds only the program, for x86-64 and ARM64, and `just container` to check it.
- The `mcpref stdio` program, two sample tools, and safety tests that run on every tool.
- `mcpref-content` reads a mounted folder without following links, and gives a reason for each file that it
  refuses.
- Resources: each file in the folder that `--content` names, with titles, types, and templates from an
  optional `resources.toml`. The server stops when a file cannot be served, and names every one.
- Prompts: each Markdown file in the content folder, with its arguments in a header. Completion suggests values
  for them and for the names in resource templates, and is off by default.
- Questions to the user: a tool, prompt, or resource can ask with a form or send the user to a page. The answers travel
  in signed state, which is refused if it was changed, is older than ten minutes, or is for another request or caller.
- Subscriptions: a provider written in code can report that a list or resource changed, and each client that
  subscribed is told. A subscription ends with a notification and a result when the server stops, and after an hour if the
  caller has a token.
- Streamable HTTP, off by default. The server listens only on this computer, checks the `Host` and `Origin` of each
  request for the protocol, answers `/livez` and `/readyz`, and finishes running requests before it stops. It refuses to
  start where others could reach it without authorization or HTTPS, unless an option accepts that by name.
- Authorization over HTTP, off by default: the server publishes where to get a token, and accepts only an
  unexpired one that a configured issuer signed for this server. Tools that change something need a scope of their own.
- OAuth Client Credentials and Enterprise-Managed Authorization, each with an option that lists it in
  `server/discover`. A program with no user is a caller of its own.
- Traces for OpenTelemetry and metrics for Prometheus. Each is off by default, and holds no private text. Metrics
  can be read only on this computer, unless an option accepts more by name.
- Skills, off by default: each folder in the content folder with a `SKILL.md`, with the size and digest of every file.
  A skill is served whole or not at all, and one with a mistake stops the server with the reason.
- Tasks, off by default: a tool can answer at once and go on working, and ask the user meanwhile. Each task has a
  longest time, and ends then even if nobody asks for it. Clients ask for the status; the server sends no
  notifications of it.
- Pages for the results of tools (the Apps extension), off by default. A page reaches no other site unless its
  settings name it, and clients without pages get the text.
- A server card and an AI Catalog, off by default, tell a client about the server before it connects. A test
  compares the card with the published schema.
- Events, off by default: a client polls for what happened in another system, or keeps a stream open. The author
  has to say who may hear of each event. `just new event NAME` adds one with a test.
- Events by webhook, off by default and only with authorization. The server sends to an address only if it is on the
  public internet, and has agreed or is on a host that the operator trusts. It signs each message, and sends it again if it does not arrive.
- The official conformance suite runs in `just gate`. A result that is not the listed one fails it.
- A sample content image that holds only files, and a guide to mount it in Docker and Kubernetes.
- A page that maps each rule of the specification to its test, and one that shows the evidence for each requirement.
  `just check` fails when either names something that does not exist.
- A slow log, a slow audit disk, or a provider that panics does not leave clients without an answer, and one caller with
  a token cannot use up all tasks.
- A tutorial, and a page that says what each feature adds and needs.
- Three levels of checks, each longer than the one before: `just check`, `just gate`, and `just release`. `gate` and
  `release` print the time of each step.
- `just evaluate` asks a model ten questions about invented documents through a real client.
