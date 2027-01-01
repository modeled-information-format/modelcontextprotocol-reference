---
id: cd7d9c20-9c37-450a-b5bc-96fdc25ec7f0
type: semantic
created: '2026-12-31T06:30:00Z'
modified: '2026-12-31T21:00:00Z'
namespace: specs/mcp-server
title: "Design: OCI artifacts named by argument"
description: "How the optional feature content-oci is built, what was checked in the source, and what is still open."
tags:
  - specs
  - mcp
  - content
  - oci
  - design
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-31T06:30:00Z'
  recordedAt: '2026-12-31T06:30:00Z'
relationships:
  - type: relates-to
    target: /specs/content-oci/requirements.md
  - type: relates-to
    target: /specs/content-oci/spike.md
  - type: relates-to
    target: /specs/content-oci/spike-signatures.md
  - type: relates-to
    target: /specs/content-oci/tasks.md
---

# Design: OCI artifacts named by argument

The requirements are in [`requirements.md`](requirements.md). Numbers in parentheses refer to them. The
[spike report](spike.md) holds the test results, and [`tasks.md`](tasks.md) holds the order of the work.

The owner accepted this design on 2026-12-31. It rests on three decision records:
[ADR-011](../../adr/ADR-011-feature-loads-artifacts-named-by-argument.md),
[ADR-012](../../adr/ADR-012-operator-maps-artifact-content.md), and
[ADR-013](../../adr/ADR-013-clients-mount-artifacts-at-run-time.md).

## Overview

A new crate, `mcpref-content-oci`, turns each mount into files in memory and serves them through the provider
traits of the core. It reads an OCI layout with its own code. For a registry, it lets skopeo write a temporary
layout first. It does not use `composefs-oci`. (8.4)

The crate reuses the crates that serve content today. They take files, not folders, so the new crate needs no
folder on disk:

- `mcpref_resources::Resources::new(kind, files)`
- `mcpref_prompts::Prompts::new(kind, files)`
- `mcpref_skills::Skills::new(kind, files, lost)`

Each takes `mcpref_content::File` values, which hold a path and bytes, and returns what it refused.

## What was checked in the source

| Claim | Where | Result |
|---|---|---|
| A feature adds its own options and joins the builder | `crates/mcpref-server/src/feature.rs`, the trait `Feature` | Confirmed |
| A feature can refuse a transport before the server starts | `Feature::check`, and `Transport::is_shared` | Confirmed |
| The builder takes several providers of resources, prompts, and skills | `crates/mcpref-core/src/server.rs`, `resources`, `prompts`, `skills` | Confirmed |
| The builder takes one provider of tools | `ServerBuilder::tools`, which fails with `ToolsTwice` | Confirmed. The new tools join through the list `TOOLS` in `features.rs` |
| The content crates build from files in memory | `crates/mcpref-content/src/read.rs`, `File::new` | Confirmed |
| A resource has the URI `content:///PATH` | `crates/mcpref-resources/src/uri.rs` | Confirmed |
| A skill has the URI `skill://PATH`, and its name is the last folder name | `crates/mcpref-skills/src/files.rs`, `uri` and `split` | Confirmed |
| A prompt's name may hold only letters, digits, `_`, and `-` | `crates/mcpref-prompts/src/text.rs`, `is_name` | Confirmed |
| A provider can report a change of the lists of tools, prompts, and resources | `crates/mcpref-core/src/change.rs`, the type `Change` | Confirmed. It has no entry for skills |
| The workspace has `sha2` and `toml` | `Cargo.toml` | Confirmed |
| `clap` is built without `env` | `Cargo.toml`, line 47 | Confirmed |
| The workspace names `aws-lc-rs` itself | `Cargo.toml` | Not so. It arrives only through `ureq`. The crate must name it |
| `deny.toml` bans `openssl` | `deny.toml`, line 69 | Confirmed |

| `rmcp` =3.17.1 accepts a skill under a domain | `src/model/skill.rs`: `skill_name_from_uri` takes the last part of the path before `SKILL.md`, and `Skill::validate` compares only that part with the name in the header | Confirmed. `skill://handbook/review-text/SKILL.md` is valid with the name `review-text` |
| Two skills with one name may be in one list | `src/model/skill.rs`: `validate_skills` refuses a URI that is there twice, and never compares names. `src/handler/server.rs` line 346 calls it on the result of `skills/list` | Confirmed. The name needs no domain |
| A file of a skill must be under the folder of its `SKILL.md` | `src/model/skill.rs`: `manifest_resource_key` | Confirmed. The domain is above that folder, so it changes nothing |
| A prompt's name is the name of its file | `crates/mcpref-prompts/src/files.rs`, `read` | Confirmed. The header may repeat the name, and may not change it |
| `rmcp` =3.17.1 can tell a client that the list of skills changed | `src/model.rs`: `SubscriptionFilter` has four fields, for the lists of tools, prompts, and resources, and for single resources. `src/service/server.rs`: the sink has `notify_tool_list_changed`, `notify_prompt_list_changed`, `notify_resource_list_changed`, and `notify_resource_updated`. `src/model/skill.rs`: `SkillsCapability` has only `directory_read` | Not so. It has no notice and no subscription for skills |
| Every file of a skill is a resource | `crates/mcpref-core/src/server.rs`, `check_skills`, and `Served::skills` of the new crate | Confirmed. A new skill adds `skill://DOMAIN/NAME/SKILL.md` to `resources/list` |
| The core passes on the changes of a provider of resources and of prompts | `crates/mcpref-core/src/server.rs`, where the server is built: it asks the providers of tools, resources, and prompts for `changes()` | Confirmed. It does not ask a provider of skills |

