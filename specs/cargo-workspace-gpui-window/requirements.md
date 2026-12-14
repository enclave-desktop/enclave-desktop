# Requirements — Cargo workspace with a minimal GPUI window and a test

Item: https://github.com/enclave-desktop/enclave-desktop/issues/1

## Problem

The repository contains no Rust code: the checkout at a68ac24 tracks exactly one file, the
Apache-2.0 license (`LICENSE:1-4`). The project's goal is a Rust/GPUI desktop application for
managing Eclipse Enclave sandboxes, so the first change must create the build skeleton every later
change builds against.

## Desired outcome

A clean checkout builds, lints and tests a Cargo workspace whose application binary opens one
GPUI window titled "Enclave Desktop" on macOS.

## Scope

In scope: the Cargo workspace, one application crate, its GPUI dependency, and one unit test.
Out of scope, per the item: CI changes and the installer. Both stay untouched.

## Requirements

1. **Workspace.** The repository root contains a `Cargo.toml` that declares a Cargo workspace
   resolving every crate in the repository.
   - Acceptance: `cargo metadata --format-version 1 --no-deps` run at the root exits 0 and lists
     the application crate as a workspace member.
   - Acceptance: no directory outside the workspace root is referenced; a clean clone contains no
     orphan crate directory the workspace does not resolve.
2. **Application binary.** The workspace contains one application crate with a binary target that,
   when run on macOS with a window server session available, opens exactly one window titled
   "Enclave Desktop".
   - Acceptance: `cargo run` from the workspace root starts the app and presents one window whose
     title bar reads "Enclave Desktop".
   - Acceptance: the app does not open a second window.
   - Boundary: run outside a window server session (headless CI), `cargo run` is not asserted; the
     window criterion is manual QA on macOS, per the item's done-when.
   - Boundary: process lifetime after that window is closed is out of scope. The item's done-when
     requires only that `cargo run` opens the window; no acceptance asserts that the app exits on
     window close.
3. **Unit test.** The workspace contains at least one unit test that executes under `cargo test`
   and asserts observable behavior of the skeleton.
   - Acceptance: `cargo test` runs at least one test in the application crate and reports 0
     failures.
   - Acceptance: the test fails if the shared title definition stops being the exact non-empty
     string "Enclave Desktop". Whether the window setup still consumes that definition is not
     observable from the unit test; it is covered by the manual-QA acceptance of requirement 2.
4. **Gate.** The instance PR gate passes in the crate's worktree.
   - Acceptance: `cargo fmt --all -- --check` exits 0.
   - Acceptance: `cargo clippy --all-targets -- -D warnings` exits 0.
   - Acceptance: `cargo test` exits 0.
5. **Dependency sourcing.** The GPUI dependency comes from crates.io as the `gpui-kit` crate,
   pinned, with the lockfile committed.
   - Acceptance: `crates` resolved by `Cargo.lock` are all reachable from crates.io; the app crate's
     manifest declares no git or path dependency on a GPUI checkout.
   - Acceptance: `Cargo.lock` is committed at the workspace root.
   - Acceptance: the implementation PR records the resolved dependency set — every crate name and
     exact version locked by `Cargo.lock` — in its PR body, together with the outcome of an
     advisory scan of that locked set (`cargo audit` or a named equivalent), stating explicitly
     when the tool was unavailable.
   - Acceptance: no compiled or vendored binary is committed to the repository.
6. **License compatibility.** The added dependency's license is compatible with the repository's
   Apache-2.0 license (`LICENSE:1-4`).
   - Acceptance: `cargo info gpui-kit` reports license Apache-2.0, and the crate's license field is
     recorded in the design.
   - Acceptance: once `Cargo.lock` resolves, the implementation PR records each locked crate's
     license alongside the resolved dependency set (requirement 5) and flags any license that is
     not permissive for redistribution under the repository's Apache-2.0 before the PR is merged.

## What must stay unchanged

- `LICENSE` keeps its current content and path.
- No file under `factory/` and no file under `.github/workflows/` is modified, added or deleted.
- The repository gains no CI configuration, no installer, and no sandbox-management behavior; this
  change is only the skeleton.
