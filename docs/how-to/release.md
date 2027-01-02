---
id: 5eee29ba-e461-49e1-9b88-bb3475771565
type: procedural
created: '2027-01-01T02:13:53Z'
modified: '2027-01-02T07:30:00Z'
namespace: how-to/mcp-server
diataxis_type: how-to
title: "Runbook: release a version"
description: "Run the release level when you create the pull request of the release, then tag the merged commit."
tags:
  - how-to
  - runbook
  - release
temporal:
  '@type': TemporalMetadata
  validFrom: '2027-01-01T02:13:53Z'
  recordedAt: '2027-01-01T02:13:53Z'
  ttl: P6M
provenance:
  '@type': Provenance
  sourceType: user_explicit
  trustLevel: verified
relationships:
  - type: relates-to
    target: /how-to/run-in-a-container.md
  - type: relates-to
    target: /adr/ADR-015-three-levels-of-checks.md
  - type: relates-to
    target: /adr/ADR-017-checks-are-tools-and-one-run-precedes-a-merge.md
  - type: relates-to
    target: /adr/ADR-018-generated-projects-use-published-crates.md
ontology:
  '@type': OntologyReference
  id: mif-docs
  version: 1.0.0
  uri: https://mif-spec.dev/ontologies/mif-docs
entity:
  name: "Runbook: release a version"
  entity_type: runbook
---

# Runbook: release a version

## 1. Overview

This runbook covers one condition: a version of this project is due for release. It takes you from the
pull request of the release to a published release.

The rule that it serves: **`just release` runs once, on the commit to be released, when you create the pull
request of the release. Its result goes into that pull request.**
[ADR-015](../adr/ADR-015-three-levels-of-checks.md) gives the reasons for what the level holds.
[ADR-017](../adr/ADR-017-checks-are-tools-and-one-run-precedes-a-merge.md) supersedes it: no rule says when to run
a level at another time, except one `just gate` before a merge.

The owner approves the version tag. Nobody else pushes one.

## 2. Prerequisites and access

Have these before you start:

- What `just gate` needs: `rustup` with stable Rust and Rust 1.95, `just`, `actionlint`, ShellCheck, Node 22 or
  later, `cargo-llvm-cov`, and `cargo-deny`
- Docker, running, that can run programs for both x86-64 and ARM64.
  [How to run the server in a container](run-in-a-container.md) describes the image
