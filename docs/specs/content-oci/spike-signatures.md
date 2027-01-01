---
id: 18410cdd-f8c9-4690-9b0b-d441e436feb4
type: semantic
created: '2026-12-31T20:00:00Z'
modified: '2026-12-31T23:50:00Z'
namespace: specs/mcp-server
title: "Spike report: cosign signatures for OCI artifacts"
description: "What cosign 3.1.7 writes when it signs with a key, what skopeo 1.25.2 needs to check it, and the decisions that the owner has to take before phase 3."
tags:
  - specs
  - mcp
  - content
  - oci
  - spike
  - signatures
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-31T20:00:00Z'
  recordedAt: '2026-12-31T20:00:00Z'
relationships:
  - type: relates-to
    target: /specs/content-oci/requirements.md
  - type: relates-to
    target: /specs/content-oci/design.md
  - type: relates-to
    target: /specs/content-oci/tasks.md
  - type: relates-to
    target: /specs/content-oci/spike.md
citations:
  - '@type': Citation
    citationType: tool
    citationRole: source
    title: "cosign v3.1.7"
    url: https://github.com/sigstore/cosign/tree/v3.1.7
  - '@type': Citation
    citationType: tool
    citationRole: source
    title: "skopeo v1.25.2"
    url: https://github.com/containers/skopeo/tree/v1.25.2
  - '@type': Citation
    citationType: tool
    citationRole: source
    title: "containers/container-libs, image v5.42.1"
    url: https://github.com/containers/container-libs/tree/image/v5.42.1/image
  - '@type': Citation
    citationType: tool
    citationRole: source
    title: "aws-lc-rs 1.20.0"
    url: https://crates.io/crates/aws-lc-rs/1.20.0
---

# Spike report: cosign signatures for OCI artifacts

This report is task 3.1 of the [tasks](tasks.md). It says what the current cosign writes, what skopeo needs to
check it, and what a check in Rust needs. Then it lists the decisions that the owner has to take. Phase 3 stops
here until the owner decides. No code in this repository changed.

It serves sections 4 and 5 of the [requirements](requirements.md), and fills the part "Signatures" of the
[design](design.md). The first [spike report](spike.md) did not test signatures.

## What was read and run

| Tool | Version | How |
|---|---|---|
| cosign | v3.1.7, released 2026-12-17 | Source read at the tag. It is installed here, and two commands were run |
| skopeo | v1.25.2, released 2026-11-16 | Source read at the tag. **It is not installed here, so nothing was run** |
| The image library of skopeo | `go.podman.io/image/v5` v5.42.1, the tag `image/v5.42.1` of `containers/container-libs` | Source read at the tag |
| aws-lc-rs | 1.20.0, the version in `Cargo.lock` | Source read in the local registry of Cargo |

Each fact below has a mark:

- **Source**: confirmed in source, at the version above.
- **Run**: confirmed by a command that was run here.
- **Documentation**: read in documentation only.
- **Not verified**: not verified by anyone.

Paths that start with `cosign:` are in `github.com/sigstore/cosign` at `v3.1.7`. Paths that start with `image:`
are in `github.com/containers/container-libs` at `image/v5.42.1`, under `image/`. Paths that start with
`skopeo:` are in `github.com/containers/skopeo` at `v1.25.2`.

No signed artifact was fetched from a registry, and no signature was saved into a layout. No registry and no
skopeo were at hand. Task 3.4 plans that test for `just gate`.

## 1. What cosign writes when it signs with a key

### Two formats, and the default changed

| # | Fact | Where | Mark |
|---|---|---|---|
| 1.1 | `cosign sign` has three options that decide the format. Each is on by default, and each is marked as deprecated: `--new-bundle-format`, `--use-signing-config`, and `--tlog-upload` | `cosign:cmd/cosign/cli/options/sign.go` | Source |
| 1.2 | Version 3.0.0 made the new format the default: "Default to using the new protobuf format (#4318)" | `cosign:CHANGELOG.md` | Documentation |
| 1.3 | The old format with a key needs `--new-bundle-format=false --use-signing-config=false`. With the signing configuration on and the bundle off, cosign stops with an error | `ValidateSigningOptions` in `cosign:cmd/cosign/cli/signcommon/common.go` | Source |
| 1.4 | By default, signing sends a record to the public log Rekor. `--tlog-upload=false` with `--use-signing-config=false` signs without a network | The same file, and the run in 1.5 | Source, Run |
| 1.5 | `cosign sign-blob --key cosign.key --new-bundle-format=false --use-signing-config=false --tlog-upload=false` signed a file here without a network | cosign 3.1.7 on this computer | Run |

