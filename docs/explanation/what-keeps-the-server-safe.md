---
diataxis_type: explanation
title: What keeps the server safe
description: Which dangers the server guards against, why it refuses what it refuses, and what is left to you.
---

# What keeps the server safe

A model decides what to ask this server for, and a model can be misled by a text that it reads. So the server cannot
assume that a request is what a person wanted. It also runs code by several authors, and is set up by people who are in a
hurry. This page says how the server deals with that, and where its protection ends.

One idea returns in every part: **when something is unclear, the server refuses.** It says why, except where the reason would
help an attacker; then only the log has it. A refusal costs somebody a few minutes. The opposite mistake may never be noticed.
<!-- only: http -->

## It does not open by accident

A server that only this computer can reach starts without questions. As soon as others could reach it, it wants two
decisions from the operator: who may use it, and what encrypts the requests. Without both, it does not start.

A public address or the name of another host counts as reachable too, even if the server listens only on this computer. A proxy on
the same computer would otherwise open it to everyone, with no decision by anyone.

A warning in the log would be more convenient, but warnings are read after the accident. You can still accept either
risk. You do it with an option that names the risk, so that whoever reads the command sees it.

The server has no HTTPS of its own. Most platforms already have a proxy that does this, and without HTTPS here there is no
certificate and no private key to look after. The price is that the server cannot see whether the proxy does its work: it
believes what you say.

On this computer, there is a limit to know: without authorization, any program that runs here can use the server. Web
pages cannot, because the server refuses hosts and origins that it does not know. Only a page that comes from the
server's own local address may.
<!-- end: http -->
<!-- only: server-card -->
The server card is public on purpose: any page may read it.
<!-- end: server-card -->
<!-- only: auth -->

## A token proves who calls

With authorization on, each caller brings a token from an authorization server that you trust, the issuer. This server checks who issued it, that it is meant for this server, that it is still valid, and what it
allows. It checks the signature with the keys that the issuer publishes, and does not ask the issuer about each token. So
it needs no password at the issuer, and goes on for a while when the issuer is away. In exchange, a token that was withdrawn counts here until it expires.
<!-- only: events -->
A stream of events that is already open can go on for up to an hour after that, because a token is checked only when a request arrives.
<!-- end: events -->
<!-- only: subscriptions -->
A subscription to changes that is already open can go on for up to an hour too, and then has to be opened again with a valid token.
<!-- end: subscriptions -->

Tools never see the token. If they did, one careless tool could pass it on to another system, which could then act as the
user.
<!-- end: auth -->
<!-- only: tools -->

## Reading is on, and changing is off

A tool is either one that reads or one that writes, and its author has to say which. Tools that write are left out until the
operator turns them on. A model then cannot call them, however it was misled, because they are not there.

The server believes the author here. It cannot see that a tool marked as reading changes something. That is a point
for the review of each new tool.

When writing is on, each change has a record in the audit log **before** it is made. In a file, that record is then on disk. If you send
the records to a pipe or a device, the server cannot know whether they are kept. If the record cannot be written, the change is refused.
So a full disk stops every tool that writes. The other choice was to go on and log a warning. We decided against it, because an
audit log with gaps cannot answer the one question that it is there for.

For the same reason, the server never says that a change failed when it only took too long. It says that the change may have been
made. A model that believes in a failure tries again, and then the change is made twice.

## A faulty tool does little harm to the others

Each call has a thread, a time limit, and a place among a limited number of calls. If a tool reports an error or panics, only
that call ends. A result that is too long is refused if the tool only reads, and never cut, because a model does not see that
the end is missing.

This has limits. A tool that waits for another system is stopped when its time is over. One that blocks its thread is not: the caller
gets an answer, but the work goes on and keeps its place. If enough of them hang, the server answers that it is busy.
All callers share these places, so one caller with many calls can also take them all. And a tool that uses up the memory
or ends the program ends it for everyone.

It also protects against mistakes, and not against malice. A tool runs inside the program, with all of its rights: it can read
each file that the program can read. Running every tool as a program of its own would be stronger, but slower, and much harder
to write tools for. So treat the code of a tool as you treat the rest of your code, and give the program few rights.

