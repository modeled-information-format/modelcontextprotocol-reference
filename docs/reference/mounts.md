---
id: a6b43b9c-bf0a-4893-babe-72cb3af1ed6d
type: semantic
created: '2026-12-31T19:00:00Z'
modified: '2027-01-01T06:10:00Z'
namespace: reference/mcp-server
diataxis_type: reference
title: "Mounts"
description: "Every key of a mount, its three forms, its defaults, and its limits."
tags:
  - reference
  - mcp
  - mounts
  - oci
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-31T19:00:00Z'
  recordedAt: '2026-12-31T19:00:00Z'
relationships:
  - type: relates-to
    target: /how-to/serve-a-local-layout.md
  - type: relates-to
    target: /how-to/serve-from-a-registry.md
  - type: relates-to
    target: /how-to/mount-content.md
  - type: relates-to
    target: /reference/errors.md
  - type: relates-to
    target: /reference/logs.md
  - type: relates-to
    target: /reference/command-line.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "Mounts"
  entity_type: reference-document
---

# Mounts

A mount names one OCI artifact in a layout folder, and says what the server serves from it. The server reads its
mounts once, when it starts. The feature `content-oci` adds them.

Guide: [Serve a local layout](../how-to/serve-a-local-layout.md).

<!-- only: content-oci-fetch -->
Guide for a registry: [Serve an artifact from a registry](../how-to/serve-from-a-registry.md).
<!-- end: content-oci-fetch -->

## Synopsis

```text
mcpref TRANSPORT --mount type=oci,source=FOLDER@sha256:DIGEST,domain=DOMAIN[,path=PATH][,kind=KIND]
mcpref TRANSPORT --mounts FILE
```

## Keys

