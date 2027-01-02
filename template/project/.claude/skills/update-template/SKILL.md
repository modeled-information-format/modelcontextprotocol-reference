---
name: update-template
description: Updates a generated project's published mcpref-* crate dependencies on a branch, repairs breaking changes, and reports the real result of `just check`. Use when the owner asks to update from the template or take a newer version of the mcpref crates.
---

# Take an update from the template

This project was generated from the MCP reference template. Its own crates live under `crates/`, and the template's
`mcpref-*` crates are versioned Cargo dependencies from crates.io. Updating means bumping those versions in `Cargo.toml`,
updating `Cargo.lock`, repairing any breaking changes in the project's crates, and verifying with `just check`.

## Rules

- **Work on a branch.** Never put an update on the default branch.
- **Never merge.** The owner merges, or tells you to with a plain yes.
- **Never pass a check by changing the check.** Do not weaken the `justfile`, a test, or a script to get past a failure.
- **Report the real result.** Give the output of `just check` as it was. Never say that it passed when it failed or did not run.
- **When you cannot go on, stop.** Report what failed, with its output, and leave the branch as it is.

## Steps

1. **Check the work tree.** Run `git status --porcelain`. If it prints any line, stop and tell the owner. Do not commit
   or stash the owner's changes yourself.
2. **Confirm the target version.** Read the current `mcpref-*` version in `Cargo.toml` and check the target version
   requested by the owner (or the latest published version of `mcpref-server` on crates.io). If the project already uses
   that version, report that and stop.
3. **Start a branch.** Run `git switch -c update-template`, or use the branch name the owner gives.
4. **Update `Cargo.toml`.** Raise the `version` of every `mcpref-*` dependency under `[workspace.dependencies]` in the
   root `Cargo.toml` to the target version. Keep all of the project's own crates, versions, and settings unchanged.
5. **Update `Cargo.lock`.** Run `cargo update --workspace` (or `cargo update -p mcpref-server` for a SemVer-compatible
   patch bump).
6. **Repair the project's crates.** Run `cargo check --workspace --all-targets`. If a breaking change in `mcpref-*`
   requires edits in the project's own crates, apply them according to the template's changelog.
7. **Run `just check`.** Keep its output.
   - If it passes, commit on the branch.
   - If it fails and you cannot repair it cleanly, stop, report the failure with its output, and leave the branch as it is.
8. **Hand over.** Report the old and new versions, what changed in `Cargo.toml`, `Cargo.lock`, and the project's crates,
   and the result of `just check`. If the owner wants a pull request, push the branch and open one. Never merge it.

## What the update does not do

Updating the `mcpref-*` crates does not change the project's pages, scripts, or workflows. If the newer template changed
one that the project needs, tell the owner rather than overwriting it silently.
