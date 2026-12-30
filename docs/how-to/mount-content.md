---
diataxis_type: how-to
---

# Mount content

The server can serve files that are not built into it. They live in an image of their own, which holds
only files, so you can sign, approve, and roll back the content apart from the program.
[Content in an image](../explanation/content-in-an-image.md) says why.
<!-- only: template -->
If you have never done this, [ship your first content image](../tutorials/first-content-image.md) step by step.
<!-- end: template -->

## Prepare the folder

The folder `content` has one folder for each kind of content, and nothing else.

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

The folder `content` in this repository holds samples. Replace them with your own, and keep at
least one file: the checks need the folder, and Git keeps no empty one.
<!-- only: stdio -->
`just check` fails when a file there cannot be served.
<!-- end: stdio -->

<!-- only: template -->
In this repository, add `--features skills` to `cargo run`, because the samples include a skill and that feature is off
by default.
<!-- end: template -->

Try it without an image:

<!-- only: stdio -->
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
With the feature `input` it also needs a key. See [Serve clients over HTTP](serve-over-http.md#try-it-on-this-computer).
<!-- end: input -->
<!-- only: server-card -->
With the feature `server-card` it also needs `--public-url http://localhost:8080/mcp`.
<!-- end: server-card -->
<!-- end: http -->

## Build the image

You need Docker's containerd image store, which new installations of Docker Engine 29 use. An older installation that was
upgraded [has to turn it on](https://docs.docker.com/engine/storage/containerd/). Without it, Docker cannot build for several kinds of processor at once.

1. Build it. It holds the files and nothing else. Name each kind of processor that will mount it, because a platform
   refuses an image that is marked only for another one:

   ```bash
   docker build --platform linux/amd64,linux/arm64 --file content.Dockerfile \
     --tag registry.example.com/team/content:1.0.0 content
   ```

2. Push it, and note the digest that Docker shows, which starts with `sha256:`:

   ```bash
   docker push registry.example.com/team/content:1.0.0
   ```

<!-- only: template -->
In this repository, the server needs the feature `skills` for these samples too. Build its image with
`--build-arg FEATURES=` and a list that has `skills`, such as `stdio,tools,resources,prompts,skills`. To serve
over HTTP, write `http` in place of `stdio`.
<!-- end: template -->

A tag can be moved to other content. A digest cannot, so use the digest wherever you mount the image.

## Mount it in Docker

This needs the containerd image store too. Docker does not download an image to mount it, so pull it first:

```bash
IMAGE=registry.example.com/team/content@sha256:<digest>
docker pull "$IMAGE"
```

<!-- only: stdio -->
Then mount it, and name the folder:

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

## Mount it in Kubernetes

Image volumes are stable since Kubernetes 1.36. In versions 1.31 to 1.35, check that your cluster has them
turned on. The mount is always read-only.

In place of `<transport>`, write the transport and its options, each in quotes. `stdio` also needs `stdin: true`.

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

A ConfigMap does not work, because Kubernetes mounts its files as symbolic links.

To ship each kind of content separately, mount an image for each one, such as one at
`/content/resources`.

## When a file cannot be served

The server reads everything when it starts. If a file cannot be served, it stops and names each one with
the reason. It refuses:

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

To start anyway, add `--skip-bad-content`. A file that cannot be served is left out, and what
`resources.toml` says wrongly is not used.
<!-- only: skills -->
If one file of a skill cannot be served, the whole skill is left out.
<!-- end: skills -->
The log then says how many problems of each kind there were.

The server holds all of the content in memory. To change it, start a new container.
