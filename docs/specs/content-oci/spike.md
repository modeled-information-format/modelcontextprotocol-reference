---
id: ff590755-db42-402c-a957-8f80cfe26e6f
type: semantic
created: '2026-12-31T05:20:29Z'
modified: '2026-12-31T05:20:29Z'
namespace: specs/mcp-server
title: "Spike report: OCI artifacts named by argument, with composefs-oci"
description: "What a test of composefs-oci 0.10.1 showed, which ways to load an OCI artifact it leaves open, and which one to choose."
tags:
  - specs
  - mcp
  - content
  - oci
  - spike
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-31T05:20:29Z'
  recordedAt: '2026-12-31T05:20:29Z'
relationships:
  - type: relates-to
    target: /adr/ADR-009-platform-mounts-content.md
  - type: relates-to
    target: /adr/ADR-010-stop-on-bad-content.md
  - type: relates-to
    target: /specs/reference-server/requirements.md
citations:
  - '@type': Citation
    citationType: tool
    citationRole: source
    title: "composefs-oci 0.10.1"
    url: https://crates.io/crates/composefs-oci/0.10.1
  - '@type': Citation
    citationType: tool
    citationRole: source
    title: "composefs-rs repository"
    url: https://github.com/composefs/composefs-rs
  - '@type': Citation
    citationType: tool
    citationRole: source
    title: "containers-image-proxy 0.11.2"
    url: https://crates.io/crates/containers-image-proxy/0.11.2
---

# Spike report: OCI artifacts named by argument, with composefs-oci

This report says what a test of `composefs-oci` showed, and recommends how to go on. The owner decides.
No code in this repository changed.

## Problem and context

Today the platform mounts content as a folder, and the server never downloads it
([ADR-009](../../adr/ADR-009-platform-mounts-content.md)). The owner wants an optional feature crate,
`mcpref-content-oci`, that takes OCI artifacts named by an argument or an environment variable, and maps their
contents onto resources, prompts, and skills. The owner asked to explore `composefs-oci` for it.

The owner has already decided these points:

- The crate reads files in user space, with no kernel mount.
- A source is a local OCI layout folder, or a remote artifact that skopeo fetches.
- Each artifact is its own plugin domain.
- Mounting at run time is in scope.

### Decision drivers

