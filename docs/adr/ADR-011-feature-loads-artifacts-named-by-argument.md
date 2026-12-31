---
title: "An optional feature loads OCI artifacts named by argument"
description: "The optional feature content-oci reads OCI layouts with its own code, and lets skopeo fetch from a registry. The default build keeps ADR-009 as it is."
type: adr
category: architecture
tags:
  - content
  - security
  - oci
status: accepted
created: 2026-12-31
updated: 2026-12-31
author: project owner
project: modelcontextprotocol-reference
technologies:
  - oci
  - skopeo
  - cosign
related:
  - ADR-009-platform-mounts-content.md
  - ADR-010-stop-on-bad-content.md
  - ADR-012-operator-maps-artifact-content.md
  - ADR-013-clients-mount-artifacts-at-run-time.md
---

# ADR-011: An optional feature loads OCI artifacts named by argument

## Status

Accepted. It amends [ADR-009](ADR-009-platform-mounts-content.md) for one optional feature only. ADR-009 stays in
force for the default build.

## Context

### Background and Problem Statement

ADR-009 lets the platform mount content as a folder. That needs Kubernetes 1.31 or later, or a Docker Engine that
can mount images. An operator on another platform cannot ship signed, versioned content apart from the server.

The owner wants an operator to name OCI artifacts when the server starts, in the style of a Docker volume, and to
have them served as resources, prompts, and skills. A [spike](../specs/content-oci/spike.md) tested the crate
`composefs-oci` for this.

### Current Limitations

1. The server reads only a folder. It cannot read an OCI layout or a registry.
2. ADR-009 forbids registry credentials and code that unpacks archives in the server.
3. The spike showed that `composefs-oci` 0.10.1 needs OpenSSL, which `deny.toml` bans. It builds only on Linux. It
   does not check a layer against its digest on import, and it cannot fetch a content image that has no `/usr`.

## Decision Drivers

### Primary Decision Drivers

1. **Safe content.** THE feature SHALL serve only bytes that match the digest the operator named.
2. **No secrets in the server.** THE server SHALL hold no registry credential in its options, its environment, or
   its log.
3. **The default build does not change.** WHEN the feature is off, THE program SHALL contain no code that reads
   archives and no code that starts another program.
4. **Passes the gates.** THE feature SHALL need no exception in `deny.toml`.

### Secondary Decision Drivers

1. **Builds where the template builds.** Linux, macOS, and Windows, at least for a local source.
2. **Little to maintain.** Few new dependencies, and none whose interface changes every month.
3. **Signed content.** An operator can require a cosign signature.

## Considered Options

### Option 1: The crate's own reader, and skopeo by itself for a registry (chosen)

**Description**: A new crate, `mcpref-content-oci`, reads `index.json`, the manifest, and the blobs of an OCI layout
with its own code. For a registry, it starts `skopeo copy` to bring the artifact into a temporary layout, and then
reads that layout the same way.

**Advantages**:

- The crate owns every check, and each check has a test.
- A local source runs in the `scratch` image on every platform and writes nothing.
- No OpenSSL, and no exception in `deny.toml`.

**Disadvantages**:

- The crate holds code that reads tar archives from outside.
- A server that fetches needs skopeo, a network, and a folder to write to.

**Risk Assessment**:

- **Technical Risk**: Medium. The reader is new code that handles input from outside.
- **Schedule Risk**: Medium.
- **Ecosystem Risk**: Low. The OCI layout is a stable format.

### Option 2: composefs-oci for local layouts, and skopeo by itself for a registry

**Description**: The crate imports each layout with `composefs-oci`, and adds the digest check and the refusal of
links itself.

**Advantages**:

- Less code to parse the layout.

**Disadvantages**:

- It needs four exceptions: OpenSSL allowed, Linux only, a container that is not `scratch`, and a folder to write
  to, even for a local source.
- The crate must still add the digest check and refuse links, so the safety work is not saved.
- The feature would use none of what `composefs` is made for: kernel mounts, fs-verity, and shared storage.

**Disqualifying Factor**: `deny.toml` bans `openssl`, and the feature would exist only on Linux.

**Risk Assessment**:

- **Technical Risk**: High. 212 packages, and an interface that may change with each release.
- **Schedule Risk**: Medium.
- **Ecosystem Risk**: High.

### Option 3: A registry client in Rust inside the server

**Description**: The crate speaks the registry protocol itself, with an HTTP client, and needs no skopeo.

**Advantages**:

- One program, and a `scratch` image also for a remote source.

**Disadvantages**:

- The server would hold registry credentials, and would need code for sign-in, for redirects, and for signatures.

