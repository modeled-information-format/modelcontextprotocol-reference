---
diataxis_type: reference
title: Documentation index
description: Where to find each page about this server.
---

# Documentation

## How to

- [Add a feature](how-to/add-a-feature.md): a crate that can be turned on and off, such as an extension
- [Take an update from the template](how-to/update-from-the-template.md): update the published `mcpref-*` crate dependencies to a newer version
- [Run the server in a container](how-to/run-in-a-container.md): build a minimal image, and connect a client
<!-- only: http -->
- [Serve clients over HTTP](how-to/serve-over-http.md): let many clients use one server, safely
<!-- end: http -->
<!-- only: auth -->
- [Check who calls](how-to/check-callers.md): accept only callers with a token for this server
- [Let a program in](how-to/let-programs-in.md): accept a job that runs with no user
- [Let a company decide](how-to/let-a-company-decide.md): accept the people that a company's identity provider allows
<!-- end: auth -->
<!-- only: telemetry -->
- [Watch the server](how-to/watch-the-server.md): send traces, and serve metrics
<!-- end: telemetry -->
<!-- only: tools -->
- [Add a tool](how-to/add-a-tool.md): give the server something new to do
<!-- end: tools -->
<!-- only: input -->
- [Ask the user](how-to/ask-the-user.md): let a tool ask a question while it works
<!-- end: input -->
<!-- only: tasks -->
- [Run long work as a task](how-to/run-long-work.md): answer at once, and let the client fetch the result later
<!-- end: tasks -->
<!-- only: apps -->
- [Show a result as a page](how-to/show-a-page.md): link a tool to a page, such as a chart
<!-- end: apps -->
<!-- only: server-card -->
- [Tell clients about the server](how-to/publish-a-card.md): let them find it before they connect
<!-- end: server-card -->
<!-- only: content -->
- [Mount content](how-to/mount-content.md): serve files from an image of their own
<!-- end: content -->
<!-- only: content-oci -->
- [Serve a local layout](how-to/serve-a-local-layout.md): serve an OCI artifact from a folder, pinned by its digest
<!-- end: content-oci -->
<!-- only: content-oci-fetch -->
- [Serve an artifact from a registry](how-to/serve-from-a-registry.md): let the server fetch an OCI artifact from a registry that you allow
<!-- end: content-oci-fetch -->
<!-- only: subscriptions -->
- [Tell clients what changed](how-to/report-changes.md): report a change while the server runs
<!-- end: subscriptions -->
<!-- only: events -->
- [Tell clients about events](how-to/publish-events.md): let them hear what happens in another system
<!-- end: events -->
<!-- only: events-webhook -->
- [Send events to webhooks](how-to/send-events-to-webhooks.md): let the server call an address that the client names
<!-- end: events-webhook -->

## Explanation

- [Why the server is built from small crates](explanation/how-the-server-is-built.md): why there are many crates, and what happens to a request
- [Understanding what keeps the server safe](explanation/what-keeps-the-server-safe.md): why it refuses what it refuses, and what is left to you
<!-- only: content -->
- [Why content travels in an image of its own](explanation/content-in-an-image.md): what an OCI image is, and why content has one of its own
<!-- end: content -->

## Reference

- [Command line](reference/command-line.md): options, defaults, and exit codes
<!-- only: http -->
- [HTTP](reference/http.md): every path, header, status, check, and limit of the transport `http`
<!-- end: http -->
<!-- only: auth -->
- [Authorization](reference/authorization.md): the rules for a token, the scopes, the metadata, and each refusal
<!-- end: auth -->
<!-- only: telemetry -->
- [Traces and metrics](reference/telemetry.md): every option, metric, span, and attribute
<!-- end: telemetry -->
<!-- only: tools -->
- [Tools](reference/tools.md): what a tool declares, its arguments, limits, results, and errors
<!-- end: tools -->
<!-- only: tasks -->
- [Tasks](reference/tasks.md): the states and fields of a task, its limits, its store, and its errors
<!-- end: tasks -->
<!-- only: events -->
- [Events](reference/events.md): the types of events, the methods of a client, their limits, and their errors
<!-- end: events -->
<!-- only: events-webhook -->
- [Webhooks](reference/webhooks.md): the subscription, the request and its signature, the retries, the limits, and the errors
<!-- end: events-webhook -->
<!-- only: content-oci -->
- [Mounts](reference/mounts.md): every key of a mount, its forms, and its limits
<!-- end: content-oci -->
- [Errors](reference/errors.md): each problem that stops the program, and what to do
- [Logs](reference/logs.md): the fields of each log
<!-- only: server-card -->
- [Server card](reference/server-card.md): what a client can read before it connects, with the card of this server
<!-- end: server-card -->
- [Names of the template](reference/template-names.md): where the name of the template stays, and what takes the name of this project