### The old format: a tag and a simple signing payload

| # | Fact | Where | Mark |
|---|---|---|---|
| 1.6 | The signature is an OCI manifest of its own, under the tag `sha256-<hex of the digest>.sig` in the repository of the artifact | `cosign:pkg/oci/remote/remote.go` | Source |
| 1.7 | Its configuration has the media type `application/vnd.oci.image.config.v1+json` | `cosign:pkg/oci/empty/empty.go` | Source |
| 1.8 | It has one layer for each signature, with the media type `application/vnd.dev.cosign.simplesigning.v1+json`. The layer is the payload | `cosign:pkg/oci/static/signature.go` | Source |
| 1.9 | The payload is JSON: `critical.identity.docker-reference` with the name of the repository, `critical.image.docker-manifest-digest` with the digest, `critical.type` with `cosign container image signature`, and `optional` | `pkg/signature/payload/payload.go` of `sigstore/sigstore` v1.11.4 | Source |
| 1.10 | The signature is in the annotation `dev.cosignproject.cosign/signature` of the layer, in base64. It signs the bytes of the payload | `cosign:pkg/oci/static/signature.go` | Source |
| 1.11 | So the digest is bound in two steps: the signature covers the payload, and the payload names the digest of the manifest. A check must do both | `VerifySigstorePayload` in `image:signature/internal/sigstore_payload.go` does both | Source |
| 1.12 | Nothing names the key. A signature with a key has no key hint and no key identifier. Annotations for a certificate, a chain, a bundle, and a time stamp exist, and a key does not fill the certificate | `cosign:pkg/oci/static/options.go` | Source |
| 1.13 | `cosign generate-key-pair` makes an ECDSA key on the curve P-256. The public key file starts with `-----BEGIN PUBLIC KEY-----`, which is a `SubjectPublicKeyInfo` in PEM | `cosign:pkg/cosign/keys.go`, and the key made here | Source, Run |
| 1.14 | The signature is ECDSA over the SHA-256 of the signed bytes, in ASN.1 DER. `openssl dgst -sha256 -verify` accepted the signature made in 1.5 | The run here | Run |

### The new format: a bundle that refers to the artifact

| # | Fact | Where | Mark |
|---|---|---|---|
| 1.15 | cosign builds an in-toto statement whose subject is the digest of the artifact. The type of its predicate is `https://sigstore.dev/cosign/sign/v1`, and the predicate is empty. No name of a repository is in it | `signDigestBundle` in `cosign:cmd/cosign/cli/sign/sign.go` | Source |
| 1.16 | The statement is signed as a DSSE envelope with the payload type `application/vnd.in-toto+json`, inside a Sigstore bundle | `NewAttestationBundle` in `cosign:cmd/cosign/cli/signcommon/common.go` | Source |
| 1.17 | The bundle is stored as an OCI manifest with the artifact type and the layer media type `application/vnd.dev.sigstore.bundle.v0.3+json`, an empty configuration, and a `subject` that names the artifact. That is a referrer of OCI 1.1. It is pushed by digest, with no `.sig` tag | `WriteAttestationNewBundleFormat` in `cosign:pkg/oci/remote/write.go` | Source |
| 1.18 | A registry without the referrers interface gets the tag `sha256-<hex>`, without `.sig`, which holds an index of the referrers | `pkg/v1/remote/referrers.go` of `go-containerregistry` v0.22.1 | Source |
| 1.19 | The bundle holds a hint of the key: `verificationMaterial.publicKey.hint`, the SHA-256 of the public key in base64. The key itself is not in the bundle | `cosign:internal/key/svkeypair.go` | Source |
| 1.20 | The digest is bound by the subject of the statement, and the signature covers the DSSE form of the statement | 1.15 and 1.16 | Source |

### A signature in a layout

