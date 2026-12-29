# Changelog

This file follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- The workspace, its checks, and the first decision records.
- `mcpref-core`, with the server's identity and the limits that the Server Cards schema sets for it.
- `mcpref-core` answers `server/discover`, refuses older protocol versions, and passes requests to the
  features that are built in. It also holds the log and the audit log.
