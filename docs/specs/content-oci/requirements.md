---
id: 306cae8e-6152-4929-8190-c3f82eb8cc3c
type: semantic
created: '2026-12-31T06:30:00Z'
modified: '2026-12-31T23:55:00Z'
namespace: specs/mcp-server
title: "Requirements: OCI artifacts named by argument"
description: "What the optional feature content-oci must do."
tags:
  - specs
  - mcp
  - content
  - oci
  - requirements
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-31T06:30:00Z'
  recordedAt: '2026-12-31T06:30:00Z'
relationships:
  - type: relates-to
    target: /specs/content-oci/design.md
  - type: relates-to
    target: /specs/content-oci/spike.md
  - type: relates-to
    target: /specs/reference-server/requirements.md
---

# Requirements: OCI artifacts named by argument

An optional feature, `content-oci`, lets an operator name OCI artifacts when the server starts. The server
serves what they hold as resources, prompts, and skills. The [spike report](spike.md) says what was tested, and
the [design](design.md) says how each requirement is met.

Three decision records hold the choices: [ADR-011](../../adr/ADR-011-feature-loads-artifacts-named-by-argument.md),
[ADR-012](../../adr/ADR-012-operator-maps-artifact-content.md), and
[ADR-013](../../adr/ADR-013-clients-mount-artifacts-at-run-time.md). The owner accepted all three, and these
requirements, on 2026-12-31.

