---
id: 131b41d0-9081-4371-9402-a43b9a8d8345
type: semantic
created: '2026-12-30T03:13:16Z'
modified: '2026-12-30T03:33:55Z'
namespace: explanation/mcp-server
diataxis_type: explanation
title: "Understanding what keeps the server safe"
description: "Which dangers the server guards against, why it refuses what it refuses, and what is left to you."
tags:
  - explanation
  - mcp
  - what-keeps-the-server-safe
temporal:
  '@type': TemporalMetadata
  validFrom: '2026-12-30T03:33:55Z'
  recordedAt: '2026-12-30T03:33:55Z'
relationships:
  - type: relates-to
    target: /explanation/how-the-server-is-built.md
  - type: relates-to
    target: /explanation/content-in-an-image.md
  - type: relates-to
    target: /how-to/run-in-a-container.md
  - type: relates-to
    target: /how-to/serve-over-http.md
  - type: relates-to
    target: /how-to/check-callers.md
  - type: relates-to
    target: /reference/logs.md
  - type: relates-to
    target: /reference/errors.md
  - type: relates-to
    target: /reference/mounts.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "Understanding what keeps the server safe"
  entity_type: explanation
---

# Understanding what keeps the server safe

A model decides what to ask this server for, and a model can be misled by a text that it reads. So the server cannot
assume that a request is what a person wanted. It also runs code by several authors, and is set up by people who are in a
hurry. How can it be safe when it cannot know what a person wanted? This page says how the server deals with that, and where its
protection ends.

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
The server card is public on purpose: any page may read it. It tells clients where to connect. The server cannot find that
address out by itself, so it does not start with a card until you name the address.
<!-- end: server-card -->
<!-- only: auth -->

## A token proves who calls

With authorization on, each caller brings a token from an authorization server that you trust, the issuer. This server checks who issued it, that it is meant for this server, that it is still valid, and what it
allows. It checks the signature with the keys that the issuer publishes, and does not ask the issuer about each token. So
it needs no password at the issuer, and goes on for a while when the issuer is away. In exchange, a token that was withdrawn counts here until it expires.
<!-- only: events -->
A stream of events that is already open can go on for up to an hour after its token has expired, because a token is checked only when a request arrives.
<!-- end: events -->
<!-- only: subscriptions -->
A subscription to changes that is already open can go on for up to an hour too, and then has to be opened again with a valid token. The
client then reads again what it needs, because it may have missed a change in between.
<!-- end: subscriptions -->

The server reads the keys again after an hour, or when a token names a key that it does not know, but at most once in 10 seconds. If the
issuer cannot be reached, the last keys count for a day.

A token without a user counts for the program that brings it. The name of a caller starts with the issuer, so two issuers cannot mix
up their callers. A token that names neither a user nor a program is refused. If an authorization server gives a program a `sub`
that differs from its `client_id`, the program looks like a user with that name, but never like another caller of that issuer, because an
issuer gives each `sub` only once.
A company's identity provider hands out grants, which are not tokens for this server, so a client that sends the grant itself is refused.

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

A second record says how the change ended. It can be missing, for example when the program is killed or the disk fails. Nobody can
then tell from the log whether the change was made, so treat its outcome as unknown.

For the same reason, the server never says that a change failed when it only took too long. It says that the change may have been
made. A model that believes in a failure tries again, and then the change is made twice.

## A faulty tool does little harm to the others

Each call has a thread, a time limit, and a place among a limited number of calls. If a tool reports an error or panics, only
that call ends. A result that is too long is refused if the tool only reads, and never cut, because a model does not see that
the end is missing.

Rust can also end the whole program at the first panic, which would make it a little smaller. We decided against that,
because one faulty tool would then end the connection of every client.

The protection of the other calls has limits. A tool that waits for another system is stopped when its time is over. One that blocks its thread is not: the caller
gets an answer, but the work goes on and keeps its place. If enough of them hang, the server answers that it is busy.
All callers share these places, so one caller with many calls can also take them all. And a tool that uses up the memory
or ends the program ends it for everyone.

It also protects against mistakes, and not against malice. A tool runs inside the program, with all of its rights: it can read
each file that the program can read. Running every tool as a program of its own would be stronger, but slower, and much harder
to write tools for. So treat the code of a tool as you treat the rest of your code, and give the program few rights.

An argument that a tool does not know is refused as well, apart from a few forms of input where the server cannot tell. It looks petty, but a misspelled filter that is ignored returns
everything instead of a little. A type inside the input has to refuse such a name by itself, which is why each one says so in the
code.
<!-- end: tools -->
<!-- only: tasks -->

Running tasks have places of their own. With authorization on, one caller can use at most half of them, so that others can still
start one. Without it, the server cannot tell callers apart, and one of them can take all the places.
<!-- end: tasks -->
<!-- only: content -->

## Content comes from outside, and is only read

Prompts, resources, and skills can come from an image that the platform mounts as a folder. The server does not download it.
If it did, it would need a password for the registry and code that unpacks files from outside, and both are worth attacking. The
platform already does this work, and can check that the image is the one you approved.

The server reads the folder once, at the start, and refuses every symbolic link, because one could lead out of it. If anything in it cannot be served, the
server does not start, and lists every mistake. You can accept the gaps with an option, `--skip-bad-content`. Leaving out the bad file would be friendlier at first, but a missing prompt
looks the same as one that never existed, and nobody reads the warning in the log. The price is that one bad file stops the whole
server, also when it belongs to a feature that is not built in.
<!-- only: content-oci -->

