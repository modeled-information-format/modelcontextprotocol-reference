---
id: 221b8e4a-8dfb-49ef-afd1-a951bb1c4024
type: procedural
created: '2026-12-31T06:30:00Z'
modified: '2026-12-31T21:00:00Z'
namespace: specs/mcp-server
title: "Tasks: OCI artifacts named by argument"
description: "Five phases, each with a gate."
tags:
  - specs
  - mcp
  - content
  - oci
  - tasks
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-31T06:30:00Z'
  recordedAt: '2026-12-31T06:30:00Z'
relationships:
  - type: relates-to
    target: /specs/content-oci/design.md
  - type: relates-to
    target: /specs/content-oci/requirements.md
  - type: relates-to
    target: /specs/content-oci/spike-signatures.md
---

# Tasks: OCI artifacts named by argument

Each phase is one stack of pull requests. Each numbered item is one pull request, lowest first, and holds its
own tests and documentation. Numbers in parentheses are [requirements](requirements.md). A task also settles
the points that "Settled when built" in [`design.md`](design.md) gives it. A task is ticked when its work is on
`main`.

The owner accepted ADR-011, ADR-012, and ADR-013 on 2026-12-31. Task 1.1 was that acceptance.

Every phase ends with the same gate:

1. `just gate` passes on the top of the stack.
2. `health-review` runs on the phase, with a pass limit from the owner, and the owner closes it.
3. The owner approves the merge.

If a gate fails, stop and report. Do not start the next phase.

Every safety rule gets a test that fails without the rule. Write the test first, watch it fail, and say so in
the pull request.

## Phase 1: A layout is read safely

After this phase the crate can turn a local layout into files in memory. The server does not use it yet.

- [x] 1.1 The owner accepts ADR-011, ADR-012, and ADR-013, and settles the open questions in the requirements.
  This task holds no code
- [x] 1.2 The crate `mcpref-content-oci` with its digest type, the Cargo features `content-oci` and
  `content-oci-fetch`, and the joining file, with nothing to serve yet. The template offers both features from
  this task on, because its checks refuse a Cargo feature that is not offered (8.1, 8.3, 8.4, 8.7, 8.8)
- [x] 1.3 Choose and pin the tar and gzip crates, where they are first used: Cargo warns about a dependency
  that no code uses. A check shows that the program without the feature holds neither (8.2). The layout reader: `index.json`, the manifest by its digest, and each blob hashed before use. Tests,
  each watched failing first: a layer with changed data under its old digest, a manifest that the digest does not
  name, a tar layer with and without gzip, a plain blob, an entry for another platform, and a read-only
  folder (2.1 to 2.3, 2.6 to 2.8)
- [x] 1.4 The tree and its refusals, with one test for each: a symbolic link, a hard link, a device, a pipe, a
  hidden file, a path with `..`, and a path that starts with `/`. Tests with random input for the reader (2.4, 2.5)
- [x] 1.5 The limits on mounts, files, and size in the crate, each with a test at the limit and above it. The
  options that raise them come in task 2.1, with the option that names a mount. Task 1.3 has the test with a
  small layer that unpacks past the limit (6.1 to 6.3)

## Phase 2: Mounts, mapping, and domains

After this phase an operator can serve local layouts by argument, by variable, and by file.

- [x] 2.1 The mount model, its text reader, its TOML reader, and the one check, with the options that raise the
  limits of task 1.5. A test for each refusal (1.1, 1.3, 1.5, 1.6, 3.7, 3.8, 6.1, 6.2)
  - [x] 2.1.1 One public function, `Limits::tree`, from a checked mount to its checked files, which the server
    calls for every mount. The owner asked for it on 2026-12-31, so that another crate can read a mount (8.9)
- [x] 2.2 `clap` with `env` in the workspace, the variables `MCPREF_MOUNT` and `MCPREF_MOUNTS_FILE`, and the help
  text. One test gives the same mounts in all three forms and compares what is read. Task 2.4 compares what is
  served, because nothing is served before it. A test shows that no earlier option reads a variable (1.2, 1.4, 1.7, 1.8)
- [x] 2.3 The mapper: `path`, `kind`, the default layout, and the domain in every URI and name. Settle how
  `rmcp` treats a skill under a domain. A test shows that annotations in an artifact change nothing. Settled
  what a project gets that chose `content-oci` and none of `resources`, `prompts`, and `skills`: it refuses
  every mount and names the kind, and keeps an option `--content` that serves nothing (3.1 to 3.4, 3.9)
- [x] 2.4 The one provider for every domain, and the refusal of clashes: two mounts of one domain, and a URI or
  a name that the folder option also gives. One test gives the same mounts in all three forms and compares what
  is served (1.4, 3.5, 3.6)
- [x] 2.5 Bad content, errors, and the log: the start error with domain, file, and reason, `--skip-bad-content`,
  the faults that it does not excuse, the stable error types, and the load event. A test reads the log of a load
  and finds no content (2.9, 2.10, 6.4 to 6.6)
- [x] 2.6 A test in `just gate` runs the program in the `scratch` image as user 65532 with a read-only root and a
  layout. The how-to page for a local layout and the reference page of mounts (8.5, 9.1, 9.2)