Not checked yet: how the core finds a clash between two providers. It is in
[Settled when built](#settled-when-built).

## Architecture

```text
--mount, MCPREF_MOUNT, --mounts FILE
        │
        ▼
   mount model ──► one check for all three forms
        │
        ├── folder ───────────────────────────┐
        │                                     ▼
        └── registry ─► skopeo copy ─► temporary layout ─► layout reader
                                                              │  hash every blob
                                                              ▼
                                                        tree of files
                                                              │  refuse links, special files, bad paths
                                                              ▼
                                                           mapper
                                                              │  path, kind, domain
                                                              ▼
                                       Resources, Prompts, Skills of the content crates
                                                              │
                                                              ▼
                                               one provider that holds every domain
```

The crate has no code for a transport, and no code for the protocol.

## Crates and features

| Part | Where | Notes |
|---|---|---|
| `mcpref-content-oci` | `crates/mcpref-content-oci` | Depends on `mcpref-core` and `mcpref-content`. It does not depend on `mcpref-resources`, `mcpref-prompts`, or `mcpref-skills`: generation removes a crate that needs a crate that was not chosen, so the feature could not be chosen without all three. The joining file hands the crate each kind that is built in |
| Cargo feature `content-oci` | `crates/mcpref-server/Cargo.toml` | Off by default. It needs `content` (8.1, 8.2) |
| Cargo feature `content-oci-fetch` | The same file | Off by default. It turns on `content-oci` and the crate's feature `fetch` (8.1) |
| The joining file | `crates/mcpref-server/src/features/content_oci.rs`, with two lines in `features.rs` | This is how every feature joins. No other crate changes (8.3) |
| `clap` with `env` | The workspace `Cargo.toml` | A change to the workspace, not to a crate's code (1.2, 1.3) |

New dependencies, each checked by `cargo deny` before it is added:

- A tar reader and a gzip reader, both in pure Rust. The task that adds them names the crates and pins them.
- `serde_json` and `toml`, which the workspace has.
- `sha2`, which the workspace has.
- `aws-lc-rs` for the signature check, which the lock file already holds through `ureq`.

## Components and interfaces

### The mount model

One structure holds a mount: `type`, `source`, `domain`, `path`, `kind`, and `key`. Three readers fill it: the
text of an argument, the text of the variable, and a TOML table. One function, `check`, takes the list from all
three and returns every fault at once. (1.1 to 1.6, 3.5, 3.7, 3.8)

- The text form is a list of `key=value` pairs with commas between them, as Docker writes `--mount`.
- The TOML reader refuses unknown names through `serde`.
- The order of the served lists does not depend on the order of the mounts. The core sorts by URI and by name. (1.4)
- `clap` reads `MCPREF_MOUNT` only when `--mount` is absent, which is how its `env` feature works. `hide_env_values`
  keeps values out of the help. (1.2, 1.7)

A generated project names the two variables after itself: `MCPREF_MOUNT` becomes `MY_SERVER_MOUNT` for a
project named `my-server`. The server crate is never rewritten in a project, so the name is made when the
program starts: the feature asks `App::variable`, and gives the result to `clap`, which needs its `string`
feature for a name that is not fixed. `template/setup.mjs` renames the variables only in the pages and the
scripts.

Built in task 2.1:

- `Mounts` collects the mounts of every form: `text` for an argument, `variable` for the variable, and `file` for
  the TOML text. `Mounts::check` is the one check. It returns a `Mount` for each, or every fault at once. A fault
  names its mount by number, counted from 1: first those of the arguments or of the variable, then those of the file.
- Only `check` makes a `Mount`, so a `Mount` is proof that the rules hold.
- A source is a folder when it is a full path, or starts with `./` or `../`. Anything else would be a registry
  reference. The check refuses it and names the feature `content-oci-fetch` where that is missing (4.2). The
  fetch itself comes in task 3.3.
- A mount with a `key` is refused until task 3.2 can check a signature, so that no artifact is served unchecked
  when the operator asked for a check. (5.2)
- The options `--max-mounts`, `--max-mount-files`, and `--max-mount-bytes` raise the limits. They have no
  variable. (6.1, 6.2)
- `Limits::tree(&self, mount: &Mount) -> Result<Tree, OciError>` is the one way from a checked mount to its
  checked files. It reads the artifact, checks every digest, keeps to the limits, and keeps what is under
  `path`, with paths that start below `path`. It does not apply the mapping. The server calls it for every
  mount, and another crate can call it too. A signature and a registry source will pass through the same
  function. (8.9)

### The layout reader

It reads `oci-layout`, `index.json`, the manifest, and the blobs.

1. It finds the manifest whose digest the source names. If the index has no such entry, the mount is refused. (1.5, 2.3)
2. It reads each blob through a reader that hashes while it reads, and compares the result before any byte goes
   on. A blob is read whole into memory, hashed, and only then parsed. (2.2)
3. It ignores `platform`. (2.7) The digest may name an index of manifests, as a build for several platforms
   makes one. Content has no platform, so the reader takes such an index only when all its manifests hold the
   same layers, with the same media types and annotations, and refuses it otherwise. It passes over a manifest that only attests to another.
4. It opens files for reading only. (2.8)

The reader accepts two shapes of artifact. (2.6)

| Shape | How it is known | What becomes the tree |
|---|---|---|
| A content image | Layers with a tar media type, with or without gzip, and no title | The entries of the layers, in order. A later layer replaces a file of an earlier one. A whiteout entry is refused, and what it removes is not served. An entry that is refused takes away the file that an earlier layer had at its path. No path is a file and a folder at once: the later entry decides |
| A plain artifact | Layers with the annotation `org.opencontainers.image.title`, whatever their media type | Each blob is one file, at the path in the annotation |

ORAS gives a file the media type of a tar layer unless it is told another one, so the title decides and not the
media type. ORAS marks a folder that it packed with `land.oras.content.unpack`, or with
`io.deis.oras.content.unpack`, which its library names as the key from before version 3. Such a layer is read
as a tar layer packed with gzip, whatever its media type.

The title annotation gives a file its path inside the artifact. That is a part of the artifact's content, like a
name in a tar layer. It does not choose a domain, a kind, or a served name, so rule 3.1 holds.

### The tree and its refusals

Each entry passes one function before it enters the tree. It refuses a symbolic link, a hard link, a device, a
pipe, a hidden file, a path with `..`, and a path that starts with `/`. The reasons use the words of
`mcpref-content`, so an operator reads the same message for a folder and for an artifact. (2.4, 2.5)

A refusal has the path that the entry would have if it were served: `./` at the start and an empty name are
dropped, however the layer writes them. So `path` and the folder of a skill find a refused entry as they find a
file, and a skill that lost one is not served. An entry whose path starts with `/` or has `..` is in no
folder. Its refusal keeps that form, `Limits::tree` keeps it for every `path`, and the mapper takes it from
every skill of the mount. (2.4, 2.5, 2.9)

The limits are counted here. The reader also counts the blobs as they are stored, manifests included, and
stops at twice the size limit, so that an index cannot make it read one blob many times. The gzip reader is wrapped in a reader that stops at the size limit, so a small
blob cannot unpack into a large one. (6.2, 6.3)

### The mapper

It takes the tree, the `path`, and the `kind` of a mount, and gives one list of `File` for each kind. (3.2, 3.3)

- With no `kind`, anything at the top that is not `resources`, `prompts`, or `skills` is refused, as
  `mcpref_content::check` does for a folder.
- Each path gets the domain in front: `guide.md` in the domain `handbook` becomes `handbook/guide.md`. The content
  crates then make `content:///handbook/guide.md` and `skill://handbook/review-text/SKILL.md` without a change. (3.4)
- A prompt's name comes from the name of its file. The crate wraps the provider of prompts and serves each one as
  `DOMAIN_NAME`. A domain has no `_`, so the first `_` ends it. (3.4)
- A kind whose feature is not built in is refused, and the error names the kind. That holds for a `kind` that the
  mount names, and for a folder `prompts`, `resources`, or `skills` that a mount without a `kind` holds. (3.9)

Built in task 2.3, as `map(tree, mount, built)`:

- The mapper takes the files that `Limits::tree` gives, which start below `path`. It returns one `Part` for each
  kind, and what it refused, with paths as they are in the artifact.
- A `SKILL.md` at the top of the skills of a mount is refused. With the domain before it, it would make one skill
  of the whole mount, named after the domain.
- `resources.toml` at the top of the resources stays the notes on the other files, as in a content folder (3.2).
  The mapper writes the domain before each path in it, because the files have the domain before theirs. The
  notes give a title, a description, a type, and templates. They cannot change a name, a kind, or a path, so
  rule 3.1 holds.
- A program that has `content-oci` and none of `prompts`, `resources`, and `skills` builds and starts. It refuses
  every mount by rule 3.9, because it can serve no kind. Its option `--content` still serves nothing. The
  template does not refuse this choice, because its check generates a project from each feature alone.

### The provider

One provider holds every domain behind a lock, and implements the traits for resources, prompts, and skills. A
read takes the lock for a short time and copies an `Arc`. This one provider is what makes run-time mounting
possible, because the builder takes its providers once, before the server starts. (7.4, 7.12)

A mount is built completely and then put into the map in one step. A failed mount never touches the map. (7.12)

Built in task 2.4:

- `Domain::load(mount, limits, makers)` reads the files with `Limits::tree`, maps them, and gives the files of
  each kind to its maker. A maker is a function of the joining file that calls the crate of one kind, such as
  `mcpref_resources::Resources::new`. The list of makers is the list of kinds that are built in.
- `Domains` is the one provider. `Domains::add` refuses a domain that is there.
- The joining file adds `Domains` to the builder for each kind that is built in, and only when a mount is named.
- A clash is found by the core, which already refuses a URI or a name that two providers give
  (`check_owners`, `check_names`, and `check_skills` in `crates/mcpref-core/src/server.rs`). The joining file
  builds the server once without the mounts and once with them, and turns a new fault of that kind into the
  start error `content-clash`, which names the URI or the name. For that, the feature is the last entry of
  `FEATURES`, so that every other provider is in the builder. Two mounts cannot clash with each other, because
  the check refuses two mounts of one domain. (3.5, 3.6)

### The fetch

It exists only with the crate's feature `fetch`. (4.1, 4.2)

1. `Mounts::check` reads a source that is not a folder as a registry with a repository. It takes only a plain
   host and plain names in lower case, so that the reference can stand in one argument as it is. The mount
   then has `registry` and no folder, and `Limits::tree` refuses it until it is fetched.
2. `Fetch::allow` compares the host, with its port, with the allowlist `--mount-registry HOST`. The joining
   file asks for every mount before it starts skopeo for any. (4.3)
3. `Fetch::fetch` makes a folder under the folder of `--mount-scratch`, which only this user can read. A guard
   removes it when it goes out of scope, also after a failure. (4.9)
4. `skopeo copy docker://REF@sha256:DIGEST oci:FOLDER/layout` is started with a cleared environment, to which
   only `PATH` and `HOME` are added. Standard input, standard output, and standard error are closed, so nothing
   that skopeo prints can reach the server. The crate keeps the exit status only. (4.4, 4.5, 4.6)
5. The crate looks every 50 milliseconds: past the time limit, or past twice the byte limit of an artifact in
   the folder, it stops the process. (4.8)
6. The fetch gives a mount of the folder, and the layout reader loads it. The digest check of the reader is
   the same, so skopeo is not trusted for it.
7. A program that cannot be started is `OciError::NoSkopeo`, and the server does not start. (4.10)

The options: `--mount-registry`, `--mount-scratch`, `--mount-auth-file`, `--mount-fetch-seconds`,
`--mount-policy`, and `--mount-registries-d`. None of them holds a secret. The crate never passes
`--insecure-policy`, `--debug`, or an option that holds a credential. (4.5, 4.7)

Corrected when built, from the second spike:

- The credential file goes to skopeo as the argument `--authfile FILE`, and not through the environment. Only
  its path is in the arguments.
- `--mount-registries-d` is new. skopeo looks for a cosign signature only when a `registries.d` file says so.
- `--remove-signatures` is always passed: a layout cannot hold the signatures, and skopeo stops without it. It
  does not turn the check off. skopeo checks the policy before it copies.
- A scratch folder with a colon in its path is refused, because skopeo reads `oci:FOLDER:TAG`.
- The server starts whatever `skopeo` the `PATH` of the operator gives. The tests use a stand-in program. One
  test at the release level uses the real skopeo:
  `cargo test -p mcpref-content-oci --features fetch --test fetch_real -- --ignored`. It starts a registry on
  this computer from the image `registry:2`, signs an invented artifact with cosign and a key that it makes,
  and fetches it with a policy for that key, with a policy for another key, and without the `registries.d`
  folder. Only the first fetch may succeed. A missing program fails the test. The registry of the test speaks
  HTTP, so the test puts `--src-tls-verify=false` in front of skopeo. The server never passes that option.
- **Corrected after the review of phase 3.** A mount of a registry with a key first needed `--mount-policy`, and
  the server never used the key: a policy that accepted everything let an unsigned artifact in. The owner
  decided that the server writes the policy from the key. `Fetch::fetch` reads the key before it starts skopeo,
  and writes `policy.json` into the folder of the fetch: the default is `reject`, and the one scope under
  `docker` is the repository of the mount, with `sigstoreSigned`, `keyData`, and `matchRepository`. `keyData`
  holds the key that was checked, so no path can lead to another file later. The policy of the operator goes
  to skopeo only for a mount without a key. Without `--mount-registries-d`, the crate also writes
  `registries.d/default.yaml` with `use-sigstore-attachments: true`, because skopeo finds no cosign signature
  without it. That file only tells skopeo where to look, so it cannot weaken the check. The test `fetch_real`
  shows with the real skopeo that an unsigned artifact and one that another key signed are both refused while
  a policy of the operator accepts everything. `keyData` was confirmed by that test with skopeo 1.25.2, and
  not in the source of containers/image, which is not on the computer of the build.
- **Corrected after the review of phase 3.** skopeo gets a `HOME` that is an empty folder in the folder of
  the fetch, and not that of the operator, where it reads `.config/containers/auth.json`, `.docker/config.json`,
  and settings that the operator did not name. The names of those files are in the program skopeo 1.25.2.
  Their use was not read in the source. The folder of a fetch has the time in its name, so that a folder
  which a killed server left does not stop the next start.
- **At run time.** Task 6.2 lets a client mount from a registry. With the feature `fetch`, `Sources::new`
  takes a registry with a repository as a source, and `Runtime::fetch` gives the run time the same `Fetch` as
  the start has. `Runtime::mount` first compares the source with the run-time sources, then asks
  `Fetch::allow`, so a registry has to be on both lists. The mount carries the key of `--runtime-key`, and
  `Fetch::fetch_until` writes the policy from it. Without a key the policy of the operator holds, and without
  either the request ends with `OciError::NoRuntimePolicy`: skopeo never follows the policy of the computer
  for a client. (7.14, 7.15)
- **One fetch at a time.** A request waits for the lock of `Runtime` and looks every 50 ms. One moment ends
  both the wait and the fetch: the start of the request plus `--mount-fetch-seconds`. A request whose turn did
  not come ends with `OciError::FetchTooSlow` and starts no skopeo. The tool `mount_artifact` has a time limit
  of 360 seconds in a program that fetches, and `fetching::fits` of the joining file stops the server when
  `--mount-fetch-seconds` is not less, when a registry among the sources is off `--mount-registry`, and when
  neither a key nor a policy is given. A call that is given up mounts nothing, because the last check reads
  the cancellation. `OciError::NotFetched` is now only what `Limits::tree` says to a caller that did not
  fetch first. (7.16)

### Signatures

The second [spike](spike-signatures.md) found the formats. The owner decided its questions on 2026-12-31:

| # | Decision |
|---|---|
| D1 | The server reads only the signature with a simple signing payload, under the tag `sha256-<hex>.sig`. It is the only one that skopeo checks |
| D2 | Only a key of ECDSA on the curve P-256, which is what `cosign generate-key-pair` makes |
| D3 | The crate's own check for a local layout, and skopeo's check for a registry |
| D4 | The crate names `aws-lc-rs` and `base64`. No package is new to the lock file. A program with `content-oci` then builds C code |
| D5 | For a layout, the digest and the type in the payload are checked, and the name of the repository is not |

The missing test of the spike (its D6) was run before the code: cosign 3.1.7 signed an invented artifact in a
registry on the computer of the build, `cosign save --dir` wrote a layout, and skopeo 1.25.2 fetched the
artifact with a policy. What the spike read in the source is what the tools do. The saved layout is the fixture
`crates/mcpref-content-oci/tests/fixtures/cosign-3.1.7`, with the public half of a key that was thrown away.

- **Registry.** skopeo checks, by a policy that the crate writes from the key of the mount. (5.3)
- **Layout.** `Limits::tree` checks the signature of a mount with a key before it reads the artifact, so every
  caller of the one way to the files gets the check. `signatures` in the layout reader finds the manifest that
  `index.json` marks with the annotation `kind` and the value `dev.cosignproject.cosign/sigs`, and reads each
  layer that is a payload with its signature. `Key` holds the point of a P-256 key, read from PEM. The check
  verifies the signature over the payload with `aws-lc-rs`, and only then takes the payload apart: its type
  and its digest. One signature that passes is enough, and at most 64 are read. (5.1, 5.2, 5.4)
- A key that cannot be used, and an artifact without a valid signature, are errors of the artifact. The server
  does not start, whatever `--skip-bad-content` says. (5.2)
- `--runtime-key` gives the key of every mount of a client. The refusal of task 4.3 is gone. (7.7)

### The tools for run time

`mount_artifact` and `unmount_artifact` are writing tools in the new crate. They join through the list `TOOLS`
in `features.rs`, and only when the option is given. (7.1)

- The core gives them the audit record, the time limit, and the write scope. (7.8, 7.10)
- `Feature::check` refuses the option on a shared transport, and over HTTP without authorization. (7.9)
  `--single-instance` is the operator's word that HTTP is not shared. (7.13)
- After a change the provider reports `Change::Resources` and `Change::Prompts`. (7.11)
- A client learns of a new or a removed skill from `notifications/resources/list_changed`, and then reads
  `skills/list` again. Task 4.1 settled this: the protocol library has no notice for the list of skills, and
  each skill is also a resource. The core's `Change` needs no new entry.
- A mount made at run time is marked so, and only such a mount can be removed. (7.6)

Built in task 4.2:

- The options are `--allow-runtime-mounts` and `--runtime-source PREFIX`. `Feature::check` of the joining file
  refuses the switch with the start error `runtime-mounts-refused` when no source is allowed, when a source
  names nothing or has `..`, when the tools that write are off, and when the transport is shared. (7.2, 7.9)
- `Sources` is the allowlist. `Sources::allow` compares the source of a request with each allowed source as
  text, name by name, before anything of the request is read. It refuses a source with `..`. (7.3)
- **HTTP.** `Transport::is_shared` of the transport `http` is always true, because the program cannot know
  whether it is the only copy. Task 4.2 therefore refused the switch over HTTP. Task 6.1 lets the operator say
  it, as [ADR-016](../../adr/ADR-016-run-time-mounting-over-http-for-a-server-with-one-copy.md) decides. The function `shared` of
  the joining file refuses the switch on a shared transport without `--single-instance`, and with it when no
  `--issuer` is given. It reads the issuers with `ArgMatches::try_contains_id`, so a program without the feature
  `auth` has no way to allow HTTP. Neither the core nor the HTTP crate changed. The variable is
  `MCPREF_SINGLE_INSTANCE`, through `App::variable`. (7.9, 7.13)
- **The write scope.** The HTTP transport asks the token for the scope of tools that write for every tool that
  is not marked as one that only reads, before the tool runs. The two tools are not marked so. The test
  `runtime_http` sends a call of each with a token without that scope, and gets status 403 and no audit record
  of the tool. (7.8)
- The variable of the switch is `MCPREF_ALLOW_RUNTIME_MOUNTS`, as ADR-013 says. Its name comes from
  `App::variable`, so a project reads it under its own name. It takes a yes or a no, and any other word stops
  the server, so that a mistake never turns the switch on. (7.1)
- The switch needs `--allow-writes` and `--audit-file`, because the two tools are tools that write, and the
  core turns such tools off without an audit log. (7.10)

Built in task 4.4:

- `Domains::reporting` makes domains that hold a `Changes` of the core, and the joining file uses it only with
  the switch. So a server without the switch still tells its clients that its lists never change.
  `Domains::admit` and `Domains::remove` report after the change: `Change::Prompts` when the domain has
  prompts, and `Change::Resources` when it has resources or skills. (7.11)
- The audit records come from the `Registry` of the tools, with the outcome `ok` or `error`. (7.10)

Corrected after the review of phase 4:

- **A backslash.** `Sources` took a backslash as a separator on every system. Elsewhere than on Windows it is
  a part of a name, so `/srv/packs\x` passed an allowlist of `/srv/packs`. It separates names on Windows
  only now. A `..` between backslashes is still refused everywhere. (7.3)
- **Values that could never work.** `Sources::new` refuses a source that is not a full path and does not
  start with `./`, which no request could ever be under, and a registry is such a source. `Feature::check`
  reads the file of `--runtime-key` at the start. Both stop the server with `runtime-mounts-refused`, where
  before every later mount failed. (7.2, 7.7)
- **Memory.** The limit `--max-calls` of the tools bounds the calls that run at once, at 32 unless the
  operator changes it. That is not a bound on memory: a call that is given up leaves its place, and the
  thread that reads its artifact goes on. So `Runtime::mount` holds a lock from the read to the admission.
  One artifact of up to `--max-mount-bytes` is in memory beside those that are served, however many calls
  there are. (6.3)
- **The digest in the audit record of an unmount.** The record is written before the change, so it cannot
  hold what `unmount` returns. `Runtime::named` gives the digest for the record and keeps it in the request,
  and `Runtime::unmount` then removes the domain only while it holds that artifact. A request whose domain
  changed in between is refused with `OciError::DomainChanged`, and its record has the outcome `error`.
  (7.10)

Built in task 4.3:

- `Runtime` in `mcpref-content-oci` holds the rules. `Runtime::mount` checks in this order, and reads nothing
  of the artifact before the fourth step: the allowlist; the signature; the rules of `Mounts::check`; the name
  of the domain and the count of mounts; `Domain::load`, and so `Limits::tree`; the files that cannot be served;
  the last check of the caller; and then `Domains::admit`, which tests the name and the count again in the one
  step that adds the domain. So a refused request changes nothing. (7.4, 7.5, 7.12)
- **The signature.** `--runtime-key FILE` says that the operator requires a signature. Until task 3.2 no code
  could check one, and `Runtime::mount` refused every request. Now the key goes into the mount, and
  `Limits::tree` checks the signature. A registry as the source is refused by `Mounts::check`, as at the
  start. (7.7)
- A request has no key. `MountRequest` refuses a field that it does not know. (7.7)
- A domain of a request is marked, and `Domains::remove` removes only such a domain. (7.6)
- The two tools are in the joining file `features/content_oci.rs`, and not in the crate, so the crate does not
  need `mcpref-tools`: the template removes a crate whose dependency is gone. The requests and their JSON
  Schema are in the crate, which now names `schemars`, a package of the workspace.
- The tools join the server through the `Registry` of the `tools` feature, as every tool that writes. So the
  core keeps them off without `--allow-writes`, asks for the write scope, and writes the audit records. (7.8,
  7.10) The `tools` feature comes before `content-oci` in the list of features, so the tools find the
  `Runtime` in a place that the joining file fills before the first request. The joining file of `tools` has
  two marked lines for this.
- A name that another source gives: the tool builds the server as it was before the domains, with the new
  domain alone, and the core names what is there twice. This is the check of the start. (2.9)
- The audit target of a call is the domain and the digest, and never the source, which can name a folder of
  the operator. A domain that is not a valid name is not written.
- **Left open: a refusal for wrong arguments.** A request with a field that is not known, or without a source,
  is refused by the core before the tool runs. Such a call has no audit record, as for every tool: the log
  shows it as `refused`. Rule 7.10 holds for every refusal that the rules of mounting make.
- **Left open: the count of files and bytes.** The limits on files and bytes hold for each artifact, as at the
  start. Nothing limits the sum over all mounts but `--max-mounts`.

## Data models

| Type | Fields | Notes |
|---|---|---|
| `Written` | `type`, `source`, `domain`, `path`, `kind`, `key`, each a text or nothing | What the operator wrote, before the check |
| `Mount` | `folder`, `digest`, `domain`, `path`, `kind` | A mount after the check. A key and a registry source join it in phase 3. Until then the check refuses both, and names the missing feature for 4.2 |
| `Digest` | 32 bytes | Only `sha256`. Another algorithm is refused |
| `Tree` | A sorted map from path to bytes | Built once for each artifact |
| `Domain` | The digest, what serves each kind, and the count of files of each kind | One entry of the provider's map, under its name. Phase 4 adds whether it came at run time |
| `Refused` of `mcpref-content` | The path in the artifact, and the reason | Becomes `BadFile` in the start error, with the domain |

Nothing is stored on disk, apart from the temporary layout of a fetch.

## Error handling

| Fault | When | What happens |
|---|---|---|
| A mount that cannot be parsed, or breaks a rule | Start-up | The server stops and names every faulty mount (1.6) |
| A wrong digest, a broken manifest, or a missing signature | Start-up | The server stops. `--skip-bad-content` does not help (2.10, 5.2) |
| A file that cannot be served | Start-up | The server stops and names each file, or goes on without it under `--skip-bad-content` (2.9) |
| A clash of a name or a URI | Start-up | The server stops and names it (3.5, 3.6) |
| skopeo is missing, fails, or is too slow | Start-up | The server stops. The error holds the exit status and no output (4.6, 4.8, 4.10) |
| Any of these in a request | Run time | The tool returns an error, the audit record holds the result, and nothing changes (7.10, 7.12) |

Each error has a stable type in the form of the other start errors, and a row in the reference page of
errors. (6.6)

Built in tasks 2.1 to 2.5, the types are these:

| Type | Exit code | Faults |
|---|---|---|
| `mount-invalid` | 2 | What the operator wrote: 1.5, 1.6, 3.5, 3.7, 3.8, 3.9, 4.2, 6.1 |
| `artifact-invalid` | 4 | The layout, the manifest, a digest, or a limit: 2.3, 2.10, 6.2, 6.3 |
| `content-invalid` | 4 | Content that cannot be served: 2.9. It is the type of the content folder, and one start names the files of both |
| `content-clash` | 2 | A URI or a name that another source gives: 3.6 |

The load event is `mount_loaded`, with the fields `domain`, `digest`, `prompts`, `resources`, and `skills`. An
`Event` of the core takes only texts that are fixed in the program, so it has no place for a domain or a digest.
The joining file writes this one event itself, to the target that the core's log reads. That log keeps only
texts and numbers of an event and drops free text, so the rule holds without a change to the core. The other
signals of the core, such as metrics, do not get this event. (6.4, 6.5)

## Testing strategy

Every fixture is invented. A small builder in the tests writes layouts into a temporary folder, so no binary
file is in the repository.

| Rule | Test that fails without it |
|---|---|
| Every blob is hashed (2.2, 2.3) | A layer with changed data under its old digest |
| Links and special files (2.4) | One layout for each: symbolic link, hard link, device, pipe, hidden file |
| Paths (2.5) | Entries named `../x` and `/x` |
| The size limit while unpacking (6.3) | A small gzip layer that unpacks past the limit |
| The mapping comes from the operator (3.1) | An artifact with annotations that name another domain and kind |
| One result for three forms (1.4) | The same mounts as argument, variable, and file |
| Clashes (3.5, 3.6) | Two mounts of one domain, and a mount that repeats a URI of the folder option |
| No output of skopeo in the log (4.6) | A stand-in program that prints a marked secret and fails |
| The policy stays on (4.7) | The arguments that the stand-in program receives |
| The temporary layout is removed (4.9) | A fetch that fails halfway |
| Run-time refusals (7.1 to 7.9) | One test for each |
| A failed request changes nothing (7.12) | The lists before and after a refused mount |

Tests that need the real skopeo and a local registry run in `just gate`, not in `just check`. The safety tests of
`mcpref-testkit` cover the two tools, as they cover every tool.

## Settled when built

| Point | Task | What to find out |
|---|---|---|
| The tar and gzip crates | 1.3 | Which pure-Rust crates pass `cargo deny` and the lints |
| A skill under a domain | 2.3 | Settled: `rmcp` accepts `skill://DOMAIN/NAME/SKILL.md` when the name in the header is `NAME`. See the table of what was checked |
| Two skills with one name in two domains | 2.3 | Settled: `skills/list` may hold both, because `rmcp` compares URIs and not names |
| How a clash is found | 2.4 | Settled: the core reports it when the server is built, as a fault of the program. The joining file asks the core early, and reports a clash that a mount causes as the operator's fault |
| `--skip-bad-content` | 2.5 | Settled: the joining file reads the flag from the matches, by the name that the content feature gave it. It also replaces the option in the command, so that the option asks for `--content`, `--mount`, or `--mounts`, and no longer for `--content` alone. The file of the content feature does not change |
| The cosign format | 3.1 | What the current cosign writes into a layout, and what skopeo needs in `registries.d` |
| A change of the list of skills | 4.1 | Settled: `Change::Resources` is enough, and the core does not change. `rmcp` =3.17.1 has no notice and no subscription for the list of skills, so a new entry in `Change` would have nothing to send. Every skill is also a resource, so the list of resources changes whenever the list of skills does. A client that hears `notifications/resources/list_changed` reads `skills/list` again. See the table of what was checked |
| The base of the second image | 3.5 | Settled by the owner: the official image `quay.io/skopeo/stable`, pinned by its digest, in `fetch.Dockerfile`. It holds skopeo 1.25.1 on Fedora. The server checks the cosign signature of each mount with a key when it starts (tasks 3.2 and 3.3, requirements 5.1 and 5.3). No check builds the image |

## Risks

| Risk | Answer |
|---|---|
| The reader is new code that parses input from outside | Every check has a test that fails without it, and task 1.4 adds tests with random input |
| A model is led to mount hostile content | The switch is off by default, and the allowlist and the key limit what can be loaded (ADR-013) |
| skopeo leaks a credential in its output | The output is never kept, and a test proves it |
| The format of cosign signatures changes | The second spike pins the format, and a test with a real signature runs in `just gate` |
| The work on immutable template crates changes how a feature joins | Both run in parallel. The joining file and the two lines in `features.rs` are the only shared places |
| All content is in memory | The limits of 6.1 and 6.2 |

## Decision log

| # | Decision | Source |
|---|---|---|
| O1 | Read in user space, with no mount | Owner, 2026-12-31 |
| O2 | A local layout, and a registry through skopeo | Owner, 2026-12-31 |
| O3 | Each artifact is its own plugin domain | Owner, 2026-12-31 |
| O4 | Mounting at run time is in scope | Owner, 2026-12-31 |
| O5 | `clap`'s `env` feature is turned on | Owner, 2026-12-31 |
| O6 | The crate's own reader, with cosign, and no `composefs-oci` | Owner, 2026-12-31, after the spike |
| O7 | One provider holds every domain | This design, from the builder's interface |
| O8 | The domain goes in front of the path, so that the content crates need no change | This design, from requirement 8.3 |
| O9 | A prompt is named `DOMAIN_NAME` | This design, from `is_name` |

The owner accepted O7 to O9 with this design on 2026-12-31.