1. **Safe content.** What is served is exactly what the digest names. Links, special files, and paths that leave
   the artifact are refused ([requirement 5.3](../reference-server/requirements.md#5-content-mounted-from-oci)).
2. **Runs as the template runs.** A `scratch` image, user 65532, a read-only root, and no capabilities.
3. **Passes the gates.** `deny.toml` bans `openssl`, and the workspace forbids `unsafe` code in its own crates.
4. **Builds where the template builds.** Linux, macOS, and Windows.
5. **Little to maintain.** Few dependencies, and an interface that does not change every month.
6. **Loads every kind of source.** A content image with tar layers, an artifact with plain blobs, a local layout,
   and a registry.

## What the test showed

The test was a small Rust program against `composefs-oci` 0.10.1 and `composefs` 0.10.1, on Linux for ARM64 in
Docker 29.9.3, with Rust 1.101.0. Unless a row says otherwise, the program ran as user 65532 with all capabilities
dropped, a read-only root, no network, and a repository folder in memory. All test content was invented.

| # | Question | Result | Evidence |
|---|---|---|---|
| 1 | Can it read files in user space, with no mount? | Yes | The program listed and read all six sample files |
| 2 | Does a local layout need skopeo? | No | `import_oci_layout` ran in a container without skopeo and without network |
| 3 | Does it need a folder to write to? | Yes | The import copies every object into a repository folder. The sample used 48 KB |
| 4 | Does `create_filesystem` work on a content image? | No | It fails with `Directory entry "usr" does not exist`. A content image has no `/usr` |
| 5 | Is there a way round row 4? | Yes | `open_config`, `tar::get_entry`, and `image::process_entry` are public, and build the tree without that step |
| 6 | Does the layout import check a layer against its digest? | **No** | A layer with changed file data, under its old digest, was imported and read without an error |
| 7 | Can the caller check the digest itself? | Yes | Hashing the stored layer and comparing it with the `diff_id` caught the change |
| 8 | Does it refuse a path that leaves the artifact? | Yes | An entry named `../escape.md` stopped the read with `Invalid filename "/.."` |
| 9 | Does it refuse links and special files? | No | A symbolic link, a hard link, a device, a pipe, and a hidden file all appear in the tree. The caller must refuse them |
| 10 | Does it load an artifact that is not a tar layer? | Yes | A manifest with an `artifactType` and a `text/markdown` blob was read with `open_layer_fd` |
| 11 | Does it load content built for another platform? | No | An index entry for `linux/amd64`, or with no platform, was refused on `linux/arm64`. Content has no platform |
| 12 | Does a fetch through skopeo work for an artifact? | Yes | `pull_image` fetched the artifact from a local registry in 0.12 seconds, with skopeo 1.18.0 |
| 13 | Does a fetch through skopeo work for a content image? | **No** | `pull` and `pull_image` both fail with `Directory entry "usr" does not exist` |
| 14 | What happens without skopeo? | A clear error | `skopeo spawn error: No such file or directory` |
| 15 | What does a wrong digest give? | A clear error | `manifest unknown`, from the registry |
| 16 | Does it need OpenSSL? | Yes | `composefs`, `composefs-splitdirfdstream`, `oci-delta`, and `ocidir` depend on `openssl`. The program links to `libssl.so.3` and `libcrypto.so.3`, and does not start without them |
| 17 | Does it build on macOS? | No | `composefs-ioctls` 0.10.1 fails to compile: `Errno::KEYREJECTED` does not exist there |
| 18 | How much does it add? | 212 packages | The lock file of the test program. The workspace's own count was not compared |
| 19 | How large is skopeo? | 26 MB for the program | A Debian image that holds it is 292 MB. The image `quay.io/skopeo/stable` is 355 MB |

### What was not tested

- **Whether a kernel mount needs root.** The source uses `fsopen` and `fsmount`. The owner chose user-space reading,
  so this no longer matters.
- **Registry credentials.** `ImageProxyConfig` has an `authfile` field, equal to `skopeo --authfile`. No test used
  it, so it is not known whether a failed sign-in puts a secret into an error message.
- **Signatures.** skopeo applies the policy in `policy.json`, and `ImageProxyConfig` can turn that off. No test
  used a signed image. See [Signatures with cosign](#signatures-with-cosign).
- **Limits on time and size**, and layers compressed with zstd.
- **OpenSSL built into the program**, which would let it start in a `scratch` image. The ban in `deny.toml` would
  still apply.
- **Windows**, and mounting at run time.

## Options considered

### Option A: composefs-oci for everything

The new crate calls `composefs-oci` to fetch through skopeo, to import a local layout, to store, and to read.

### Option B: composefs-oci for local layouts, and skopeo by itself for a registry

The new crate starts `skopeo copy docker://… oci:FOLDER` to bring a remote artifact into a temporary layout folder.
It then loads every source, local or fetched, with `import_oci_layout`. It builds the tree with the public
functions of row 5, hashes each layer itself, and refuses links and special files.

### Option C: read the layout in the new crate, and skopeo by itself for a registry

The new crate reads `index.json`, the manifest, and the blobs of an OCI layout with its own code. It checks each
blob with `sha2`, which the workspace already has, and reads tar layers with a small tar crate. A remote
artifact arrives as in Option B. It does not use `composefs-oci`.

### Option D: change nothing

ADR-009 stays as it is. The platform mounts content, and no artifact is named by argument.

## Trade-offs

| Driver | A: composefs-oci for all | B: composefs-oci, local only | C: own reader | D: no change |
|---|---|---|---|---|
| 1. Safe content | Weak. The caller must add the digest check (row 6) and refuse links (row 9) | The same as A | The crate owns every check, and each needs a test | Met today |
| 2. Runs as the template | No. OpenSSL libraries (row 16), skopeo, and a folder to write to | Local sources need OpenSSL and a folder to write to. Only a remote source needs skopeo | Local sources run in `scratch` and write nothing. Only a remote source needs skopeo and a folder | Met today |
| 3. Passes the gates | No. `openssl` is banned | No. `openssl` is banned | Yes | Yes |
| 4. Builds everywhere | Linux only (row 17) | Linux only | Everywhere for local sources | Yes |
| 5. Little to maintain | 212 packages, and a new release every 2 to 4 weeks with no promise of a stable interface | The same as A | One or two small crates, and about as much new code as `mcpref-content` | Nothing new |
| 6. Loads every source | No. A content image cannot be fetched (row 13) | Yes, if every index entry has the platform of the host (row 11) | Yes. The crate decides how to treat the platform | Folders only |
| What composefs adds | Storage without copies, fs-verity, kernel mounts | The same | None of them | None |

The last row matters for the choice. The three things that `composefs` is made for are a kernel mount, fs-verity,
and storage that many images share. The owner chose user-space reading, and the server holds all content in
memory, so this feature would use none of them.

## Decision

**Recommended: Option C**, a go for the feature without `composefs-oci`.

The table gives the reasons. Options A and B fail driver 3 outright, and need an exception to the ban on
`openssl`. They fail driver 4, so the feature would exist only on Linux. On driver 1 they give less than they
seem to: the test showed that the crate does not check a layer's digest on import (row 6), so the new crate must
write that check in any case. Option A also cannot fetch a content image at all (row 13).

**If the owner wants `composefs-oci` in any case, choose Option B**, and accept four exceptions in the decision
record: `openssl` is allowed for this crate, the feature is Linux only, its container is not `scratch`, and it
writes to a folder.

Option D is the choice if neither cost is acceptable.

This recommendation is not yet a decision. The owner's answer goes into ADR-011.

## Implementation notes

These hold for Options B and C.

- **Pin by digest, and check it.** Compare the manifest digest with the digest in the argument, and hash every
  blob before any byte of it is used. Write the test with a layer that has changed data under its old digest, and
  watch it fail first.
- **Refuse what `mcpref-content` refuses.** A symbolic link, a hard link, a device, a pipe, a hidden file, and a
  path with `..` or a leading `/`. Each needs its own test.
- **Ignore the platform.** Take the one manifest in the index, or the one that the digest names.
- **Start skopeo with care.** Give it the reference as one argument, a clean environment, and a time limit. Never
  copy its output into the log, because it may hold a credential. Test that with a failed sign-in.
- **Keep the signature policy on.** Do not set `--insecure-policy`.
- **Give a remote source a folder of its own**, in memory or temporary, with a size limit, and remove it after the
  load.
- **Keep skopeo out of the default build.** The part that fetches is a feature of its own, and its container
  is a second image.

For Option B only:

- Pin `composefs-oci` and `composefs` to `=0.10.1`, as the workspace pins `rmcp`.
- Open the repository with `RepositoryConfig::default().set_insecure()`, because a folder in memory has no
  fs-verity.
- Do not call `create_filesystem`, `pull`, or `pull_image` for a content image. Use `open_config`,
  `tar::get_entry`, and `image::process_entry`.
- Gate the crate on Linux, and add the exception for `openssl` to `deny.toml` with its reason.

## Consequences

**Easier:** an operator can name a signed, versioned artifact when the server starts, on a platform that cannot
mount an image.

**Harder:**

- The server gains code that reads archives from outside, which ADR-009 kept out. ADR-011 must say why that is
  acceptable for an optional feature.
- A server that fetches needs skopeo, a network, and a credential file.
- With Option B, the gates need an exception, and the feature follows a crate whose interface still changes.

**To look at again:**

- `composefs-oci`, when it checks digests on a layout import, loads an image without `/usr`, and offers a build
  without OpenSSL.
- A registry client in Rust, if skopeo proves too heavy.

## Signatures with cosign

The owner asked whether Option C can also check cosign signatures. It can, in two ways. **Neither was tested in
this spike**, and both statements below come from the documentation of the tools, not from a test here. A second
spike has to confirm them before ADR-011 relies on them.

| Source | Who checks | What it needs |
|---|---|---|
| A registry | skopeo, by its `policy.json` with a rule of the type `sigstoreSigned` | A policy file, a public key or the settings for keyless signing, and `use-sigstore-attachments` in `registries.d`. No new code in the server. The server must never turn the policy off |
| A local layout | The new crate | The signature has to travel in the layout, as `cosign save` writes it. The crate checks an ECDSA signature over the cosign payload with the operator's public key, and compares the digest in the payload with the manifest. The workspace already has `aws-lc-rs` for the signature check |

What to decide in ADR-011:

- **Which kind of signing.** A check with a public key is small. Keyless signing needs the certificate chain of
  Fulcio and the log of Rekor, which is far more code and, for the log, a network. Start with a public key.
- **Whether a signature is required.** The safe default is: when the operator names a key, an artifact without a
  valid signature stops the server, as bad content does ([ADR-010](../../adr/ADR-010-stop-on-bad-content.md)).
- **Which signature format.** cosign has written signatures as a tagged image and, more recently, as a bundle
  that the artifact refers to. The second spike has to find which one the current cosign writes, and read that.

## How to repeat the test

The test program, the script that writes the layouts, and the script that fetches are not in the repository. They
used these calls:

- `Repository::init_path` with `RepositoryConfig::default().set_insecure()`
- `oci_layout::import_oci_layout` with `OciLayoutKind::Directory`
- `open_config`, `Repository::open_stream`, `tar::get_entry`, and `image::process_entry` for the tree
- `Repository::read_object` for a file, and `OciImage::open_layer_fd` for a blob
- `pull_image` with an `ImageProxyConfig` for the fetch

The container ran with `--user 65532:65532 --cap-drop ALL --security-opt no-new-privileges --read-only
--network none` and a `--tmpfs` for the repository.
