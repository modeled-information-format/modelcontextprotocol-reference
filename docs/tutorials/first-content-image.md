---
diataxis_type: tutorial
title: Ship skills and resources in an image
description: Write a skill and a resource, build them into an OCI image, publish it, mount it into a server, and change it safely.
---

# Ship skills and resources in an image

In this tutorial you make the content for a bakery's server: a page with its opening hours, and a skill that plans an
order. You put both into an image in the format of the Open Container Initiative (OCI), which Docker and Kubernetes use, publish it to a registry on your own computer, and mount it into the server. At
the end you publish a new version, and go back to the old one, without building the server again.

You need:

- [Rust](https://rustup.rs), Node 22 or later, and `cargo-generate` 0.26 or later;
- Docker Engine 29 or later, with the containerd image store, the part of Docker that can mount images. `docker info` then
  shows `io.containerd.snapshotter.v1` below `Storage Driver`;
- for the last look, [Claude Code](https://code.claude.com/docs).

Every command runs in the folder of the project, unless a step says otherwise. The digests and sizes that you see will
differ from the ones here.

## 1. Make the server

```bash
cargo generate --git https://github.com/modeled-information-format/modelcontextprotocol-reference \
  --silent --allow-commands --name bakery \
  -d description="Helps a bakery" -d namespace=com.example -d features=stdio,resources,skills
cd bakery
docker build --tag bakery .
docker image ls bakery
```

The list of files marked `Skipped` is expected. The build takes a while the first time. The last command shows `bakery` in a list: you now have an image with the program and nothing else.
It knows nothing about bread, and that stays so: all of the bread goes into a second image.

The project comes with samples. Take them away, to make room for your own content:

```bash
rm -r content/resources/guides content/skills/choose-content
```

## 2. Write a resource

A resource is something to read. Create `content/resources/shop/opening-hours.md` with this text:

```markdown
# Opening hours

- Tuesday to Friday: 7:00 to 18:00
- Saturday: 7:00 to 13:00
- Sunday and Monday: closed
```

The path becomes the address, `content:///shop/opening-hours.md`. A client also shows a title, which you give in another file.
Replace everything in `content/resources/resources.toml` with this:

```toml
[files."shop/opening-hours.md"]
title = "Opening hours"
description = "When the bakery is open"
```

## 3. Write a skill

A skill is a set of steps that a model follows. It has a folder of its own. Create `content/skills/plan-order/SKILL.md` with
this text:

```markdown
---
name: plan-order
description: Plans when to start baking for an order. Use when someone asks for bread at a certain time.
---

# Plan an order

1. Ask for the kind of bread and the time of collection, unless both are clear.
2. Look up how long the bread takes in [the list of times](references/times.md).
3. Count back from the time of collection, and add 30 minutes for cooling.
4. Answer with the time to start. If it is before 4:00, offer a later collection.
```

The `description` matters most: a client shows it to the model, which decides from it whether the skill fits. The rest is
read only when it does.

The skill refers to a list, so that the steps stay short. Create `content/skills/plan-order/references/times.md` with this text:

```markdown
# Times from start to oven door

| Bread | Hours |
|---|---|
| Rolls | 3 |
| Wheat bread | 5 |
| Rye bread | 16 |
```

Your folder now looks like this:

```text
content
├── resources
│   ├── resources.toml
│   └── shop
│       └── opening-hours.md
└── skills
    └── plan-order
        ├── SKILL.md
        └── references
            └── times.md
```

## 4. Look at it as a client does

Before you build an image, see whether the server accepts the folder. For that you need a small client. Create
`ask.mjs` with this text:

```js
// Sends one request to a server, and shows the answer.
// usage: node ask.mjs METHOD URI COMMAND...      URI is - for a list
import { spawnSync } from 'node:child_process';

const [method, uri, command, ...options] = process.argv.slice(2);
const _meta = {
  'io.modelcontextprotocol/protocolVersion': '2026-07-28',
  'io.modelcontextprotocol/clientInfo': { name: 'ask', version: '1' },
  'io.modelcontextprotocol/clientCapabilities': {},
};
const params = uri === '-' ? { _meta } : { uri, _meta };
const input = `${JSON.stringify({ jsonrpc: '2.0', id: 1, method, params })}\n`;
const run = spawnSync(command, options, { input, encoding: 'utf8' });
if (run.status !== 0) {
  console.error(run.stderr || String(run.error));
  process.exit(1);
}
const { result, error } = JSON.parse(run.stdout);
const parts = result?.resources ?? result?.skills ?? result?.contents;
for (const part of parts ?? [error]) console.log(part.text ?? part);
```

Start the server on the folder, and ask it for its skills:

```bash
cargo build
node ask.mjs skills/list - target/debug/bakery stdio --content content
```

You see your skill, with each of its files:

```text
{
  uri: 'skill://plan-order/SKILL.md',
  frontmatter: {
    name: 'plan-order',
    description: 'Plans when to start baking for an order. Use when someone asks for bread at a certain time.'
  },
  resources: [
    {
      uri: 'skill://plan-order/SKILL.md',
      digest: 'sha256:0e33fecd446ad89aef1df817eddf6d650ba15f47fcbf2f0e1696aba875a6d87d',
      size: 466
    },
    {
      uri: 'skill://plan-order/references/times.md',
      digest: 'sha256:70cb18c31cc7b3f871d804c2043fab00a09eeb7b483609d69413310f1aeb0ead',
      size: 114
    }
  ]
}
```

Now read the opening hours:

```bash
node ask.mjs resources/read content:///shop/opening-hours.md target/debug/bakery stdio --content content
```

You see the text of your file.

## 5. Make a mistake on purpose

Give the folder of the skill a wrong name, and ask again:

```bash
mv content/skills/plan-order content/skills/plan-orders
node ask.mjs skills/list - target/debug/bakery stdio --content content
```

The server does not start. Somewhere in its answer it says why:

```text
skills/plan-orders/SKILL.md: its name is 'plan-order', and has to be that of its folder
```

It would say the same in a container, but there it takes longer to find out. Put the name back:

```bash
mv content/skills/plan-orders content/skills/plan-order
```

## 6. Start a registry

A registry keeps images, and hands them to whoever may have them. Yours runs on this computer, and only this computer can
reach it:

```bash
docker run --detach --name bakery-registry --publish 127.0.0.1:5001:5000 registry:3
```

Docker shows a long number, the ID of the container. Its name is `bakery-registry`.

## 7. Build the content image

The project has a second Dockerfile for content, `content.Dockerfile`. Apart from comments it has two lines:

```dockerfile
FROM scratch
COPY --chmod=755 . /
```

`FROM scratch` starts with nothing, and `COPY` adds your files. The last word of the next command, `content`, is the folder
that they come from:

```bash
docker build --platform linux/amd64,linux/arm64 --file content.Dockerfile \
  --tag localhost:5001/bakery-content:1.0.0 content
```

The name says where the image will live: the registry at `localhost:5001`, the repository `bakery-content`, and the tag
`1.0.0`. With `--platform`, computers with either kind of processor can fetch it.

Publish it:

```bash
docker push localhost:5001/bakery-content:1.0.0
```

The last line starts with `1.0.0: digest: sha256:`. That long number is the digest, and you need it soon.

## 8. Look inside

See what you published:

```bash
docker buildx imagetools inspect localhost:5001/bakery-content:1.0.0
```

The first lines are about the whole image:

```text
Name:      localhost:5001/bakery-content:1.0.0
MediaType: application/vnd.oci.image.index.v1+json
Digest:    sha256:30f9cdc4a8db7d7ad81d344d1b2b28e1e86d1cc2e662d766c65b04cd5014904c
```

Below them is one entry for `linux/amd64` and one for `linux/arm64`. The entries for `unknown/unknown` say how the image was
built. [Content in an image](../explanation/content-in-an-image.md) explains all of these parts.

Now look at the files, as a container sees them. The small image `busybox` has a program that lists files:

```bash
docker run --rm --mount type=image,source=localhost:5001/bakery-content:1.0.0,destination=/content \
  busybox:1.37 find /content -type f
```

You see your four files, and no other:

```text
/content/skills/plan-order/SKILL.md
/content/skills/plan-order/references/times.md
/content/resources/shop/opening-hours.md
/content/resources/resources.toml
```

## 9. Pin the digest

A tag is a label that can be moved to another image. The digest is computed from the content, so it always means exactly
this one. Keep the address with the digest in a file, and fetch that image:

```bash
echo "localhost:5001/bakery-content@$(docker buildx imagetools inspect \
  localhost:5001/bakery-content:1.0.0 --format '{{.Manifest.Digest}}')" > approved.txt
cat approved.txt
docker pull "$(cat approved.txt)"
```

You see the address with `@sha256:` in place of the tag. Docker needs the `pull`, because it does not fetch an image only to
mount it.

## 10. Mount it into the server

This is the command that a client will use to start your server. Create `serve.sh` with this text:

```bash
#!/usr/bin/env bash
# Starts the bakery's server with the approved content.
image="$(cat "$(dirname "$0")/approved.txt")"
exec docker run --rm --interactive --read-only --cap-drop ALL \
  --security-opt no-new-privileges --network none \
  --mount "type=image,source=$image,destination=/content" \
  bakery stdio --content /content
```

The server has no network and cannot write a file. It needs neither, because Docker has already fetched the content. Ask it
for the opening hours:

```bash
node ask.mjs resources/read content:///shop/opening-hours.md bash serve.sh
```

You see the same text as in step 4. This time it came from the image.

## 11. Publish a new version

On Saturdays, the bakery now closes at 15:00. In `content/resources/shop/opening-hours.md`, change `13:00` to `15:00`. Then
build and publish the content again, with a new tag:

```bash
docker build --platform linux/amd64,linux/arm64 --file content.Dockerfile \
  --tag localhost:5001/bakery-content:1.1.0 content
docker push localhost:5001/bakery-content:1.1.0
```

Ask the server once more:

```bash
node ask.mjs resources/read content:///shop/opening-hours.md bash serve.sh
```

It still says 13:00. Nothing changes for your users until somebody approves the new digest. Do that now, and keep the old
one:

```bash
cp approved.txt before.txt
echo "localhost:5001/bakery-content@$(docker buildx imagetools inspect \
  localhost:5001/bakery-content:1.1.0 --format '{{.Manifest.Digest}}')" > approved.txt
docker pull "$(cat approved.txt)"
node ask.mjs resources/read content:///shop/opening-hours.md bash serve.sh
```

Now it says 15:00. You did not build the server again.

## 12. Go back

Suppose that the new hours were a mistake. Approve the old digest again:

```bash
cp approved.txt new.txt
cp before.txt approved.txt
node ask.mjs resources/read content:///shop/opening-hours.md bash serve.sh
```

It says 13:00, at once, and exactly as it was. Then return to the new version:

```bash
cp new.txt approved.txt
```

## 13. Let a model use it

Tell Claude Code how to start the server. Start it in an empty folder, so that it cannot read your files from
the disk:

```bash
SERVE="$PWD/serve.sh"
mkdir ../bakery-visitor
cd ../bakery-visitor
echo "{\"mcpServers\":{\"bakery\":{\"command\":\"bash\",\"args\":[\"$SERVE\"]}}}" > mcp.json
claude -p "Read the opening hours from the server bakery. When does it close on Saturday?" \
  --strict-mcp-config --mcp-config mcp.json --allowedTools ListMcpResourcesTool ReadMcpResourceTool
```

The answer is 15:00. Now ask something that needs the skill:

```bash
claude -p "Read the skill plan-order and its list of times from the server bakery, and follow it: I collect rye bread on Saturday at 10:00. When do I start?" \
  --strict-mcp-config --mcp-config mcp.json --allowedTools ListMcpResourcesTool ReadMcpResourceTool
cd ../bakery
```

The answer is Friday at 17:30: 16 hours for the bread, and 30 minutes for cooling. The model could not know either number. Both
came from your image.

## 14. Clean up

```bash
docker rm --force --volumes bakery-registry
docker image rm localhost:5001/bakery-content:1.0.0 localhost:5001/bakery-content:1.1.0 bakery
```

You can delete the folders `bakery` and `bakery-visitor` too. The images `registry:3` and `busybox:1.37` stay, in case you use them
elsewhere.

## What you have done

You wrote a resource and a skill, and shipped them apart from the program. You approved a version by its digest, replaced it,
and went back. With a real registry, only the address changes: put its name in place of `localhost:5001`, and run
`docker login` first.

## Next

- [Content in an image](../explanation/content-in-an-image.md) says why it works this way, and what else you could do.
- [Mount content](../how-to/mount-content.md) has the steps for Kubernetes, and says which files are refused.
- [Command line](../reference/command-line.md) lists the options for content.

## References

| Source | Holds |
|---|---|
| [Agent Skills](https://agentskills.io/specification) | The form of a skill: its folder, and the fields of its header |
| [Skills in MCP](https://modelcontextprotocol.io/extensions/skills/overview) | How a server offers skills to a client |
| [Resources in MCP](https://modelcontextprotocol.io/specification/2026-07-28/server/resources) | How a server offers resources to a client |
| [OCI image specification](https://github.com/opencontainers/image-spec/blob/main/spec.md) | What an image is made of |
| [OCI distribution specification](https://github.com/opencontainers/distribution-spec/blob/main/spec.md) | How a registry takes and gives images |
| [Images for several platforms](https://docs.docker.com/build/building/multi-platform/) | The option `--platform` |
| [Image mounts in Docker](https://docs.docker.com/engine/storage/image-mounts/) | The option `--mount type=image`, and its limits |
| [The containerd image store](https://docs.docker.com/engine/storage/containerd/) | How to turn it on in an older installation |
| [Image volumes in Kubernetes](https://kubernetes.io/docs/tasks/configure-pod-container/image-volumes/) | The same mount in a cluster |
| [The registry image](https://distribution.github.io/distribution/) | The program that you ran in step 6 |
