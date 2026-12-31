---
id: 4cd60029-6c30-4b45-957b-dc9ed287d579
type: procedural
created: '2026-12-31T19:00:00Z'
modified: '2026-12-31T19:00:00Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to serve a local layout"
description: "Serve an OCI artifact from a layout folder, pinned by its digest."
tags:
  - how-to
  - mcp
  - mounts
  - oci
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-31T19:00:00Z'
  recordedAt: '2026-12-31T19:00:00Z'
relationships:
  - type: relates-to
    target: /reference/mounts.md
  - type: relates-to
    target: /how-to/mount-content.md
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
  name: "How to serve a local layout"
  entity_type: how-to-guide
---

# How to serve a local layout

Do this to serve content from an OCI artifact on a platform that cannot mount an image as a folder. The artifact
is in a layout folder on the same computer, and the server serves it only if it has the digest that you name.

## Prerequisites

- This project, and a terminal in its root folder
- The feature `content-oci`, and the feature of each kind of content that the artifact holds: `prompts`,
  `resources`, or `skills`
- Docker with Buildx, to make the layout
- The folder `content`, filled as [Mount content](mount-content.md#prepare-the-folder) describes

## Make the layout

1. Build the content into an archive in the OCI layout.

   ```sh
   docker buildx build --provenance=false --file content.Dockerfile \
       --output type=oci,dest=handbook.tar content
   ```

2. Unpack the archive into a folder.

   ```sh
   mkdir handbook
   tar -xf handbook.tar -C handbook
   ```

3. Read the digest of the artifact from the index of the layout.

   ```sh
   DIGEST="$(grep -o 'sha256:[0-9a-f]*' handbook/index.json | head -1)"
   echo "$DIGEST"
   ```

   The output is `sha256:` and 64 digits. Keep it with the layout: it is what you approve.

## Serve it

1. Start the server with a mount that names the folder, the digest, and a domain.

   ```sh
   cargo run -- stdio \
       --mount "type=oci,source=$PWD/handbook@$DIGEST,domain=handbook"
   ```

   <!-- only: template -->
   In this repository, add `--features content-oci,skills` to `cargo run`: both features are off by default, and
   the samples include a skill.
   <!-- end: template -->

2. Read the log on standard error. One line says that the artifact is loaded:

   ```json
   {"at":"2026-12-31T19:00:00Z","level":"info","event":"mount_loaded","domain":"handbook","digest":"sha256:…","prompts":1,"resources":3,"skills":2}
   ```

3. Stop the server with Ctrl-C.

If the server stops with an error instead, the message names the mount or the file. [Errors](../reference/errors.md)
lists what to do for each type.

## Serve it from a container

1. Build an image of the server with the feature, as [Run the server in a container](run-in-a-container.md)
   describes, and name the features yourself.

   ```sh
   docker build --build-arg FEATURES=stdio,resources,prompts,skills,content-oci --tag mcpref .
   ```

2. Let the user of the container read the layout.

   ```sh
   chmod -R a+rX handbook
   ```

3. Run the image with the layout as a read-only folder.

   ```sh
   docker run --rm --interactive --read-only --cap-drop ALL --network none \
       --volume "$PWD/handbook:/layout:ro" mcpref \
       stdio --mount "type=oci,source=/layout@$DIGEST,domain=handbook"
   ```

The server now serves the content of the layout under the domain `handbook`: a resource as
`content:///handbook/PATH`, a prompt as `handbook_NAME`, and a skill as `skill://handbook/NAME/SKILL.md`.
[Mounts](../reference/mounts.md) lists every key, the variables, the file of mounts, and the limits.
