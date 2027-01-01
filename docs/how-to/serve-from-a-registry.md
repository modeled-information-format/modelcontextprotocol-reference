---
id: 94381ae7-8e7e-4651-ad5c-f28f970ca90e
type: procedural
created: '2026-12-31T23:50:00Z'
modified: '2026-12-31T23:50:00Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to serve an artifact from a registry"
description: "Let the server fetch an OCI artifact from a registry that you allow, pinned by its digest, and check its signature."
tags:
  - how-to
  - mcp
  - mounts
  - oci
  - registry
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-31T23:50:00Z'
  recordedAt: '2026-12-31T23:50:00Z'
relationships:
  - type: relates-to
    target: /reference/mounts.md
  - type: relates-to
    target: /how-to/run-in-a-container.md
  - type: relates-to
    target: /reference/errors.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "How to serve an artifact from a registry"
  entity_type: how-to-guide
---

# How to serve an artifact from a registry

Do this to serve content from an OCI artifact that is in a registry, when no platform mounts it for you and you
do not want to copy a layout folder to the computer yourself. The server fetches the artifact when it starts.

## Prerequisites

- This project, and a terminal in its root folder
- The feature `content-oci-fetch`, and the feature of each kind of content that the artifact holds: `prompts`,
  `resources`, or `skills`
- The program [skopeo](https://github.com/containers/skopeo), version 1.25 or later, on the `PATH`
- An artifact in a registry, and its digest. These steps use `registry.example/team/handbook`
- For a signature: the public key of a key pair that [cosign](https://docs.sigstore.dev/cosign/) made, and an
  artifact that was signed with `cosign sign --key` in the older format, as
  [Mounts](../reference/mounts.md#signatures) describes

## Serve it

1. Keep the digest of the artifact in a variable.

   ```sh
   DIGEST="$(skopeo inspect --format '{{.Digest}}' docker://registry.example/team/handbook:1.0.0)"
   echo "$DIGEST"
   ```

   The output is `sha256:` and 64 digits. It is what you approve.

2. Start the server with a mount that names the registry, the repository, and the digest, and allow the registry.

   ```sh
   cargo run -- stdio \
       --mount "type=oci,source=registry.example/team/handbook@$DIGEST,domain=handbook" \
       --mount-registry registry.example
   ```

   <!-- only: template -->
   In this repository, add `--features content-oci-fetch,skills` to `cargo run`: both features are off by default,
   and the samples include a skill.
   <!-- end: template -->

3. Read the log on standard error. One line says that the artifact is loaded:

   ```json
   {"at":"2026-12-31T19:00:00Z","level":"info","event":"mount_loaded","domain":"handbook","digest":"sha256:…","prompts":1,"resources":3,"skills":2}
   ```

4. Stop the server with Ctrl-C.

If the server stops with an error instead, [Errors](../reference/errors.md) lists what to do for each type. The
error never repeats what skopeo printed. To see it, run the same `skopeo copy` yourself.

## Log in to a private registry

1. Let skopeo write a file of credentials.

   ```sh
   skopeo login --authfile auth.json registry.example
   ```

2. Let only your own user read it.

   ```sh
   chmod 600 auth.json
   ```

3. Add the file to the command of the server.

   ```sh
   --mount-auth-file "$PWD/auth.json"
   ```

## Require a signature

1. Name your public key in the mount, with its full path.

   ```sh
   cargo run -- stdio \
       --mount "type=oci,source=registry.example/team/handbook@$DIGEST,domain=handbook,key=/keys/cosign.pub" \
       --mount-registry registry.example
   ```

The server now starts only if the key signed the artifact. It writes the signature policy for skopeo from the
key, and uses no policy of yours for this mount.

## Let a client mount from the registry

1. Allow the repository as a source for run time, beside the registry, and name your public key.

   ```sh
   cargo run -- stdio \
     --allow-writes --audit-file audit.jsonl \
     --allow-runtime-mounts \
     --runtime-source registry.example/team \
     --runtime-key "$PWD/cosign.pub" \
     --mount-registry registry.example
   ```

   The server starts only with `--runtime-key` or with a signature policy of your own in `--mount-policy`.

2. Let the client call the tool `mount_artifact` with the source `registry.example/team/handbook@$DIGEST` and a
   new domain.

The server fetches the artifact, checks its signature under your key, and serves it under the new domain until
it stops. [Mounts](../reference/mounts.md#from-a-registry-at-run-time) has the rules.

## Serve it from a container

The image of the program alone holds no skopeo. A second image adds the program to the official image of skopeo.

1. Build the image of the program with the feature, as [Run the server in a container](run-in-a-container.md)
   describes.

   ```sh
   docker build --build-arg FEATURES=stdio,resources,prompts,skills,content-oci-fetch --tag mcpref .
   ```

2. Build the second image from it.

   ```sh
   docker build --file fetch.Dockerfile --build-arg SERVER=mcpref --tag mcpref-fetch .
   ```

3. Run it with a folder in memory for the fetch, and with the network.

   ```sh
   docker run --rm --interactive --read-only --cap-drop ALL --security-opt no-new-privileges \
       --tmpfs /tmp mcpref-fetch \
       stdio --mount "type=oci,source=registry.example/team/handbook@$DIGEST,domain=handbook" \
       --mount-registry registry.example
   ```

4. For a signature, add the key as a read-only volume, and name it in the mount as in
   [Require a signature](#require-a-signature).

   ```sh
   --volume "$PWD/cosign.pub:/keys/cosign.pub:ro"
   ```

   The policy of this image accepts an artifact without a signature. So a mount without a `key` is served
   unsigned, unless you give a policy of your own with `--mount-policy`.

The checks of this project do not build or scan the second image. Scan it with the scanner that you use for your
other images before you run it.

The server now serves the content of the artifact under the domain `handbook`: a resource as
`content:///handbook/PATH`, a prompt as `handbook_NAME`, and a skill as `skill://handbook/NAME/SKILL.md`.
[Mounts](../reference/mounts.md#a-registry-as-the-source) lists every option of the fetch.