| # | Fact | Where | Mark |
|---|---|---|---|
| 1.21 | `cosign sign` cannot write into a layout. It has no such option | `cosign:cmd/cosign/cli/options/sign.go` | Source |
| 1.22 | `cosign save --dir` writes a layout. An entry of `index.json` has the annotation `kind`: `dev.cosignproject.cosign/image`, `/imageIndex`, `/sigs`, or `/atts`. It has no `org.opencontainers.image.ref.name` | `cosign:pkg/oci/layout/write.go` and `index.go` | Source |
| 1.23 | A signature of the old format is the entry with the kind `dev.cosignproject.cosign/sigs`. Nothing in the index ties it to the artifact but its place in the same layout. The payload does that, by the digest | The same files, and 1.9 | Source |
| 1.24 | For the new format, `cosign save` writes each referrer as an image, and each write starts the index again. Whether the entry of a bundle stays in `index.json` was not run | `cosign:cmd/cosign/cli/save.go` | Not verified |
| 1.25 | `cosign load` reads only the entries with a `kind`. It has no code for a bundle | `cosign:cmd/cosign/cli/load.go` | Source |

What it means: the current cosign writes the new format unless the signer turns it off. The old format is the
only one with a settled place in a layout.

## 2. What skopeo needs to check a signature

| # | Fact | Where | Mark |
|---|---|---|---|
| 2.1 | skopeo looks for a sigstore signature only under the tag `sha256-<hex>.sig`. It has no code for referrers or for a Sigstore bundle, at this version and on `main` | `sigstoreAttachmentTag` and `getSigstoreAttachmentManifest` in `image:docker/docker_client.go` | Source |
| 2.2 | So skopeo does not find a signature that cosign 3 writes by default. The copy fails with "A signature was required, but no signature exists" | `image:signature/policy_eval_sigstore.go` | Source |
| 2.3 | The check: the layer must have the simple signing media type and the signature annotation. skopeo checks the signature over the payload with SHA-256, then `critical.type`, the name of the repository against `signedIdentity`, and the digest of the manifest | `VerifySigstorePayload` in `image:signature/internal/sigstore_payload.go` | Source |
| 2.4 | The policy file needs a requirement of the type `sigstoreSigned` with exactly one source of keys: `keyPath`, `keyPaths`, `keyData`, `keyDatas`, `fulcio`, or `pki`. With a key, the Rekor fields are optional. `signedIdentity` is `matchRepoDigestOrExact` by default | `image:docs/containers-policy.json.5.md` | Documentation |
| 2.5 | A key may be ECDSA, Ed25519, or RSA with PKCS#1 v1.5, in PEM | `LoadVerifier` in `pkg/signature/verifier.go` of `sigstore/sigstore` v1.10.11 | Source |
| 2.6 | skopeo looks for such signatures only when a file in the folder `registries.d` has `use-sigstore-attachments: true`, under `default-docker` or under the entry of the registry | `image:docker/registries_d.go`, `image:docs/containers-registries.d.5.md` | Source |
| 2.7 | The options are `--policy FILE` and `--registries.d FOLDER`. `--insecure-policy` accepts everything | `skopeo:cmd/skopeo/main.go` | Source |
| 2.8 | The policy is checked before any layer, configuration, or manifest is copied. `index.json` is written only at the end. The folder and `blobs/` are made when the copy starts, so an empty shell can stay behind | `image:copy/single.go`, `image:oci/layout/oci_dest.go` | Source |
| 2.9 | For an index of several platforms, the check runs for each manifest in it, and not for the index. Each manifest needs its own signature | `image:copy/multiple.go` | Source |
| 2.10 | The `oci:` destination cannot store signatures. A copy of a signed artifact fails after the check, unless `--remove-signatures` is given | `image:copy/sign.go`, `image:oci/layout/oci_dest.go` | Source |

What it means: skopeo can do the whole check in the fetch case, as requirement 5.3 asks. Four things must hold:

1. The signer uses the old format: `cosign sign --key KEY --new-bundle-format=false --use-signing-config=false`.
2. The operator supplies a policy file with `sigstoreSigned` and the key.
3. The operator supplies a `registries.d` folder with `use-sigstore-attachments: true`.
4. The server passes `--policy`, `--registries.d`, and `--remove-signatures`, and never `--insecure-policy`.

The layout that skopeo writes then holds no signature (2.10). The server cannot check again from that layout.
It still hashes every blob against the digest of the mount, as it does for every layout.

Nothing of this section was run, because skopeo is not installed here.

## 3. What a check in Rust needs