"A mount" below is one artifact with its mapping. "The folder option" is `--content`, which
[requirements 5.1 to 5.6](../reference-server/requirements.md#5-content-mounted-from-oci) of the template cover.

## 1. Naming an artifact

*As an operator, I want to name artifacts when the server starts, so that I can ship content apart from the
server on any platform.*

- 1.1 WHEN the option `--mount` is given, THE server SHALL load the artifact that it names. The option MAY be
  given many times.
- 1.2 WHEN `--mount` is not given and the variable `MCPREF_MOUNT` is set, THE server SHALL read the mounts from
  the variable, separated by `;`.
- 1.3 WHEN the option `--mounts FILE` or the variable `MCPREF_MOUNTS_FILE` names a TOML file, THE server SHALL
  add one mount for each `[[mount]]` table in it.
- 1.4 WHEN the same mounts are given in any of the three forms, THE server SHALL serve the same names and URIs
  in the same order.
- 1.5 IF a mount has no `sha256` digest in its source, THEN THE server SHALL refuse to start.
- 1.6 IF a mount has an unknown key, a key given twice, an unknown `type`, or an unknown `kind`, THEN THE
  server SHALL refuse to start and name the mount and the fault.
- 1.7 THE help text SHALL name the variable of each new option, and SHALL NOT show a variable's value.
- 1.8 THE options that exist before this feature SHALL get no variable from this work.

## 2. Reading an artifact safely

*As an operator, I want the server to serve exactly what I approved, so that nobody can change content on the
way.*

- 2.1 WHEN a source is a folder, THE server SHALL read it as an OCI layout, with no other program and no network.
- 2.2 THE server SHALL hash the manifest and every blob, and compare each with its digest, before it uses any
  byte of it.
- 2.3 IF a digest does not match, THEN THE server SHALL refuse the artifact and name the digest.
- 2.4 IF an entry is a symbolic link, a hard link, a device, a pipe, or a hidden file, THEN THE server SHALL
  NOT serve it.
- 2.5 IF an entry's path has `..` or starts with `/`, THEN THE server SHALL NOT serve it.
- 2.6 THE server SHALL load a tar layer, compressed with gzip or not, and a blob that is a plain file.
- 2.7 THE server SHALL ignore the platform of an index entry.
- 2.8 THE server SHALL never write to a layout folder, and SHALL work when it is read-only.
- 2.9 IF any content of a mount cannot be served, THEN THE server SHALL refuse to start and name the domain,
  each file, and each reason. The option `--skip-bad-content` SHALL let it start without that content.
- 2.10 IF the manifest or a digest of a mount is wrong, THEN `--skip-bad-content` SHALL NOT let the server
  start.

## 3. Mapping and domains

*As an operator, I want to decide what each artifact becomes, so that content from one source cannot take the
place of another.*

- 3.1 THE server SHALL take the mapping of a mount only from the operator's configuration. An annotation or a
  file inside an artifact SHALL NOT change a name, a kind, or a path.
- 3.2 WHEN a mount has no `kind`, THE server SHALL treat the folders `resources`, `prompts`, and `skills` under
  its `path` as the folder option treats them.
- 3.3 WHEN a mount has a `kind`, THE server SHALL treat everything under its `path` as content of that kind.
- 3.4 THE URI of each resource and each skill file of a mount, and the name of each prompt, SHALL carry the
  mount's domain.
- 3.5 IF two mounts have one domain, THEN THE server SHALL refuse to start and name both.
- 3.6 IF a mount gives a URI or a name that the folder option or another provider also gives, THEN THE server
  SHALL refuse to start and name it.
- 3.7 IF a domain is not made of lower-case letters, digits, and hyphens, or is longer than 63 characters, THEN
  THE server SHALL refuse the mount.
- 3.8 IF the `path` of a mount has `..`, or does not exist in the artifact, THEN THE server SHALL refuse the
  mount.
- 3.9 IF a mount needs a kind of content whose feature is not built in, THEN THE server SHALL refuse to start
  and name the kind.

## 4. Fetching from a registry

*As an operator, I want the server to fetch an artifact from my registry, so that I need no platform that mounts
images.*

- 4.1 WHERE the program is built with `content-oci-fetch`, WHEN a source is a registry reference, THE server
  SHALL fetch it with skopeo into a temporary layout and read that layout as any other.
- 4.2 WHERE the program is built without `content-oci-fetch`, IF a source is a registry reference, THEN THE
  server SHALL refuse to start and name the feature that is missing.
- 4.3 IF the registry of a source is not on the operator's allowlist, THEN THE server SHALL refuse the mount
  before it starts skopeo.
- 4.4 THE server SHALL give skopeo the reference as one argument, an environment that holds only what skopeo
  needs, and a time limit.
- 4.5 THE server SHALL hold no registry credential in its options, its environment, or its log. It SHALL pass
  skopeo only the path of a credential file.
- 4.6 THE server SHALL NOT copy what skopeo prints into the log, an error message, or an answer to a client.
- 4.7 THE server SHALL never turn off skopeo's signature policy.
- 4.8 IF a fetch takes longer than the time limit, or the layout grows past the size limit, THEN THE server
  SHALL stop skopeo and refuse the mount.
- 4.9 WHEN a load from a temporary layout ends, THE server SHALL remove that layout, also after a failure.
- 4.10 IF skopeo cannot be started, THEN THE server SHALL refuse to start with an error that says so.

## 5. Signatures

*As an operator, I want to require a signature, so that only content my organisation signed is served.*

- 5.1 WHEN a mount names a public key and its source is a layout, THE server SHALL check a cosign signature in
  the layout against that key and against the digest of the manifest.
- 5.2 IF a mount names a key and its artifact has no valid signature, THEN THE server SHALL refuse the mount.
  `--skip-bad-content` SHALL NOT change that.
- 5.3 WHEN a source is a registry reference and the mount names a public key, THE signature check SHALL be
  skopeo's, by a policy that the server writes from that key. The policy SHALL refuse everything but the
  repository of the mount with a signature under the key, and no file of the operator SHALL replace it.
- 5.4 THE first version SHALL check signatures made with a key. Keyless signing is out of scope.

## 6. Limits and the log

*As an operator, I want limits and a clear record, so that an artifact cannot exhaust the server and I can see
what was loaded.*

- 6.1 THE server SHALL refuse more than 16 mounts, unless an option raises the limit.
- 6.2 THE server SHALL refuse an artifact with more than 10,000 files, or more than 64 MiB of unpacked content,
  unless an option raises the limit.
- 6.3 THE server SHALL stop reading a compressed layer as soon as its unpacked size passes the limit.
- 6.4 WHEN a mount is loaded, THE server SHALL log its domain, its digest, and the count of files of each kind.
- 6.5 THE log SHALL NOT hold the content of a file, a credential, or the value of an environment variable.
- 6.6 Each refusal SHALL be an error with a stable type, listed in the reference page of errors.

## 7. Mounting at run time

*As a client, I want to add an artifact while the server runs, so that I can use a skill pack without a new
container.*

- 7.1 WHEN the operator has not given `--allow-runtime-mounts`, THE server SHALL NOT list or run the tools
  `mount_artifact` and `unmount_artifact`.
- 7.2 IF `--allow-runtime-mounts` is given without a `--runtime-source` prefix, THEN THE server SHALL refuse to
  start.
- 7.3 IF the source of a request does not start with a prefix of the allowlist, THEN THE server SHALL refuse the
  request.
- 7.4 THE server SHALL apply every rule of sections 1 to 6 to a mount made at run time.
- 7.5 IF the domain of a request exists, THEN THE server SHALL refuse the request.
- 7.6 IF `unmount_artifact` names a domain that was given at start-up, THEN THE server SHALL refuse the request.
- 7.7 WHEN the operator named a signature key for run-time mounts, IF an artifact has no valid signature under
  it, THEN THE server SHALL refuse the request. A request SHALL NOT name a key.
- 7.8 WHILE the server is reached over HTTP, THE server SHALL run the two tools only for a caller with the
  scope for tools that change something.
- 7.9 IF run-time mounting is turned on over HTTP without authorization, or on a transport that several copies
  of the program share, THEN THE server SHALL refuse to start.
- 7.10 WHEN a mount is added, removed, or refused at run time, THE server SHALL write an audit record with the
  caller, the domain, the digest, and the result.
- 7.11 WHEN a mount is added or removed, THE server SHALL tell clients with a subscription which lists changed.
- 7.12 IF a request fails, THEN THE server SHALL serve exactly what it served before the request.
- 7.13 WHERE the operator states with `--single-instance` that one copy of the program serves the clients, THE
  server SHALL treat the transport as one that copies do not share. WHEN the operator has not stated it, THE
  server SHALL treat HTTP as a transport that copies share.
- 7.14 WHERE the program is built with `content-oci-fetch`, WHEN the source of a request is a registry
  reference, THE server SHALL fetch the artifact with every rule of section 4. IF the reference is not under a
  `--runtime-source` prefix, or its registry is not on the allowlist of `--mount-registry`, THEN THE server SHALL
  refuse the request before skopeo is started.
- 7.15 WHEN the operator named `--runtime-key`, THE server SHALL write the signature policy of such a fetch
  from that key. WHEN the operator named none, THE server SHALL give skopeo the policy of `--mount-policy`. IF
  the operator named neither, THEN THE server SHALL refuse to start with a registry among the run-time sources,
  and SHALL NOT fetch for a request.
- 7.16 THE server SHALL run one fetch at a time for its clients. The wait of a request for its turn and its
  fetch together SHALL take no longer than `--mount-fetch-seconds`. IF that limit is not shorter than the time
  limit of a call of `mount_artifact`, THEN THE server SHALL refuse to start with a registry among the run-time
  sources.

## 8. Build and container

*As a developer, I want the feature to cost nothing when it is off, so that the default server stays small.*

- 8.1 THE features `content-oci` and `content-oci-fetch` SHALL be off by default, and `content-oci-fetch` SHALL
  turn on `content-oci`.
- 8.2 WHEN `content-oci` is off, THE program SHALL NOT contain its crate or a crate that reads archives.
- 8.3 THE crate SHALL change no code in `mcpref-core` or in another feature's crate.
- 8.4 THE feature SHALL need no exception in `deny.toml`, and SHALL NOT depend on `composefs-oci`.
- 8.5 WHERE the program is built with `content-oci` and without `content-oci-fetch`, THE program SHALL run in
  the `scratch` image as user 65532 with a read-only root.
- 8.6 THE repository SHALL build a second image that holds the server and skopeo, for a program built with
  `content-oci-fetch`.
- 8.7 THE feature SHALL build and pass its tests on Linux, macOS, and Windows for a local source.
- 8.8 THE template SHALL offer the feature as a choice, and a project without it SHALL hold no reference to it.
- 8.9 THE crate SHALL offer one public function that gives the checked files of a checked mount, and the server
  SHALL read every mount through it.

## 9. Documentation

*As an operator, I want pages that show each use, so that I can set it up without reading the code.*

- 9.1 THE documentation SHALL have a how-to page for a local layout and one for a registry, each pinned by digest.
- 9.2 THE documentation SHALL have a reference page with every key of a mount, its default, and its limits.
- 9.3 THE pages for the command line, the features, the errors, and the logs SHALL describe the new options,
  features, errors, and events.
- 9.4 THE explanation pages SHALL say what the feature adds to what can be attacked, and how each rule answers it.

## Out of scope

- Kernel mounts, fs-verity, and `composefs-oci`.
- Keyless signing, with Fulcio and Rekor.
- A registry client inside the server.
- Keeping run-time mounts after the process ends.
- Environment variables for the options that exist today.

## Settled questions

The owner accepted these choices on 2026-12-31.

| Question | Choice |
|---|---|
| Are the default limits right: 16 mounts, 10,000 files, and 64 MiB for each artifact? | Yes, with options to raise them |
| May a mount at run time use a registry, or only a local layout? | Both, when the program is built with `content-oci-fetch` and the prefix is on the allowlist |
| Is `;` the right separator in `MCPREF_MOUNT`? | Yes. A reference or a path seldom holds it, and a mount with one can use the file |
| Does the scope for writing tools suffice for run-time mounts, or do they need a scope of their own? | The write scope suffices |
