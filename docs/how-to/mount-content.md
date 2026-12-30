---
id: 2d9fe209-ffd5-4bef-af50-37e7c94acd66
type: procedural
created: '2026-12-29T15:11:23Z'
modified: '2026-12-30T03:33:55Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "How to mount content"
description: "Serve files from an image of their own."
tags:
  - how-to
  - mcp
  - mount-content
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /explanation/content-in-an-image.md
  - type: relates-to
    target: /tutorials/first-content-image.md
  - type: relates-to
    target: /how-to/run-in-a-container.md
  - type: relates-to
    target: /how-to/serve-over-http.md
  - type: relates-to
    target: /reference/logs.md
  - type: relates-to
    target: /reference/errors.md
  - type: relates-to
    target: /reference/command-line.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "How to mount content"
  entity_type: how-to-guide
---

# How to mount content

Do this to serve files that are not built into the server, and to change them without a new build of the program. The files
live in an image of their own. [Why content travels in an image of its own](../explanation/content-in-an-image.md) says why.
<!-- only: template -->
If you have never done this, [ship your first content image](../tutorials/first-content-image.md) step by step.
<!-- end: template -->

## Prerequisites

- This project, and a terminal in its root folder
- Rust, as [CONTRIBUTING.md](../../CONTRIBUTING.md) lists it, to try the content without an image
- Docker with the containerd image store, which new installations of Docker Engine 29 use. An older installation that was
  upgraded [has to turn it on](https://docs.docker.com/engine/storage/containerd/)
- An image of the server, as [Run the server in a container](run-in-a-container.md) builds it
- A registry that you may push to
- For Kubernetes, a cluster with image volumes. They are stable since Kubernetes 1.36. In versions 1.31 to 1.35, check that
  your cluster has them turned on

## Prepare the folder

1. Replace the samples in the folder `content` with your own files. Keep at least one file: the checks need the folder,
   and Git keeps no empty one.
2. Put each kind of content into its own folder, and nothing else at the top of `content`.
3. Give the files the form of their kind, as described here:

<!-- only: resources -->
**Resources.** Every file in `resources` becomes a resource, with an address such as
`content:///guides/start.md`. To give a file a title, a description, or another type, name it in
`resources/resources.toml`:

```toml
[files."guides/start.md"]
title = "Start"
description = "The first steps"
type = "text/markdown"

# One entry for several files. {topic} stands for one part of a path.
[templates."guides/{topic}.md"]
title = "Guides"
```
<!-- end: resources -->

<!-- only: prompts -->
**Prompts.** Every Markdown file in `prompts` becomes a prompt with the name of the file. The header lists
its arguments, and the text has a place for each one:

```markdown
---
title: Explain a topic
description: Asks for a short explanation
arguments:
  - name: topic
    description: What to explain
    required: true
    suggestions: [prompts, resources]
---
Explain {{topic}} in five sentences.
```

A value goes in as it is, and is never read for places itself. An argument that is not `required` leaves
nothing when it is not given. Braces around anything but a name, as in `${{ github.ref }}`, are ordinary text.
<!-- end: prompts -->
<!-- only: completion -->

The server offers the `suggestions` while a person types. Any other value is accepted too.
<!-- end: completion -->

<!-- only: skills -->
**Skills.** Every folder below `skills` with a `SKILL.md` becomes a skill: steps that a model follows, with the
files that it needs for them. The header needs a `name`, which is also the name of the folder, and a
`description` of what the skill does and when to use it:

```markdown
---
name: review-text
description: Reviews a text against the style guide. Use when someone asks for a review of a document.
---
Read the text, and compare it with [the style guide](references/style.md).
```

A client finds the skill as `skill://review-text/SKILL.md`, and loads the other files only when it needs them. It
asks the person before it uses one. Skills can also be in folders of their own, such as
`skills/billing/refunds/SKILL.md`. The [specification of Agent Skills](https://agentskills.io/specification) lists
the other fields of the header.
<!-- end: skills -->

### Try it without an image

<!-- only: template -->
In this repository, add `--features skills` to `cargo run`, because the samples include a skill and that feature is off
by default.
<!-- end: template -->

1. Start the server with the folder.
   <!-- only: stdio -->
   Over standard input and output:

   ```bash
   cargo run -- stdio --content content
   ```

   <!-- end: stdio -->
   <!-- only: http -->
   For a server over HTTP:

   ```bash
   cargo run --features http -- http --content content
   ```

   <!-- only: input -->
   With the feature `input` it also needs a key. See
   [Serve clients over HTTP](serve-over-http.md#try-it-on-this-computer).
   <!-- end: input -->
   <!-- only: server-card -->
   With the feature `server-card` it also needs `--public-url http://localhost:8080/mcp`.
   <!-- end: server-card -->
   <!-- end: http -->
2. Look for the event `server_started` in the [log](../reference/logs.md). It is there only if the server can serve every
   file.
   <!-- only: http -->
   Over HTTP, clients can connect once the event `http_listening` follows.
   <!-- end: http -->
   <!-- only: stdio -->
   `just check` also fails when a file in `content` cannot be served.
   <!-- end: stdio -->

## Build the image

1. Build it. Name each kind of processor that will mount it.
   [Why text needs a processor](../explanation/content-in-an-image.md#why-text-needs-a-processor) says why:

   ```bash
   docker build --platform linux/amd64,linux/arm64 --file content.Dockerfile \
     --tag registry.example.com/team/content:1.0.0 content
   ```

2. Push it, and note the digest that Docker shows, which starts with `sha256:`:

   ```bash
   docker push registry.example.com/team/content:1.0.0
   ```

3. Use this digest, and not the tag, wherever you mount the image. A tag can be moved to other content.

<!-- only: template -->
In this repository, the server needs the feature `skills` for these samples too. Build its image with
`--build-arg FEATURES=` and a list that has `skills`, such as `stdio,tools,resources,prompts,skills`. To serve
over HTTP, write `http` in place of `stdio`.
<!-- end: template -->

## Mount it in Docker

1. Pull the image, with the digest in place of `<digest>`. Docker does not download an image to mount it:

   ```bash
   IMAGE=registry.example.com/team/content@sha256:<digest>
   docker pull "$IMAGE"
   ```

2. Start the server with the image mounted, and name the folder.
   <!-- only: stdio -->
   Over standard input and output:

   ```bash
   docker run --rm --interactive --read-only --cap-drop ALL \
     --security-opt no-new-privileges --network none \
     --mount "type=image,source=$IMAGE,destination=/content" \
     mcpref stdio --content /content
   ```

   <!-- end: stdio -->
   <!-- only: http -->
   For a server over HTTP, use the [command for the network](serve-over-http.md#run-it-in-a-container). Before the
   name of the image, add `--mount "type=image,source=$IMAGE,destination=/content"`, and at the end,
   `--content /content`.
   <!-- end: http -->
3. Look for the event `server_started` in the log. The server has accepted your files, and serves them.
   <!-- only: http -->
   Over HTTP, wait for the event `http_listening` too. Without it, the server stopped for another reason.
   <!-- end: http -->

## Mount it in Kubernetes

1. Write this pod, with your own images and their digests:

   ```yaml
   apiVersion: v1
   kind: Pod
   metadata:
     name: mcpref
   spec:
     containers:
       - name: server
         image: registry.example.com/team/mcpref@sha256:<digest>
         args: ["<transport>", "--content", "/content"]
         securityContext:
           readOnlyRootFilesystem: true
           allowPrivilegeEscalation: false
           capabilities:
             drop: ["ALL"]
         volumeMounts:
           - name: content
             mountPath: /content
     volumes:
       - name: content
         image:
           reference: registry.example.com/team/content@sha256:<digest>
           pullPolicy: IfNotPresent
   ```

2. In place of `<transport>`, write the transport and its options, each in quotes. `stdio` also needs `stdin: true`.
3. To ship each kind of content separately, mount an image for each one, such as one at `/content/resources`.
4. Create the pod, and look for the event `server_started` in its log. The server has accepted your files, and serves them.
   <!-- only: http -->
   Over HTTP, wait for the event `http_listening` too. Without it, the server stopped for another reason.
   <!-- end: http -->

Do not use a ConfigMap. Kubernetes mounts its files as symbolic links, which the server refuses.

## When a file cannot be served

The server then stops with the problem [`content-invalid`](../reference/errors.md#content-invalid).

1. Read the message on standard error. It names each file with the reason.
2. Correct each file, and start the server again.
3. To start without these files instead, add `--skip-bad-content`. A file that cannot be served is left out, and what
   `resources.toml` says wrongly is not used. The log then says how many problems of each kind there were, in the event
   `content_skipped`.
<!-- only: skills -->

If one file of a skill cannot be served, `--skip-bad-content` leaves out the whole skill.
<!-- end: skills -->

The server refuses:

- a symbolic link, a special file such as a pipe, and a file or folder whose name starts with a dot, has a control
  character, or is not UTF-8;
- anything at the top of the folder that it has no use for, such as a folder with a misspelled name, or
  one for a feature that is not built in;
<!-- only: prompts -->
- a file in `prompts` that does not end in `.md`, that is in a folder of its own, or whose name has anything
  but letters, digits, `-`, `_`, and `.`;
- a prompt that is not UTF-8, with a mistake in its header, with no text, or whose header and text name different arguments;
<!-- end: prompts -->
<!-- only: resources -->
- a `resources.toml` that is not UTF-8, or has a mistake, such as a file that does not exist;
<!-- end: resources -->
<!-- only: skills -->
- a skill whose `SKILL.md` is not UTF-8, or with a mistake in its header, a name that is not that of its folder, more than 512 files, or more than
  16 MiB;
- a file in `skills` that belongs to no skill;
<!-- end: skills -->
- a file that this user may not read.

To change the content later, build a new image and start a new container with its digest.
[Command line](../reference/command-line.md) describes the options for content.