The check of the old format takes four steps: read the key from PEM, decode the signature from base64, check the
ECDSA signature over the payload, and compare the digest in the payload with the digest of the mount.

| # | Fact | Where | Mark |
|---|---|---|---|
| 3.1 | The workspace names `sha2` 0.11.3 and `base64` 0.23.1 | `Cargo.toml` | Source |
| 3.2 | `Cargo.lock` holds `aws-lc-rs` 1.20.0. The workspace does not name it: it arrives through `rustls`, `ureq`, `jsonwebtoken`, and `rustls-webpki` | `Cargo.lock`, `Cargo.toml` | Source |
| 3.3 | `Cargo.lock` holds `ring` 0.17.14, through `rustls-webpki` only. Nothing in the workspace names it | `Cargo.lock` | Source |
| 3.4 | `Cargo.lock` holds none of `p256`, `ecdsa`, `ed25519`, `ed25519-dalek`, `elliptic-curve`, `spki`, `pkcs8`, `der`, and `pem-rfc7468` | `Cargo.lock` | Source |
| 3.5 | `aws-lc-rs` checks `ECDSA_P256_SHA256_ASN1`, and takes the public key as a `SubjectPublicKeyInfo` in DER or as a point | `parse_ec_public_key` in `src/ec/encoding.rs`, and `src/signature.rs`, of aws-lc-rs 1.20.0 | Source |
| 3.6 | `aws-lc-rs` also checks Ed25519 and RSA with PKCS#1 v1.5 | `src/signature.rs` | Source |
| 3.7 | `aws-lc-rs` does not read PEM. The body of a PEM file is base64, which the `base64` crate of the workspace decodes | `src/signature.rs` | Source |
| 3.8 | `aws-lc-rs` builds C code. The program already holds it wherever `https` or `auth` is built. With `content-oci` alone it would be new in the program | `Cargo.toml` of the crates | Source |
| 3.9 | `p256` 0.14.0 is pure Rust, under Apache-2.0 or MIT. It would add about eight packages to the lock file | crates.io | Documentation |
| 3.10 | The `sigstore` crate 0.16.0 has 45 direct dependencies, with `tokio` and `x509-cert` among them | crates.io | Documentation |
| 3.11 | A check of the new format also needs the DSSE form and the JSON of a bundle. Both can be read with `serde_json` and `base64`. No code for it was written | The Sigstore bundle format | Not verified |

What it means: a check of the old format with a P-256 key needs no package that is new to the lock file. The
crate would name `aws-lc-rs` and `base64`, which the design already expects.

## 4. Whether a failed sign-in can show a secret

| # | Fact | Where | Mark |
|---|---|---|---|
| 4.1 | skopeo prints an error as one line, `Error: ...`, on standard error | `skopeo:cmd/skopeo/main.go` | Source |
| 4.2 | The error holds text that the registry sent: the `message` and `details` of its JSON errors, the `error_description` of its `WWW-Authenticate` header in full, or the first 50 characters of another body | `registryHTTPResponseToError` in `image:docker/errors.go`, `image:docker/distribution_error.go` | Source |
| 4.3 | skopeo adds no credential to an error. A hostile or faulty registry could send back what it was sent, and that would be printed | The same files | Source |
| 4.4 | With `--debug`, skopeo logs no `Authorization` header and no token. It does log the address of the token request, which holds `account=USERNAME` | `getBearerToken` in `image:docker/docker_client.go` | Source |
| 4.5 | These keep a credential out of the arguments: `--authfile FILE`, `--src-authfile FILE`, and the variable `REGISTRY_AUTH_FILE` | `skopeo:cmd/skopeo/utils.go` | Source |
| 4.6 | These put a credential into the arguments, where other users of the computer can read it: `--creds`, `--src-creds`, `--src-username` with `--src-password`, and `--src-registry-token` | The same file | Source |

What it means: a secret can reach the output of skopeo only through text from the registry, and a user name can
with `--debug`. Requirement 4.6 already answers both: the server keeps nothing that skopeo prints. The server
must also never pass `--debug`, and must pass only `--authfile`. The test of task 3.4 with a stand-in program
that prints a marked secret stays necessary.

## Decisions for the owner

Each decision lists the recommended option first.

### D1. Which signature format the server reads