## Phase 3: Signatures and the registry

After this phase an operator can require a signature and fetch from a registry.

- [x] 3.1 A second spike, as a report: the signature that the current cosign writes into a layout, what skopeo
  needs to check one from a registry, and whether a failed sign-in puts a secret into skopeo's output. **Stop
  for the owner's decision.** No code. Done: the [report](spike-signatures.md). The owner decided on
  2026-12-31, and the [design](design.md#signatures) holds the decisions
- [x] 3.2 The signature check for a layout, with a key. Tests, each watched failing first: no signature, a
  signature by another key, and a signature for another digest (5.1, 5.2, 5.4)
- [x] 3.3 The fetch: the allowlist of registries, the temporary folder, the start of skopeo, the time limit, the
  size limit, and the removal. Tests use a stand-in program. A build without the feature names what is
  missing (4.1 to 4.4, 4.8 to 4.10)
- [x] 3.4 Credentials, output, and policy. Tests, each watched failing first: a stand-in that prints a marked
  secret, the environment that it receives, and its arguments. A test in `just gate` fetches a signed artifact
  from a local registry with the real skopeo (4.5 to 4.7, 5.3). Corrected when built: the test with the real
  skopeo is `fetch_real` in `mcpref-content-oci`. It is ignored in an ordinary run, and the release level runs
  it, because it needs `skopeo`, `cosign`, and Docker with the image `registry:2`. Corrected after the review:
  for a mount with a key, the server writes the policy from the key, and the test also fetches an unsigned
  artifact and one that another key signed, which are both refused
- [x] 3.5 The second container image, with the server and skopeo, and the how-to page for a registry (8.6,
  9.1). The server checks the cosign signature of each mount with a key when it starts (tasks 3.2 and 3.3,
  requirements 5.1 and 5.3). `fetch.Dockerfile` was built once for ARM64 with a stand-in for the program, and
  skopeo fetched in it as user 65532 with a read-only root. No check of the repository builds the image

## Phase 4: Mounting at run time

After this phase a client can add and remove a domain while the server runs.

- [x] 4.1 Settle how a client learns that the list of skills changed. If it needs a new entry in the core's
  `Change`, **stop and ask the owner**, because a feature does not edit `mcpref-core`. No code. Settled: it needs
  none. The [design](design.md#settled-when-built) says why
- [x] 4.2 The switch, the allowlist of sources, and the refusal to start on a shared transport or over HTTP
  without authorization. A test finds neither tool without the switch (7.1 to 7.3, 7.9). Corrected when built:
  the transport `http` is always one that copies share, so the switch is refused over HTTP with or without
  authorization. The [design](design.md#the-tools-for-run-time) says what that leaves open
- [x] 4.3 The tools `mount_artifact` and `unmount_artifact`. One test for each refusal: a source off the
  allowlist, a domain that exists, a start-up domain, a missing signature, and a missing scope. A test compares
  the lists before and after a refused request (7.4 to 7.8, 7.12). Corrected when built: there is no test for
  a missing scope, because the tools do not run over HTTP (task 4.2). Until phase 3 can check a signature, a
  mount is refused whenever the operator requires one
- [x] 4.4 The audit records and the list changes. A test reads the record of a mount and of a refusal, and a
  test with a subscription receives the change (7.10, 7.11)

## Phase 5: The template and the documents

- [x] 5.1 `scripts/check-template.sh` generates a project with the feature and a layout, and asks it for a
  resource of the layout. Task 1.2 made the feature a choice of the template (8.8)
- [x] 5.2 The pages: the command line, the features, the errors, the logs, the two explanation pages on content
  and on safety, a short part in the content tutorial, the index, and the changelog. The out-of-scope list of the
  template's requirements names this feature as the exception (9.3, 9.4)

## What each phase costs

Each pull request runs `just check`, and each phase runs `just gate` and one `health-review`. That is 22 pull
requests in five stacks. Phases 3 and 4 each start with a task that may stop the phase.

## Phase 6: The limits that the owner ordered away before the release

After this phase a client can mount over HTTP where one copy runs, and can mount from a registry.

- [x] 6.1 The option `--single-instance`, by which the operator states that one copy of the program runs
  ([ADR-016](../../adr/ADR-016-run-time-mounting-over-http-for-a-server-with-one-copy.md)). With it and with authorization, the
  switch is allowed over HTTP. Tests, each watched failing first: HTTP without the option, with the option and
  without authorization, with both a mount that a second caller then lists, and the variable. A test with a
  token without the scope for writing is refused; it tests a rule of the HTTP transport, which was not turned
  off to watch it fail (7.8, 7.9, 7.13)
- [x] 6.2 A client mounts from a registry at run time, with the `Fetch` of the start. Tests with the stand-in
  for skopeo, each watched failing first with its rule off: a registry off `--mount-registry`, off
  `--runtime-source`, no key and no policy, a fetch over the time limit, three calls at once of which one
  fetches at a time and the others wait, a call whose turn does not come in time, and no folder left after
  success and after failure. The test `fetch_real` mounts a signed and an unsigned artifact at run time from a
  local registry (7.14 to 7.16)