- The `gh` command, signed in with an account that can open a pull request here
- A Git signing key, because every commit and tag is signed
- A clean worktree on a branch from the current `main`. Run `git status --short`: it prints nothing
- For crates.io publishing: every reusable `mcpref-*` crate already exists on crates.io and has Trusted Publishing set
  up for `modeled-information-format/modelcontextprotocol-reference`, workflow `publish.yml`, environment `release`.
  Trusted Publishing cannot publish a crate for the first time (see
  [Publish a new crate for the first time](#publish-a-new-crate-for-the-first-time))

### Publish a new crate for the first time

Every reusable `mcpref-*` crate omits `publish = false` and is published to crates.io
([ADR-018](../adr/ADR-018-generated-projects-use-published-crates.md)); `mcpref`, `mcpref-conformance`, `mcpref-custom`,
and `mcpref-custom-events` keep `publish = false` and are never published. The `publish.yml` workflow reads publishable
crates from `cargo metadata` and publishes them with crates.io Trusted Publishing (OIDC).

Before tagging, check that every reusable crate is already on crates.io and depends on no unpublished workspace crate:

```bash
just check-publishable
```

If `just check-publishable` reports a crate that is not on crates.io yet:

1. Create a short-lived crates.io token with the `publish-new` scope and run `cargo login` (or set
   `CARGO_REGISTRY_TOKEN`).
2. Rehearse and then publish the missing crate(s):

   ```bash
   just publish-crates --dry-run
   just publish-crates
   ```

   `scripts/publish-crates.sh` skips versions already on crates.io, publishes in dependency order, and waits out
   crates.io HTTP 429 rate limits automatically.
3. Run `cargo logout` and revoke the token at <https://crates.io/settings/tokens>.
4. On crates.io, open **Settings > Trusted Publishing** for each new crate and add:
   - Repository owner: `modeled-information-format`
   - Repository name: `modelcontextprotocol-reference`
   - Workflow filename: `publish.yml`
   - Environment: `release`
5. Re-run `just check-publishable` and confirm it prints `every crate to publish can be published`.

## 3. Detection

A release is due when all of these are true:

- `CHANGELOG.md` has entries under `## [Unreleased]`
- Every pull request that belongs in the version is merged
- `just gate` passed on the last of them

Check the first with `sed -n '/## \[Unreleased\]/,/^## \[[0-9]/p' CHANGELOG.md`. If it prints only the
heading, there is nothing to release. Stop.

## 4. Diagnosis

Decide the version before you change a file. Read the entries under `## [Unreleased]`, in this order:

1. An entry starts with **Breaking:**. The version is a new major one, or a new minor one while the version
   is below 1.0.0
2. There is an entry under `### Added`. The version is a new minor one
3. All other cases. The version is a new patch

Print the current version with `scripts/manifest-version.sh`.

## 5. Remediation

Do the steps in order. Go on only when a step gives its expected result. `X.Y.Z` is the new version.

1. **Make the branch of the release.**

   ```bash
   git fetch origin
   git switch -c chore/release-X.Y.Z origin/main
   ```

   Expected result: `git status --short` prints nothing.

2. **Set the version.** In the root `Cargo.toml`, set `version` under `[workspace.package]`, and the version of
   each crate of this project under `[workspace.dependencies]`. Also update `"version"` in
   `docs/reference/server-card.md`. Then run `cargo check --workspace`, which updates `Cargo.lock`.

   Expected result: `scripts/manifest-version.sh` prints `X.Y.Z`, and `just check-versions` confirms every
   `mcpref-*` pin matches `X.Y.Z`.

3. **Move the entries in the changelog.** In `CHANGELOG.md`, add the heading `## [X.Y.Z] - YYYY-MM-DD` below
   `## [Unreleased]`, so that the entries are under the new heading.

   Expected result: `scripts/release-notes.sh X.Y.Z` prints the entries and exits 0.

4. **Commit.**

   ```bash
   git add Cargo.toml Cargo.lock CHANGELOG.md
   git commit -m "chore(release): X.Y.Z"
   ```

   Expected result: the commit is signed. `git log -1 --format=%G?` prints `G`.

5. **Run the release level, once, on that commit.** Run nothing else that builds on the computer at the same
   time.

   ```bash
   just release 2>&1 | tee release-X.Y.Z.log
   ```

   Expected result: it exits 0. Each step prints its time. The file is not for a commit: delete it after
   step 6.

   If a step fails, correct the fault in a commit of its own, run `just check`, and start this step again.
   The release level needs one complete run on the commit to be released.

6. **Create the pull request of the release, with the result in it.**

   ```bash
   git push -u origin chore/release-X.Y.Z
   gh pr create --draft --title "chore(release): X.Y.Z" --body-file release-body.md
   ```

   The body names the commit that `just release` ran on, its exit code, the coverage line, and the time of
   each step. Say what it did not run.

   Expected result: the commit in the body is the head of the pull request. If you push another commit, run
   step 5 again and correct the body.

7. **Merge, on the owner's yes.** Then bring `main` up to date: `git fetch origin`.

   Expected result: `git diff --quiet HEAD origin/main` exits 0, so `main` holds what the release level
   checked.

8. **Tag, on the owner's separate yes for the tag.** First run `just check-publishable` and `cargo deny check` so
   nothing starts if a crate is missing on crates.io or a dependency was yanked.

   ```bash
   just check-publishable
   cargo deny check
   git tag -s vX.Y.Z -m "vX.Y.Z" origin/main
   git push origin vX.Y.Z
   ```

   Expected result: two workflows start in parallel:

   - `release.yml` checks publishability, runs `just release`, compares the tag with the version, packs the source,
     attests it, verifies the attestations, and publishes the GitHub Release.
   - `publish.yml` checks publishability, verifies the version and pins, runs tests and `cargo deny check`, publishes
     the publishable workspace crates via Trusted Publishing (OIDC), downloads each `.crate` from crates.io, compares
     its SHA-256 against the local package, and attests and verifies SLSA provenance.

   A run started by hand (`workflow_dispatch`) is a rehearsal on any ref, including a tag: it publishes, signs, and
   attests nothing. To retry a failed `publish.yml` run for a tag, re-run the tag's run with
   `gh run rerun <run-id> --failed` (it skips crates already on crates.io at that version).

   While the repository is private, GitHub Actions is off and each job of both workflows is skipped. Then the
   tag is the release, and nothing is published.

## 6. Escalation

Stop and ask the owner, who decides each of these:

- `just release` fails twice on a fault that you cannot explain
- A step of the workflow `release` or `publish` fails after the tag is pushed
- The entries under `## [Unreleased]` do not tell you which version is right
- Anything needs a tag to be moved or deleted

Give the owner the failed step, its output, and the commit.

## 7. Verification and rollback

**Verify.** The release is done when all of these are true:

- `git tag -v vX.Y.Z` shows a good signature
- `git rev-parse vX.Y.Z^{commit}` and `git rev-parse origin/main` printed the same commit when you tagged
- Where the workflows run: `gh release view vX.Y.Z --json isDraft --jq .isDraft` prints `false`, and the
  release has three files: the source, its SBOM, and `checksums.txt`
- Where the workflows run: each reusable `mcpref-*` crate is live on crates.io at `X.Y.Z`, and its served `.crate`
  file verifies with `gh attestation verify "${NAME}-X.Y.Z.crate" --repo modeled-information-format/modelcontextprotocol-reference`

**Roll back.**

- Before step 7: close the pull request and delete the branch. Nothing else changed
- After step 7 and before step 8: revert the commit of the release in a pull request of its own
- After step 8: never move or delete a published tag, and published crate versions cannot be removed from crates.io.
  Yank any broken crate version with `cargo yank --version X.Y.Z <crate>`, correct the fault, and release a new patch
  version with this runbook. If the workflow failed before it published, the owner decides whether to delete the tag