1. **The old format only: the `.sig` tag with a simple signing payload (recommended).** It is the only format
   that skopeo checks (2.1), and the only one with a settled place in a layout (1.23). The cost: a signer with
   cosign 3 must give two options that cosign marks as deprecated (1.1, 1.3). The how-to page has to say so.
2. The new bundle format only. It is the default of cosign 3. skopeo cannot check it, so requirement 5.3 could
   not be met as written, and the server would need its own check for a registry too.
3. Both. That is twice the code that parses input from outside, for a first version.

### D2. Which key types

1. **ECDSA P-256 only (recommended).** It is what `cosign generate-key-pair` makes (1.13). Any other key is
   refused with an error that names the type.
2. ECDSA P-256, Ed25519, and RSA, which is what skopeo accepts (2.5). `aws-lc-rs` can check all three (3.6). Each
   type needs tests of its own.

### D3. Who checks a layout

1. **The server's own check for a local layout, and skopeo's check for a registry (recommended).** This is what
   requirements 5.1 and 5.3 say. The server looks in the layout for the entry of the kind
   `dev.cosignproject.cosign/sigs` (1.22), checks each layer's signature against the key, and compares the digest
   in the payload with the digest of the mount. A registry source with a key but without a policy file is
   refused, because the layout that skopeo writes holds no signature to check again (2.10).
2. skopeo for both, with `skopeo copy oci:... oci:...` for a layout. Then a local layout needs skopeo too, which
   breaks requirement 2.1. Whether the `oci:` source of skopeo reads such signatures at all was not checked.
3. The server's own check for both. Then the fetch must also bring the signature, which `skopeo copy` to `oci:`
   cannot do (2.10).

### D4. Whether a new package is acceptable

1. **No package that is new to the lock file: name `aws-lc-rs` and `base64` in the crate (recommended).** Both
   are in `Cargo.lock` (3.1, 3.2), and the design expects `aws-lc-rs`. The cost: a program with `content-oci`
   alone now builds C code (3.8). Requirement 8.5 should be tested again for it, in the `scratch` image.
2. `p256`, in pure Rust. About eight new packages, each to pass `cargo deny` (3.9). The `scratch` build stays
   free of C code.
3. The `sigstore` crate. Too heavy for one check (3.10).

### D5. What the repository name in the payload must be

The payload names a repository (1.9). skopeo compares it with the source by default (2.4). A layout has no
repository.

1. **For a layout, check the digest and the type, and ignore the repository name (recommended).** The key and
   the digest say who signed what. The reference page says that the name is not checked.
2. A new key of a mount, such as `signed-as=REPOSITORY`, which the payload must match. That is a new key in
   ADR-012.

### D6. What proves the format before the code is written

1. **Run the missing test first, as the first step of task 3.2 (recommended).** On a computer with a local
   registry: sign with cosign 3.1.7 in the old format, run `cosign save --dir`, and keep the `index.json` and
   the signature manifest as the model for invented fixtures. That settles 1.24 and confirms 1.22 and 1.23.
2. Build from the source reading alone, and let the test of task 3.4 in `just gate` find a difference.

## What the owner decided

The owner took the recommended option of each decision, before task 3.2 was built.

| Decision | Choice |
|---|---|
| D1 | The older format with a simple signing payload only |
| D2 | ECDSA P-256 keys only |
| D3 | The crate's own check for a local layout, and skopeo's check for a registry |
| D4 | The crate names `aws-lc-rs` and `base64`. The lock file gained no package |
| D5 | The digest and the type of the payload are checked. The repository name is not |
| D6 | The test was run first, with cosign 3.1.7, skopeo 1.25.2, and a registry on the computer of the build. The layout that `cosign save --dir` wrote is the fixture of task 3.2, and skopeo fetched the signed artifact |

The [design](design.md#signatures) holds what was built from them.

## What was not verified

- Nothing was fetched from a registry, and no layout was saved, so sections 1 (from 1.21 on) and 2 rest on
  the source and were not run.
- skopeo is not installed here. None of its behaviour was run.
- Fact 1.24: what `cosign save` leaves in `index.json` for the new format.
- Fact 3.11: the exact steps of a check of the new format.
- Whether the `oci:` source of skopeo reads a signature of a layout (option 2 of D3).
- The counts of packages in 3.9 and 3.10 come from crates.io, and were not built.
- The Sigstore bundle specification and `containers/common` were not read.