**Disqualifying Factor**: It breaks driver 2.

**Risk Assessment**:

- **Technical Risk**: High.
- **Schedule Risk**: High.
- **Ecosystem Risk**: Medium.

### Option 4: Change nothing

**Description**: ADR-009 stays as it is for every build.

**Advantages**:

- Nothing new to attack or to maintain.

**Disadvantages**:

- An operator whose platform cannot mount an image has no way to ship content apart from the server.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

## Decision

Option 1. The owner chose it on 2026-12-31, with cosign.

### Where the code lives

- A new crate, `mcpref-content-oci`, and a Cargo feature of the server, `content-oci`. Both are off by default.
- Fetching is a second Cargo feature, `content-oci-fetch`, which needs `content-oci`. Only this part starts
  another program.
- The crate does not use `composefs-oci`.

### Every source

- A source names its artifact by digest: `REF@sha256:DIGEST`. A source without a digest is refused.
- The crate hashes the manifest and every blob, and compares each with its digest, before it uses any byte.
- The crate refuses a symbolic link, a hard link, a device, a pipe, a hidden file, a path with `..`, and a path
  that starts with `/`. These are the refusals of `mcpref-content`.
- The crate ignores the platform of an index entry, because content has none.
- The crate reads in user space and holds the files in memory. It never mounts.
- Bad content stops the server, as [ADR-010](ADR-010-stop-on-bad-content.md) decides, and
  `--skip-bad-content` applies in the same way.

### A source in a registry

- The crate starts `skopeo copy docker://REF@sha256:DIGEST oci:FOLDER`. The reference is one argument, the
  environment is clean, and the run has a time limit.
- The registry must be on the operator's allowlist.
- The temporary folder has a size limit, and the crate removes it after the load.
- skopeo reads its own credential file, which the operator mounts. The server passes only the path.
- The crate never copies what skopeo prints into the log or into an error message.
- The crate never passes `--insecure-policy`.
- A server built with `content-oci-fetch` runs in a second container image that holds skopeo. The default image
  stays `scratch`.

### Signatures

- The first version checks a signature against a public key that the operator names. Keyless signing is out of
  scope.
- For a registry, skopeo checks the signature through its `policy.json`.
- For a local layout, the crate checks the signature, which must travel in the layout.
- WHEN the operator names a key, an artifact without a valid signature stops the server.
- The spike did not test signatures. A second spike confirms both paths before any code relies on them. It is
  the first task of that phase.

## Consequences

### Positive

1. An operator can name a signed, versioned artifact on a platform that cannot mount an image.
2. A local source works in the `scratch` image, on every platform, with no network.
3. The gates need no exception.

### Negative

1. The feature adds code that reads archives from outside, which ADR-009 kept out of the server.
2. A server that fetches needs skopeo, a network, a credential file, and a larger image. The spike measured 26 MB
   for skopeo and 292 MB for a Debian image that holds it.
3. All content is still held in memory, so an artifact has a size limit.
4. The crate must follow changes in the format of cosign signatures.

### Neutral

1. The folder option `--content` stays, and both can be used together.
2. `composefs-oci` can be looked at again when it checks digests on import and builds without OpenSSL.

## Decision Outcome

Met when these hold:

- A test loads a layout whose layer has changed data under its old digest. It fails without the hash check.
- One test for each refusal fails without that refusal.
- A test with a failed sign-in shows that no word of skopeo's output reaches the log.
- With the feature off, `cargo tree` shows no tar crate in the server, and no code starts a program.
- `just check` passes with no new exception in `deny.toml`.

## Related Decisions

- [ADR-009](ADR-009-platform-mounts-content.md), which this record amends for one feature
- [ADR-010](ADR-010-stop-on-bad-content.md)
- [ADR-012](ADR-012-operator-maps-artifact-content.md), the mapping
- [ADR-013](ADR-013-clients-mount-artifacts-at-run-time.md), mounting at run time

## Links

- [Spike report](../specs/content-oci/spike.md)
- [Requirements](../specs/content-oci/requirements.md)

## More Information

- **Date:** 2026-12-31
- **Source:** The spike report, and the owner's answers on 2026-12-31: user-space reading, a local layout and
  a registry through skopeo, and the crate's own reader with cosign.
- **Accepted:** by the owner on 2026-12-31, with the choices that the record names.

## Audit

### 2026-12-31

**Status:** Pending

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| No code exists yet | None | None | pending |

**Summary:** The decision is recorded before any code.

**Action Required:** Audit again when phase 1 of the [tasks](../specs/content-oci/tasks.md) is done.