Some platforms cannot mount an image. For those, the optional feature `content-oci` lets the server read an OCI artifact
itself, from a folder. This adds the code that unpacks files from outside, so the feature is off by default and the program
without it holds none of that code. The server serves an artifact only under the digest that the operator names, checks every
byte against a digest before it uses it, and never writes to the folder. A link, a device, and a path that leads out are
refused, as in a content folder. A public key in the mount makes a signature necessary too.
<!-- only: content-oci-fetch -->

With `content-oci-fetch`, the server can also fetch the artifact from a registry. It does not speak to the registry itself: it
starts the program skopeo, only for a registry that the operator allowed. skopeo gets the path of the credential file and
never a credential, and nothing that it prints reaches the log or a client. The bytes that it wrote are checked against the
digest again. When the mount names a key, the server writes the signature policy for skopeo from that key, so no other policy
on the computer can let an unsigned artifact in. The price is a second program in the image, and a network at the start.
<!-- end: content-oci-fetch -->

A client can mount an artifact while the server runs only when the operator turns that on. It then works only from the
folders that the operator listed, only with the tools that write, and each change has a record in the audit log.
A mount lives in one copy of the program, and the program cannot see whether other copies run. So over HTTP the
operator has to state that one copy runs, and every caller needs a token with the scope for writing. The server
trusts that statement: with two copies, a client would see a mount in one request and not in the next.
<!-- only: content-oci-fetch -->
A client can name a registry only when the operator allowed it twice: as a source for run time, and as a registry
that may be fetched from. The server then asks for a key or a signature policy of the operator before it starts,
so that skopeo never follows the policy of the computer for a client. With a key, the server writes the policy
itself, and a client gets only what that key signed.
<!-- end: content-oci-fetch -->
[Mounts](../reference/mounts.md) has the rules.
<!-- end: content-oci -->

The server checks the form of content, and not what it says. A prompt or a skill gives instructions to a model. Whoever may change that image
can change what the model does, so approve it as you approve code.
<!-- end: content -->
<!-- only: events -->

## The author of an event says who may hear of it

An event can hold something that not every caller may know. So its author writes a check, and the server asks it for each poll,
and for a stream at the start and again at least once a minute while the client keeps up. If the check takes longer than 5 seconds or
panics, nothing is sent, because nobody knows who may have it. A misspelled filter is refused, because the client would otherwise get
more than it asked for.
<!-- end: events -->
<!-- only: events-webhook -->
For a webhook, the server asks when the client subscribes, and again before each delivery.

## Webhooks go only outside

With webhooks, a caller names an address and the server sends to it. That is an old way to reach systems behind a firewall: the caller
cannot reach them, but the server can. So the server connects only to the public internet, and checks the address at the moment
when it connects. A check before that could be passed by a name that changes in between. It uses no proxy for this, because a
proxy would look up the name again and could end up inside your network. The address also has to agree first, unless you listed its host,
so that nobody can make the server flood a stranger. Without authorization there are no webhooks at all, because the server could
not tell whose subscription it is.

One caller cannot hold up the others. Each has at most 8 deliveries on their way at once, and the rest of its own wait. The server also asks
new addresses slowly, with a limit for each caller and each host. If a caller loses access, the server sends nothing more, except
one message that the subscription is over.
<!-- end: events-webhook -->

## Logs do not leak

The log has no field for free text. That is less comfortable when you look for a fault, but private data usually reaches a
log through a message that somebody wrote in good faith. Messages of libraries are left out for the same reason: some hold
whole requests.

The log also gives way to the work. If nobody reads it fast enough, the server goes on and the newest lines are lost. So the log
helps you to find a fault, but it does not prove that something never happened.
<!-- only: stdio -->

Over standard input and output, the messages to the client share the standard output of the program. A line of a log between them
would break the connection, so the server does not start if a log leads there.
In a terminal, where a person reads both, standard error may share the screen.
<!-- end: stdio -->
<!-- only: telemetry -->

Traces and metrics are made from the same events, so they cannot hold more private text than the log does: names of methods, tools,
and events, how each ended, and times. The server ignores what a client sends in `tracestate` and `baggage`, because they can hold any text. Metrics still show how the
server is used, so other computers can read them only if you accept that with an option. The headers for a
collector of traces can hold a password, so they need HTTPS, except on this computer.
<!-- end: telemetry -->
<!-- only: tools -->

The audit log is different. It has to say who changed what, and that can be personal data, so protect its file. It never shares
one with the log, because more people may read the log, and it may be deleted sooner. It does not give way either: without a record, there is no
change. If you send it to a pipe, the server waits at the start until something reads that pipe.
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

## Where this leaves you

The server guards its borders. It refuses what is unclear, and where a risk can be accepted, it asks for a decision that anyone can
see later in the command. Inside those borders it trusts people: those who write its code, and those who set it up and run it. When you
judge a server like this one, look there first.

## Read next

- [Why the server is built from small crates](how-the-server-is-built.md): why these checks are not in your code
<!-- only: content -->
- [Why content travels in an image of its own](content-in-an-image.md): what the platform checks before the server reads a file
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
- [Errors](../reference/errors.md): each problem that stops the program
<!-- only: template -->
- [ADR-006](../adr/ADR-006-no-change-without-audit-record.md), [ADR-007](../adr/ADR-007-unwind-on-panic.md),
  [ADR-009](../adr/ADR-009-platform-mounts-content.md), and [ADR-010](../adr/ADR-010-stop-on-bad-content.md): the decisions behind this page
<!-- end: template -->
