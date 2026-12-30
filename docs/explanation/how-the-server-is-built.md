---
diataxis_type: explanation
title: How the server is built
description: Why the server is many small crates around a closed core, what happens to a request, and what this costs.
---

# How the server is built

This server speaks the Model Context Protocol (MCP), with which a model reaches tools and data. The program is small, and still it is made of many crates. This page says why. It helps you to judge where new code
belongs, and what you can change without a risk to the rest.

One aim explains most of it: adding something should be quick, and should not be able to weaken what is already there.

## A core that nobody has to edit

`mcpref-core` receives every request. It does not know what a tool does or where a prompt comes from. It knows only a
small trait for each group of methods, which are the requests that a client can send, such as `ToolProvider` or `ResourceProvider`, and has a place for each. A crate
that implements the trait fills the place. An empty place means that the server does not announce the ability, and
answers its methods with "method not found".

So a new feature does not change the code that all the others depend on. If it is faulty, you look in one crate.
If you no longer want it, you leave it out, and nothing else has to be rewritten.

The simpler way would be one crate with a module for each feature. It has fewer files, and less to read at the start. But
it is then easy for one feature to use the inside of another, and after a year they can no longer be taken apart.
Between crates, that border is harder to cross: each one names the others that it uses.

The closed core has a price too. It can offer only the hooks, the places where other code can join in, that somebody thought of. If your feature needs one that is
missing, the core has to change after all. Add a general hook then, which does not name your feature, so that the next one can use it.

## Features are chosen when you build

Each feature is a Cargo feature. What you leave out is not switched off: it is not in the program. Its code cannot be
attacked, its libraries need no updates, and no option can turn it on by mistake.

The other way is one program with everything in it, and a setting for each part. One program then serves everyone,
and a change needs no new build. This project prefers the smaller program, because a server like this often stands
between a model and systems that matter. If two teams need different features, they build two programs.

Only `mcpref-server` knows the whole list, in `features.rs`. The other crates hold no conditions about features, so you can
read each as it is.

<!-- only: skills -->
Some features need others, and Cargo then adds them. Skills, for example, reach the client as resources, so the feature `skills`
turns on `resources`.
<!-- end: skills -->

A project that was made from the template goes one step further: the code of the features that nobody chose is not in it at all. To get one
later, make a new project with it, and move your own crates there.

## What happens to a request

A request passes several gates, and the cheap and general ones come first:

1. **The transport** receives it.
   <!-- only: http -->
   Over HTTP, it first checks which web page and which host the request names.
   <!-- end: http -->
   <!-- only: auth -->
   With authorization on, it then checks the token, before anything reads the body.
   <!-- end: auth -->
2. **`rmcp`**, the official Rust SDK, reads the message, and refuses one that breaks the protocol.
3. **The core** gives it a number for the log, notes who asks, and passes it to the provider.
4. **The provider** answers it.
<!-- only: tools -->

For a tool, the last step holds most of the work. `mcpref-tools` checks the arguments, sees that there is room for one more
call, and gives the call a thread and a time limit of its own. Only then does the code of the tool run. Its author writes the
input, the work, and the result, and cannot forget a limit, because it is not theirs to add.
<!-- end: tools -->

`rmcp` does the protocol because others test and maintain it, and because the protocol changes. The project repeats
something from it only where a rule here is stricter. The cost is that the project depends on `rmcp`: what it cannot do
yet, this server often cannot do either.
<!-- only: tools -->

## Your tools have a crate of their own

Your tools live in `mcpref-custom`, one file for each, and not beside the code that runs them. A tool can use only what its
input and its context give it, and what you add to that crate. It cannot reach into the checks around it.

It also shows a reviewer where to look. A change in `mcpref-custom` can break one tool. A change in `mcpref-tools` can affect
all of them, and deserves more care.
<!-- end: tools -->

## Little is remembered

Each request stands alone. The server keeps no session between two of them, so several copies can share the work,
unless a feature has to remember something.
<!-- only: input -->

A question to the user needs no memory: its state travels with the client, signed with a key. All copies need the same key for that.
<!-- end: input -->
<!-- only: tasks -->

Tasks are an exception, because work that goes on has to be somewhere. They are in memory, and a restart loses them.
<!-- end: tasks -->
<!-- only: events -->

Events are kept in memory, the latest ones of each type. After a restart, a client is told that it missed something. Each copy of the server
would have events of its own, so run only one.
<!-- end: events -->
<!-- only: events-webhook -->

The subscriptions of webhooks are in memory as well, and last an hour at most. Another copy does not know them.
<!-- end: events-webhook -->
<!-- only: tasks -->

A database would keep the tasks, but every project would then have to run one, also those that never need it. So run one copy of the
server while you use tasks. The store of tasks is behind a trait, so a project that needs more can write its own.
<!-- end: tasks -->

## What this costs

There are more files than a server of this size needs, and a new feature touches several of them before it does anything. That is
why the command `just new` writes them for you. For one tool on one computer, for a week, a single file with `rmcp` is the
better choice. This structure pays off when a server lives longer, has several authors, or is open to others.

## Read next

- [What keeps the server safe](what-keeps-the-server-safe.md): the reasons behind the refusals and limits
- [Add a feature](../how-to/add-a-feature.md): do it
<!-- only: tools -->
- [Add a tool](../how-to/add-a-tool.md): do it
<!-- end: tools -->
<!-- only: template -->
- [Design](../specs/reference-server/design.md): each part in detail, and every decision with its source
- [ADR-001](../adr/ADR-001-rust-on-rmcp.md): why Rust, and why `rmcp`
<!-- end: template -->
