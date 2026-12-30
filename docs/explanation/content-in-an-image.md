---
diataxis_type: explanation
title: Content in an image
description: What an OCI image is made of, why content travels in one of its own, and why the digest matters.
---

# Content in an image

Container images are known for programs. This server uses them for its content as well, which is mostly text. It
travels in an image that holds no program at all. A **registry** stores images. A **platform**, such as Docker or Kubernetes, fetches one,
and **mounts** it: it shows the files to the server as a folder. This page says what such an image is, and why it is worth the trouble.

## What an image is

OCI is the Open Container Initiative. Its standard describes an image as a few files that refer to each other:

```text
index                      one entry for each kind of processor
└── manifest               one image: its settings and its layers
    ├── configuration      the processor, and what to start
    └── layer              an archive with your files
```

Each reference is a **digest**: a number computed from the content it points to. The digest of the index covers the digests of
the manifests, and these cover the layers. So one digest at the top stands for every byte below it. If one letter in one file
changes, that digest changes too.

A **tag**, such as `1.0.0`, is only a name in the registry. Its owner can move it to another image, and nobody who uses it is told.

A content image has one layer, the archive of your folder. It has a configuration because the standard wants one, but nothing in it can
be started.

## Why text needs a processor

Text is the same on every computer, and still each image is marked with a processor. A platform that finds no entry for its own
processor refuses the image, even if it only wants the files. An image built on a Mac with Apple silicon then fails on a
cluster with x86-64 machines. The answer is to build it for both. The files are the same, so both entries point to the same
layer, and it is stored once.

The index can also have entries for `unknown/unknown`. Docker adds them. They hold notes on how the image was built, and
platforms pass over them.

## Why content has an image of its own

The simplest way would be to copy the content into the image of the server. That is a good choice if the same people change both, at the
same time. But then a corrected sentence needs a new build of the server, and whoever approves it has to ask what else changed.

With two images, each has its own pace and its own owner. People who write content need no Rust. The server stays as it was
tested. If new content is bad, you go back to the old digest, and the program does not change.

Other ways were possible:

| Way | Good | Not so good |
|---|---|---|
| The server downloads files when it starts | Works everywhere | The server needs a network, a password, and code that unpacks files from outside |
| A ConfigMap in Kubernetes | Nothing to build | It is small, and mounts its files as symbolic links, which this server refuses |
| A shared folder | Changes at once | Nobody can say which version a user saw |
| Another kind of OCI artifact, not an image | Made for files | Platforms differ in what they do with it. An image keeps its folders on those we checked |

## What a digest proves, and what not

Who mounts by digest gets exactly the content that was approved. The platform compares it when it fetches the image. It does not matter then whether
somebody moved a tag, or changed the registry.

A digest does not say who made the content, or whether it is good. For the first, you can sign the image, for example with
[Cosign](https://docs.sigstore.dev/cosign/signing/signing_with_containers/), and have the platform check the signature before it starts a container.
This server does not check signatures: it sees a folder, and not the image. For the second, somebody has to read the content. It can
tell a model what to do, so read it as you read code.

Two builds of the same files can have different digests, because the image also holds times and notes about the build. So approve
the image that you tested, and do not build it again for production.
<!-- only: skills -->

## The digests of a skill

A list of skills shows digests too, one for each file. They have another purpose. The digest of the image protects the way from the registry to
the server. The digests in the list let the client see that each file it reads is the one that was listed.
<!-- end: skills -->

## What this costs

You need a registry, a platform that can mount images, and one more build. New content needs a new container, because the server reads it once,
at the start. For content that changes every few minutes, this is the wrong way. Write code that asks the system
where the content lives.

## Read next

- [Mount content](../how-to/mount-content.md): do it
- [What keeps the server safe](what-keeps-the-server-safe.md): what else the server refuses, and why
<!-- only: template -->
- [Ship skills and resources in an image](../tutorials/first-content-image.md): learn it step by step
- [ADR-009](../adr/ADR-009-platform-mounts-content.md): the decision
<!-- end: template -->
- [OCI image specification](https://github.com/opencontainers/image-spec/blob/main/spec.md), with a page for the
  [index](https://github.com/opencontainers/image-spec/blob/main/image-index.md), the
  [manifest](https://github.com/opencontainers/image-spec/blob/main/manifest.md), and the
  [layer](https://github.com/opencontainers/image-spec/blob/main/layer.md)
- [Notes on the build](https://docs.docker.com/build/metadata/attestations/), which Docker adds
