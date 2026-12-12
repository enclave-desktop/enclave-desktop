# Design — Cargo workspace with a minimal GPUI window and a test

Item: https://github.com/enclave-desktop/enclave-desktop/issues/1

## Approach

One Cargo workspace at the repository root with a single application crate at `crates/app`,
package and binary name `enclave-desktop`, depending on `gpui` pinned to `0.3.0` from crates.io.
`main.rs` starts a GPUI application, opens one window titled "Enclave Desktop", and renders an
empty root view. The title string lives in one definition shared by the binary and a unit test.

Design-for-reuse check: the checkout at a68ac24 tracks only `LICENSE` (`LICENSE:1-4`); there is no
existing build file, crate, module, CI job or lint config to reuse or extend, so every mechanism
this change introduces is new. There is no rejected reuse option to record: no candidate existed.

## Components and interfaces

New files only; nothing existing is modified except `Cargo.lock` being created.

- `Cargo.toml` (root): `[workspace]` with `members = ["crates/app"]` and `resolver = "2"`, plus
  `[workspace.package]` fields (edition, license = "Apache-2.0") that the app crate inherits.
  Root package settings stay minimal; `cargo metadata --no-deps` at the root must resolve the
  member (requirement 1).
- `crates/app/Cargo.toml`: package `enclave-desktop`, `edition` inherited from the workspace,
  `[[bin]] name = "enclave-desktop"` implied by `src/main.rs`, and
  `gpui = "=0.3.0"` as the only runtime dependency. Exact pin, because requirement 5 wants a
  reproducible resolution and the repo has no upgrade process yet; `Cargo.lock` is committed at
  the workspace root.
- `crates/app/src/title.rs`: `pub const APP_TITLE: &str = "Enclave Desktop";` — the single
  definition of the window title (requirements 2 and 3 both read it).
- `crates/app/src/main.rs`: builds the GPUI application and opens the window. GPUI 0.3.0's public
  API (https://docs.rs/gpui/0.3.0/gpui/struct.Application.html) exposes
  `Application::new().run(|cx: &mut App| ...)`, and `App` exposes
  `open_window(options, build_root_view)` ("Opens a new window with the given option and the root
  view returned by the given function",
  https://docs.rs/gpui/0.3.0/gpui/struct.App.html). The window is opened with
  `WindowOptions::default()` overridden by
  `titlebar: Some(TitlebarOptions { title: Some(crate::title::APP_TITLE.into()), ..Default::default() })`;
  `WindowOptions` and `TitlebarOptions` are plain structs with public fields and default
  constructors (https://docs.rs/gpui/0.3.0/gpui/struct.WindowOptions.html,
  https://docs.rs/gpui/0.3.0/gpui/struct.TitlebarOptions.html). `TitlebarOptions::title` is
  documented as "The initial title of the window". The root view is a unit struct implementing
  GPUI's `Render` trait returning an empty `div()`; no assets, styles or actions are registered.
  `main` calls `Application::new().run(...)`, whose platform run loop blocks until quit, so the
  process stays alive while the window is open and exits when it closes.
- `crates/app/src/title.rs` also carries `#[cfg(test)] mod tests` with one test asserting
  `APP_TITLE == "Enclave Desktop"` and that `APP_TITLE` is non-empty, exercising the workspace's
  test harness end to end (requirement 3).

Interfaces to later changes: later crates join `members`; the app crate's `src/` grows views and
state behind `main.rs`; `APP_TITLE` is the one place the product name appears for now.

## Error handling

The skeleton has no fallible behavior of its own to handle: `main` constructs the application and
opens the window; GPUI panics on platform failure at startup, which surfaces as a non-zero exit
under `cargo run`. No logging, config or recovery layer is introduced at this size. Clippy runs
with `-D warnings`, so any skeleton lint failure is a build failure, not a warning.

## Testing strategy

- Unit: the `title.rs` test runs under `cargo test` in the workspace and fails if the shared title
  definition changes (requirement 3).
- Gate: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and
  `cargo test` must pass in the implementation PR's worktree; the instance rules make this change
  the first one bound by that gate.
- Manual QA (verification level per triage): on macOS with a window server session, `cargo run`
  presents exactly one window titled "Enclave Desktop". This criterion is not asserted in CI:
  opening a window needs a display server, which the repo has no CI to provide (and CI changes
  are out of scope).

## Dependency and supply-chain notes

- `gpui` 0.3.0 is published on crates.io (`cargo search gpui` reports `gpui = "0.3.0"`); its
  `cargo info gpui` license is Apache-2.0, matching `LICENSE:1-4` (requirement 6). Repository:
  https://github.com/zed-industries/gpui.
- Pinning `=0.3.0` plus a committed `Cargo.lock` fixes the full transitive resolution. The
  transitive set is unknown until the first lock resolution runs; the implementation records the
  resolved crate count in its PR body. Default features are used unchanged; no feature is enabled
  beyond GPUI's defaults (font-kit, wayland, x11, windows-manifest per `cargo info gpui`), and no
  GPUI feature flag is toggled by this change.
- No binary artifact is fetched, vendored or committed; only crate sources resolved through the
  lockfile. The installer's binary bundling is out of scope and routed to the spec route when it
  first lands, per the instance rules.
- `cargo info gpui` reports `rust-version: unknown`, so the MSRV is unverified; the implementation
  builds with the current stable toolchain and records the toolchain version if a minimum
  becomes discoverable.

## Open questions

1. Pin style for `gpui`: exact `=0.3.0` (chosen above) versus caret `0.3`. Exact is recommended
   while the repo has no upgrade cadence; a human may prefer caret to pick up patch releases.
2. Crate layout: `crates/app` (chosen, leaves room for later workspace members such as an
   installer or CLI crate) versus a root package `enclave-desktop`. `crates/app` is recommended
   because the project goal already names at least one more deliverable (the installer).
3. Whether the later installer crate should live in this same workspace or a separate one; not
   decided here, out of scope for this change.