An argument that a tool does not know is refused as well, apart from a few forms of input where the server cannot tell. It looks petty, but a misspelled filter that is ignored returns
everything instead of a little.
<!-- end: tools -->
<!-- only: content -->

## Content comes from outside, and is only read

Prompts, resources, and skills can come from an image that the platform mounts as a folder. The server does not download it.
If it did, it would need a password for the registry and code that unpacks files from outside, and both are worth attacking. The
platform already does this work, and can check that the image is the one you approved.

The server reads the folder once, at the start, and refuses every symbolic link, because one could lead out of it. If anything in it cannot be served, the
server does not start, and lists every mistake. You can accept the gaps with an option, `--skip-bad-content`. Leaving out the bad file would be friendlier at first, but a missing prompt
looks the same as one that never existed.

The server checks the form of content, and not what it says. A prompt or a skill gives instructions to a model. Whoever may change that image
can change what the model does, so approve it as you approve code.
<!-- end: content -->
<!-- only: events-webhook -->

## Webhooks go only outside

With webhooks, a caller names an address and the server sends to it. That is an old way to reach systems behind a firewall: the caller
cannot reach them, but the server can. So the server connects only to the public internet, and checks the address at the moment
when it connects. A check before that could be passed by a name that changes in between. The address also has to agree first, unless you listed its host,
so that nobody can make the server flood a stranger.
<!-- end: events-webhook -->

## Logs do not leak

The log has no field for free text. That is less comfortable when you look for a fault, but private data usually reaches a
log through a message that somebody wrote in good faith. Messages of libraries are left out for the same reason.
<!-- only: telemetry -->
Traces and metrics are made from the same events, so they cannot hold more than the log does.
<!-- end: telemetry -->
<!-- only: tools -->

The audit log is different, and so it has a file of its own. It has to say who changed what, and that can be personal data.
<!-- end: tools -->

## Little to attack

The container image holds the program and nothing else: no shell, no package manager, no other libraries. The program runs as a
user without special rights, and can run with a file system that it cannot change. Somebody who finds a hole in the server finds no tools there to go
on with. The cost is that you cannot open a shell in the container to look around. You depend on the logs.

## What is left to you

No server can decide these:

- **What the program may reach.** Give it only the files, the network, and the passwords that it needs.
<!-- only: tools -->
- **What your tools do.** Text that a tool brings from outside can hold instructions for the model. The server passes it on as
  it is.
- **Who reads the audit log,** and how long you keep it.
<!-- end: tools -->
<!-- only: http -->
- **HTTPS, and a limit on connections,** in the proxy in front of the server.
<!-- only: tools -->
- **A fair share for each caller.** The limit on tool calls is one for all callers. A proxy can limit how many requests each one sends.
<!-- end: tools -->
<!-- end: http -->
<!-- only: auth -->
- **Who gets a token.** Your authorization server decides that.
<!-- end: auth -->
<!-- only: content -->
- **Who may change the content.**
<!-- end: content -->
<!-- only: telemetry -->
- **Who can read the metrics,** and whether traces cross a network without encryption.
<!-- end: telemetry -->

## Read next

- [How the server is built](how-the-server-is-built.md): why these checks are not in your code
<!-- only: content -->
- [Content in an image](content-in-an-image.md): what the platform checks before the server reads a file
<!-- end: content -->
- [Security policy](../../SECURITY.md): what the program can touch
- [Run the server in a container](../how-to/run-in-a-container.md): do it
<!-- only: http -->
- [Serve clients over HTTP](../how-to/serve-over-http.md): do it
<!-- end: http -->
<!-- only: auth -->
- [Check who calls](../how-to/check-callers.md): do it
<!-- end: auth -->
- [Logs](../reference/logs.md): what the server writes down
<!-- only: template -->
- [ADR-006](../adr/ADR-006-no-change-without-audit-record.md), [ADR-007](../adr/ADR-007-unwind-on-panic.md),
  [ADR-009](../adr/ADR-009-platform-mounts-content.md), and [ADR-010](../adr/ADR-010-stop-on-bad-content.md): the decisions behind this page
<!-- end: template -->
