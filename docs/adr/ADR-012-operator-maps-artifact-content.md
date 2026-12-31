---
title: "The operator maps the content of an artifact"
description: "One mapping model, in three forms, decides which path in an artifact becomes which resource, prompt, or skill. Text inside an artifact never decides it."
type: adr
category: architecture
tags:
  - content
  - security
  - configuration
status: accepted
created: 2026-12-31
updated: 2026-12-31
author: project owner
project: modelcontextprotocol-reference
technologies:
  - oci
  - clap
  - toml
related:
  - ADR-011-feature-loads-artifacts-named-by-argument.md
  - ADR-013-clients-mount-artifacts-at-run-time.md
  - ADR-010-stop-on-bad-content.md
---

# ADR-012: The operator maps the content of an artifact

## Status

Accepted

## Context

### Background and Problem Statement

[ADR-011](ADR-011-feature-loads-artifacts-named-by-argument.md) lets the server load OCI artifacts. Something
must decide which path in an artifact becomes a resource, a prompt, or a skill, and under which name. The owner
asked for a mapping that is consistent, rational, and secure.

### Current Limitations

1. The folder option `--content` takes one folder with a fixed layout. Two folders cannot be told apart.
2. The server has no environment variables for its options. The `env` feature of `clap` is off.
3. A resource has the URI `content:///PATH`, and a skill has `skill://NAME/…`. Neither says where it came from.

## Decision Drivers

### Primary Decision Drivers

1. **Secure.** THE mapping SHALL come only from the operator's configuration. Text inside an artifact SHALL NOT
   change a name, a kind, or a path.
2. **Consistent.** WHEN the same mapping is given as an argument, as a variable, or in a file, THE server SHALL
   serve the same names and URIs in the same order.
3. **No silent clash.** IF two sources give one name or one URI, THEN THE server SHALL refuse to start.

### Secondary Decision Drivers

1. **Rational.** With no mapping, an artifact that is laid out like the content folder maps as that folder does
   today.
2. **Short for one artifact, readable for many.**

## Considered Options

### Option 1: One model that the operator writes, in three forms (chosen)

**Description**: A mount has a fixed set of keys. The operator writes it as an argument, as an environment
variable, or as a table in a TOML file. Each artifact is a plugin domain of its own.

**Advantages**:

- The operator sees every name before the server starts.
- An artifact from outside cannot take a name that belongs to another.

**Disadvantages**:

- The operator must name a domain for each artifact.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 2: The artifact describes itself

**Description**: Annotations or a manifest file inside the artifact say what each path is and how it is named.

**Advantages**:

- Nothing to configure.

**Disadvantages**:

- Whoever builds an artifact chooses its names, and can take the name of a trusted prompt or skill.

**Disqualifying Factor**: It breaks driver 1.

**Risk Assessment**:

- **Technical Risk**: High.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Medium.

### Option 3: The fixed layout only

**Description**: Every artifact must have the folders `resources`, `prompts`, and `skills`, and all artifacts
share one space of names.

**Advantages**:

- No mapping at all.

**Disadvantages**:

- An artifact with another layout, such as a set of documents, cannot be served.
- Two artifacts with one file name clash, and the operator cannot settle it.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Medium.

## Decision

Option 1.

### The keys of a mount

| Key | Required | Meaning |
|---|---|---|
| `type` | Yes | `oci`. Any other value is refused, so that other types can follow |
| `source` | Yes | A layout folder or a registry reference, with `@sha256:DIGEST` |
| `domain` | Yes | The name of the plugin domain: lower-case letters, digits, and hyphens |
| `path` | No | A folder inside the artifact. The default is its top |
| `kind` | No | `resources`, `prompts`, or `skills`. It says that everything under `path` is of that kind |
| `key` | No | A file with the public key that the signature must match |

### The three forms

- An argument, which may be given many times:
  `--mount type=oci,source=REF@sha256:DIGEST,domain=handbook,path=/docs,kind=resources`.
- The variable `MCPREF_MOUNT`, with the same text. Several mounts are separated by `;`.
- A TOML file with one `[[mount]]` table for each mount, named by `--mounts FILE` or `MCPREF_MOUNTS_FILE`.

All three forms give the same structure in the program, and one function checks it.

### Which one wins

- An argument wins over its variable. WHEN `--mount` is given, `MCPREF_MOUNT` is not read.
- The mounts of the file and the mounts of the argument or variable are added together.
- The help text names each variable and never shows its value.
- This work turns on the `env` feature of `clap` in the workspace. The options that exist today get no variable.

### The default

- With no `kind`, the folder at `path` must hold only the folders `resources`, `prompts`, and `skills`, as the
  content folder does.
- With a `kind`, everything under `path` is content of that kind.

### The domain

- Each mount is its own domain. Every URI and every name from it carries the domain.
- A resource has the URI `content:///DOMAIN/PATH`. A skill has `skill://DOMAIN/NAME/…`. A prompt has the name
  `DOMAIN_NAME`, because a prompt's name may hold only letters, digits, `_`, and `-`. A domain has no `_`, so the
  first `_` ends it. The design confirms these forms against `rmcp` before they are built.
- Two mounts with one domain stop the server, and the error names both.
- A URI or a name that the folder of `--content` also gives stops the server.

### What is refused

A mount is refused when it has no digest, an unknown key, an unknown `type` or `kind`, a key given twice, a
domain that breaks the rule, or a `path` that has `..` or does not exist in the artifact.

### Limits

The server limits the count of mounts, the count of files in an artifact, and the size of an artifact. The
defaults are in the requirements.

### The log

The log names the domain, the digest, and the counts. It never holds a path's content or a credential.

## Consequences

### Positive

1. One artifact cannot take or hide a name of another.
2. The operator can read every name from the configuration and the artifact's file list.
3. An argument, a variable, and a file cannot drift apart, because one function checks all three.

### Negative

1. Names grow longer by the domain.
2. A client that knows a resource from the folder option finds it under another URI when it moves into an
   artifact.
3. `clap` gains the `env` feature for the whole workspace.

### Neutral

1. Annotations of an artifact are not read. A later record can let them carry a title or a description, but
   never a name.

## Decision Outcome

Met when these hold:

- One test gives the same mounts in all three forms and compares the lists that the server serves.
- A test for each refusal fails without it.
- A test with two mounts of one domain shows an error that names both.
- A test shows that an annotation in an artifact changes nothing that is served.

## Related Decisions

- [ADR-011](ADR-011-feature-loads-artifacts-named-by-argument.md)
- [ADR-013](ADR-013-clients-mount-artifacts-at-run-time.md)
- [ADR-010](ADR-010-stop-on-bad-content.md)

## Links

- [Requirements](../specs/content-oci/requirements.md)
- [Design](../specs/content-oci/design.md)

## More Information

- **Date:** 2026-12-31
- **Source:** The owner's messages on 2026-12-31: the crate owns the mapping, the configuration must map content
  consistently, rationally, and securely, each container is its own plugin domain, and `clap`'s `env` is turned on.
- **Accepted:** by the owner on 2026-12-31, with the choices that the record names.

## Audit

### 2026-12-31

**Status:** Pending

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| No code exists yet | None | None | pending |

**Summary:** The decision is recorded before any code.

**Action Required:** Audit again when phase 2 of the [tasks](../specs/content-oci/tasks.md) is done.