| Key | Required | Default | Rules | Meaning |
|---|---|---|---|---|
| `type` | Yes | None | `oci` | The type of the source |
| `source` | Yes | None | A folder or a [registry](#a-registry-as-the-source), then `@sha256:`, then 64 hexadecimal digits in lower case. A folder is a full path, or starts with `./` or `../` | Where the artifact is, and the digest of its manifest |
| `domain` | Yes | None | 1 to 63 lower-case letters, digits, and hyphens. No other mount has the same one | The name that every URI and every name from this mount carries |
| `path` | No | The top of the artifact | No `..`. The artifact holds something below it | A folder inside the artifact. Only what is below it is served |
| `kind` | No | None | `prompts`, `resources`, or `skills`. The feature of that name is built in | What everything below `path` is |
| `key` | No | None | The path of a PEM file with a public key: ECDSA on the curve P-256 | The key that a [signature](#signatures) of the artifact must match. Without it, no signature is asked for |

## A registry as the source

A program that is built with the Cargo feature `content-oci-fetch` fetches an artifact from a registry when the
server starts. Without the feature, a source that is not a folder is refused, and the error names the feature.

The source is the host of the registry and the repository, in lower case, such as
`registry.example/team/pack@sha256:…`. The host has a dot or a port, or is `localhost`. A tag is refused: only
the digest names the artifact.

The server starts the program `skopeo` that the `PATH` gives, once for each such mount:
`skopeo copy docker://SOURCE oci:FOLDER`. It then reads the folder as any layout, with every check, and removes
it.

| Option | Default | Meaning |
|---|---|---|
| `--mount-registry HOST` | None | Allow a fetch from this registry: the host, with its port if it has one. Give it once for each registry. A mount of another registry stops the server with [`mount-invalid`](errors.md#mount-invalid), before skopeo starts |
| `--mount-scratch FOLDER` | The folder for temporary files of the system | Where the folder of each fetch is made. Its path has no colon. Only the user of the server can read the folder of a fetch, and the server removes it, also after a failure. A server that is killed during a fetch leaves the folder, whose name starts with `fetch-`. It does not stop a later start. Remove it yourself |
| `--mount-auth-file FILE` | None | The file of registry credentials that skopeo reads. The server passes the path and never reads the file |
| `--mount-policy FILE` | The policy of the system | The signature policy that skopeo applies to a mount without a `key`. The server never turns the policy off. A mount with a `key` does not use this file |
| `--mount-registries-d FOLDER` | The folder of the system. For a mount with a `key`, a folder that the server writes | The `registries.d` folder that tells skopeo where signatures are |
| `--mount-fetch-seconds SECONDS` | 300 | Stop a fetch that takes longer |

The options have no variable, and none of them holds a secret.

What the server does for safety:

- skopeo gets an environment with only `PATH` and `HOME`, and no standard input. `HOME` is an empty folder in the
  folder of the fetch. So skopeo reads no credentials and no settings from the home folder of the operator: give
  the credentials with `--mount-auth-file`.
- The server keeps nothing that skopeo prints: not in the log, not in an error, and not in an answer. An error
  gives the exit status only.
- A fetch that writes more than twice `--max-mount-bytes` is stopped.
- The bytes that skopeo wrote are checked against the digest of the mount, as for every layout.

For a mount of a registry with a `key`, skopeo checks the signature, by a policy that the server writes:

- The server reads the key file before it starts skopeo. A file that is missing, or that holds no key of the
  [kind that is checked](#signatures), stops the server with [`artifact-invalid`](errors.md#artifact-invalid).
- The policy refuses everything but the repository of the mount, and accepts that only with a cosign signature
  under the key. It holds the key itself, and not the path of its file.
- The policy is in the folder of the fetch. `--mount-policy` is not used for such a mount, so no policy of the
  operator can accept what the key did not sign.
- Without `--mount-registries-d`, the server also writes the file that tells skopeo to look for the signature
  beside the artifact, where cosign puts it.

The rules of the format and of the key are those of [Signatures](#signatures). skopeo also checks that the
signature names the repository of the mount.

A client cannot mount from a registry at run time.

## Forms

| Form | Where | Syntax | Rules |
|---|---|---|---|
| Argument | `--mount MOUNT` | `key=value` pairs with `,` between them | Can be repeated. A value holds no `,` |
| Variable | `MCPREF_MOUNT` | The syntax of the argument, with `;` between mounts | Read only when `--mount` is absent. A value holds no `,` and no `;` |
| File | `--mounts FILE`, or `MCPREF_MOUNTS_FILE` | TOML with one `[[mount]]` table for each mount. Each key is a text | The option wins over the variable. Any other name in the file is refused |

The mounts of the file are added to those of the argument or of the variable. The help names both variables, and
does not show their values.

A message about a mount names it by number, counted from 1: first the mounts of the argument or of the variable,
then those of the file.

## What a mount serves

Without a `kind`, the folder at `path` holds only the folders `prompts`, `resources`, and `skills`. Each one
holds what [the same folder of the content folder](../how-to/mount-content.md#prepare-the-folder) holds. With a
`kind`, everything below `path` is content of that kind.

| Kind | File below the folder of the kind | Served as |
|---|---|---|
| `resources` | `guides/start.md` | The resource `content:///DOMAIN/guides/start.md` |
| `resources` | `resources.toml` | Titles, descriptions, types, and templates for the other files. Its paths do not hold the domain |
| `prompts` | `summarize.md` | The prompt `DOMAIN_summarize` |
| `skills` | `review-text/SKILL.md` | The skill `skill://DOMAIN/review-text/SKILL.md`, with the name `review-text` |
| `skills` | `review-text/references/style.md` | The resource `skill://DOMAIN/review-text/references/style.md` |
| `skills` | `SKILL.md` | Refused: a skill needs a folder of its own |

Annotations of the artifact are not read.

## Limits

| Limit | Default | Option |
|---|---|---|
| Mounts | 16 | `--max-mounts COUNT` |
| Files in one artifact | 10,000 | `--max-mount-files COUNT` |
| Bytes in one artifact, after it is unpacked | 67,108,864 (64 MiB) | `--max-mount-bytes BYTES` |

The limits have no variable.

## Signatures

A mount with a `key` is served only when its layout holds a cosign signature of the artifact that the key made.
For a registry, [skopeo checks the signature](#a-registry-as-the-source).

| What | Rule |
|---|---|
| The format | The signature with a simple signing payload, as `cosign save` writes it into a layout. The bundle format, which cosign 3 writes by default, is not read |
| How to sign | `cosign sign --key cosign.key --new-bundle-format=false --use-signing-config=false`, and then `cosign save --dir FOLDER` |
| The key | The public key that `cosign generate-key-pair` writes: a file that starts with `-----BEGIN PUBLIC KEY-----` and holds an ECDSA key on the curve P-256. Any other key is refused |
| What is checked | The signature over the payload, the type `cosign container image signature` in the payload, and that the digest in the payload is the digest of the mount |
| What is not checked | The name of the repository in the payload, because a layout has none. Certificates and a transparency log are not read |
| Several signatures | One that passes is enough. A layout with more than 64 signatures is refused |

The check comes before the artifact is read. A mount without a valid signature stops the server with
[`artifact-invalid`](errors.md#artifact-invalid), and `--skip-bad-content` does not change that.

## Errors and events

| Fault | Error | `--skip-bad-content` |
|---|---|---|
| A mount breaks a rule of this page, or names a registry that is not allowed | [`mount-invalid`](errors.md#mount-invalid) | Does not help |
| The layout, the manifest, or a digest is wrong, or a limit is passed | [`artifact-invalid`](errors.md#artifact-invalid) | Does not help |
| The mount has a `key`, and the key cannot be used or the artifact has no valid signature | [`artifact-invalid`](errors.md#artifact-invalid) | Does not help |
| skopeo cannot be started, fails, takes too long, or writes too much | [`artifact-invalid`](errors.md#artifact-invalid) | Does not help |
| A file cannot be served | [`content-invalid`](errors.md#content-invalid) | The server starts without the file |
| Another source gives the same URI or name | [`content-clash`](errors.md#content-clash) | Does not help |

The error names a file that cannot be served by the path that it would have if it were served. A layer that
writes `./skills/review-text/notes.md` or `skills//review-text/notes.md` names `skills/review-text/notes.md`.
A skill that lost a file is not served.

A file whose path starts with `/` or has `..` in it is in no folder of the artifact. The error names it as the
artifact writes it, for every mount of that artifact, whatever its `path`. With `--skip-bad-content`, no skill
of such a mount is served.

Each mount that is loaded writes the event [`mount_loaded`](logs.md#events-of-the-log) to the log.

The other options are on the page of the [command line](command-line.md).

## Mounting at run time

A client can add and remove a mount while the server runs, when the operator turns that on. It is off by
default.

| Option | Default | Rules | Meaning |
|---|---|---|---|
| `--allow-runtime-mounts`, or `MCPREF_ALLOW_RUNTIME_MOUNTS` | Off | Needs `--runtime-source` and `--allow-writes`. With the transport `http`, also `--single-instance` and `--issuer` | Let a client mount and unmount artifacts while the server runs |
| `--single-instance`, or `MCPREF_SINGLE_INSTANCE` | Off | None | State that one copy of the program serves the clients |
| `--runtime-source PREFIX` | None | Needs `--allow-runtime-mounts`. Give it once for each source. A full path, or a path that starts with `./`, without `..`. With `content-oci-fetch`, also a registry with a repository | A folder that holds layouts. A client may mount a layout that is this folder or is below it |
| `--runtime-key FILE` | None | Needs `--allow-runtime-mounts`. A [key that is checked](#signatures), which the server reads at the start | Require a [signature](#signatures) under this public key on every artifact that a client mounts |

Each variable takes a yes or a no: `true`, `yes`, `on`, or `1`, and `false`, `no`, `off`, or `0`. Any other
word, and an empty value, stops the server with the error `usage-invalid`. The other two options have no
variable.
<!-- only: template -->
In a generated project, each variable starts with the project's name in upper case in place of `MCPREF`.
<!-- end: template -->

The server compares the source of a request with each `PREFIX` as text, name by name. `/srv/packs` allows
`/srv/packs/review` and does not allow `/srv/packs-old/review`. A source with `..` in it is refused. The server
follows no link when it compares, so do not put a link to another folder below a `PREFIX`.

A `PREFIX` that names nothing, such as `/`, or that has `..` in it is refused, because it would allow every
source. The server then does not start, with the error
[`runtime-mounts-refused`](errors.md#runtime-mounts-refused).

### Over HTTP

A mount at run time lives in one copy of the program only. Over `http`, several copies can serve one client,
and the program cannot see whether they do. So over `http` the switch needs two more things, and without either
the server does not start, with the error [`runtime-mounts-refused`](errors.md#runtime-mounts-refused):

- `--single-instance`. It states that one copy of the program serves the clients. The server cannot check the
  statement. If two copies run with it, a client sees a mount in one request and not in the next.
- `--issuer`, which turns authorization on. `--allow-no-authorization` does not stand in for it.

A caller then needs a token with the scope of `--write-scope` for `mount_artifact` and `unmount_artifact`. The
server answers a call without it with status 403, and the tool does not run. Over `stdio`, `--single-instance`
changes nothing.

<!-- only: content-oci-fetch -->
### From a registry at run time

In a program with the feature `content-oci-fetch`, a `PREFIX` can be a registry with a repository in lower
case, such as `registry.example/team`. A client may then mount `registry.example/team/pack@sha256:…`, and any
repository below the prefix. A host alone is refused, because it would allow every repository of the registry.

The server fetches for a client as it does [at the start](#a-registry-as-the-source), with the same options,
the same limits, and the same folder of `--mount-scratch`. These rules are added:

| Rule | What happens otherwise |
|---|---|
| The registry of the prefix is also given with `--mount-registry` | The server does not start |
| `--runtime-key` or `--mount-policy` is given | The server does not start |
| `--mount-fetch-seconds` is less than 360 | The server does not start |
| The source of a request is under a `PREFIX` | The request is refused, and skopeo is not started |

With `--runtime-key`, the server writes the signature policy of each fetch from that key, so a client can
fetch only what the key signed. It does not use `--mount-policy` then. Without `--runtime-key`, skopeo follows
the file of `--mount-policy`. The server never lets skopeo follow the policy of the computer for a client.

One fetch runs at a time. A request waits for its turn. Its wait and its fetch together take
`--mount-fetch-seconds` at most, and then the request is refused. A call of `mount_artifact` may take 360
seconds in such a program, and 30 seconds in a program without the feature. The server removes the folder of
the fetch after the request, also when it failed.
<!-- end: content-oci-fetch -->

### The tools

With the switch, the server lists two tools. Without it, it lists neither, and a call of one is a call of a
tool that does not exist. Both are tools that write: each call gets two records in the audit log.

| Tool | Arguments | Does |
|---|---|---|
| `mount_artifact` | `source`, `domain`, and optionally `path` and `kind`, with the rules of a [mount](#keys) | Adds the prompts, resources, and skills of the artifact under a new domain |
| `unmount_artifact` | `domain` | Removes a domain that `mount_artifact` added |

A request has no `key`. Only the operator names a key, with `--runtime-key`.

<!-- only: tools -->
In the [audit log](logs.md#the-audit-log), the `target` of a call is `domain`, the name of the domain, and the
digest of the artifact, such as `domain handbook sha256:…`. The source is never there. A name that a domain
cannot have is written as `(no valid name)`, and a digest that cannot be read as `(no digest)`. A request that
the server refuses has the outcome `error`.
<!-- end: tools -->

With the switch, the server tells its clients that the lists of resources and of prompts can change. A client
with a subscription gets `notifications/resources/list_changed` when a mount or an unmount changed the
resources or the skills, and `notifications/prompts/list_changed` when it changed the prompts. MCP has no
notification for the list of skills, so a client reads that list again when the resources changed. A request
that is refused sends none.

A mount of a client passes every check that a mount of the start passes: the digest in the source, the digest
of every file, the limits, and the rules for content. It is lost when the server stops.

The server reads one artifact at a time for its clients. Another `mount_artifact` call waits for its turn. So
the calls hold at most one artifact of up to `--max-mount-bytes` in memory beside the artifacts that are served.

On Windows, a backslash separates the names of a source as a slash does. On other systems it is a part of a
name.

The server refuses a request, and then serves exactly what it served before, in each of these cases. The
result of the call has `isError` and says which case it is.

| Case | Tool |
|---|---|
| The source is not under a `--runtime-source` | `mount_artifact` |
| The operator gave `--runtime-key`, and the artifact has no valid signature under that key | `mount_artifact` |
| The source, the domain, the path, or the kind breaks a rule of a mount | `mount_artifact` |
| The source is a registry | `mount_artifact` |
| There is a domain with this name already | `mount_artifact` |
| There would be more mounts than `--max-mounts` | `mount_artifact` |
| The artifact cannot be read, or breaks a limit | `mount_artifact` |
| A file of the artifact cannot be served, and the operator did not give `--skip-bad-content` | `mount_artifact` |
| A resource, a prompt, or a skill of the artifact has a URI or a name that another source of the server gives | `mount_artifact` |
| There is no domain with this name | `unmount_artifact` |
| Another request put another artifact under this name after the call was recorded in the audit log | `unmount_artifact` |
| The operator gave the domain when the server started | `unmount_artifact` |

## In Rust

The crate `mcpref-content-oci` gives the checked files of a mount to any other crate.

| Item | Signature | Result |
|---|---|---|
| `Mounts::check` | `fn check(self, limits: &Limits) -> Result<Vec<Mount>, Vec<OciError>>` | The mounts that follow the rules of this page, or every fault |
| `Limits::tree` | `fn tree(&self, mount: &Mount) -> Result<Tree, OciError>` | The files below `path`, each checked against its digest, within the limits. The mapping to a URI or a name is not applied |
| `Sources::new` | `fn new(written: &[String]) -> Result<Sources, OciError>` | The sources that the operator allows for run time, or why one cannot be allowed |
| `Sources::allow` | `fn allow(&self, source: &str) -> Result<(), OciError>` | Whether the source of a request is under an allowed one |
| `Runtime::new` | `const fn new(domains: Arc<Domains>, limits: Limits, makers: &'static [(Kind, Make)], sources: Sources) -> Runtime` | What mounts and unmounts while the server runs |
| `Runtime::mount` | `fn mount(&self, request: &MountRequest, check: &dyn Fn(&Arc<Domains>) -> Result<(), OciError>) -> Result<Mounted, OciError>` | Mounts what a request names, after every check. `check` gets the new domain alone and can still refuse it |
| `Runtime::unmount` | `fn unmount(&self, request: &UnmountRequest) -> Result<Digest, OciError>` | Removes a domain that a request added |

## Examples

One artifact with the folders of a content folder:

```text
--mount type=oci,source=/layouts/handbook@sha256:9b6bc28c0374d81610cdc3931160920d5d59c1288280b665ba135dfa39592826,domain=handbook
```

A folder of documents as resources, in a file:

```toml
[[mount]]
type = "oci"
source = "/layouts/manuals@sha256:9b6bc28c0374d81610cdc3931160920d5d59c1288280b665ba135dfa39592826"
domain = "manuals"
path = "docs"
kind = "resources"
```
