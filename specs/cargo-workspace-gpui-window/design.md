# Design — Cargo workspace with a minimal GPUI window and a test

Item: https://github.com/enclave-desktop/enclave-desktop/issues/1

## Approach

One Cargo workspace at the repository root with a single application crate at `crates/app`,
package and binary name `enclave-desktop`, depending on `gpui-kit` pinned to `0.13.0` from
crates.io. `gpui-kit` is this project's GPUI dependency by the decision of record recorded in the
dependency notes below: a human ruled on the spec PR that the crate to use is `gpui-kit`, not
`gpui`. `gpui-kit` re-exports the GPUI API so an application lists `gpui-kit` alone
(https://docs.rs/gpui-kit/0.13.0/gpui_kit/). `main.rs` starts the GPUI application through the
gpui-kit entry points, opens one window titled "Enclave Desktop", and renders an empty root view.
The title string lives in one definition shared by the binary and a unit test.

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
  `gpui-kit = "=0.13.0"` as the only runtime dependency. The application lists `gpui-kit` alone:
  the crate's documentation states "GPUI itself is published as a family of gpui-pre-* crates that
  move together. This crate depends on the matching set for you, so an application lists gpui-kit
  alone", and `use gpui_kit::*;` is GPUI
  (https://docs.rs/gpui-kit/0.13.0/gpui_kit/). Exact pin, because requirement 5 wants a
  reproducible resolution and the repo has no upgrade process yet; `Cargo.lock` is committed at
  the workspace root.
- `crates/app/src/title.rs`: `pub const APP_TITLE: &str = "Enclave Desktop";` — the single
  definition of the window title (requirements 2 and 3 both read it).
- `crates/app/src/main.rs`: builds the GPUI application and opens the window through gpui-kit's
  documented entry points (https://docs.rs/gpui-kit/0.13.0/gpui_kit/):
  `gpui_kit::application()` constructs the application, `.with_assets(gpui_kit::assets::Assets)`
  installs the bundled assets, `.run(|cx| { gpui_kit::init(cx); ... })` initializes the enabled
  layers and enters the platform run loop, and
  `gpui_kit::open_window(window_options, cx, |_, cx| cx.new(|_| Root))` opens the
  window, returning a result the code handles with `.expect("failed to open window")` exactly as
  the crate's own example does. The `window_options` value is built as one construction:
  `WindowOptions { titlebar: Some(TitlebarOptions { title: Some(crate::title::APP_TITLE.into()), ..TitlebarOptions::default() }), ..WindowOptions::default() }`;
  there is no separate `WindowOptions::default()` call, because a fully defaulted
  `WindowOptions` carries no titlebar title and would open an untitled window.
  `gpui_kit::*` re-exports `WindowOptions` and `TitlebarOptions`, both plain structs with public
  fields and default constructors, and the crate documents `TitlebarOptions` as "The options that
  can be configured for a window's titlebar" with `title` as the initial window title
  (https://docs.rs/gpui-kit/0.13.0/gpui_kit/). The root view is a unit struct implementing
  GPUI's `Render` trait returning an empty `div()`; no actions are registered and no component is
  rendered. `main` calls the full chain above, whose platform run loop blocks until the
  application quits. This change registers no window-close handling and quits nowhere; the spec
  asserts no process-lifetime behavior for after the window closes (requirement 2 boundary), only
  that the window opens.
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
  definition stops being the exact non-empty string "Enclave Desktop". It observes only that
  definition, not the window setup consuming it; window-title verification is the manual-QA
  acceptance of requirement 2 (requirement 3).
- Gate: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and
  `cargo test` must pass in the implementation PR's worktree; the instance rules make this change
  the first one bound by that gate.
- Manual QA (verification level per triage): on macOS with a window server session, `cargo run`
  presents exactly one window titled "Enclave Desktop". This criterion is not asserted in CI:
  opening a window needs a display server, which the repo has no CI to provide (and CI changes
  are out of scope).

## Dependency and supply-chain notes

- Decision of record: the GPUI dependency is `gpui-kit`, not `gpui`. Ruled by jeffmaury on the
  spec PR at 2026-12-12T18:25:02Z
  (https://github.com/enclave-desktop/enclave-desktop/pull/2#issuecomment-7657378595: "The create
  to use is gpui-kit not gpui"); recorded on the item at pass 1. Every later change to this repo
  builds its GPUI dependency through `gpui-kit` unless a human revisits this.
- `gpui-kit` 0.13.0 is published on crates.io (`cargo search gpui-kit` reports
  `gpui-kit = "0.13.0"`); its `cargo info gpui-kit` license is Apache-2.0, matching `LICENSE:1-4`
  (requirement 6). Repository: https://github.com/longbridge/gpui-kit.
- Pinning `=0.13.0` plus a committed `Cargo.lock` fixes the full transitive resolution. The
  transitive set is unknown until the first lock resolution runs; the implementation records the
  resolved dependency set — every locked crate's name and exact version — in its PR body, together
  with each locked crate's license and the outcome of an advisory scan of the locked set
  (`cargo audit` or a named equivalent), stating when the tool is unavailable (requirements 5 and
  6). A crate count alone does not satisfy this: triage routed the dependency-sourcing section to
  security review, so the resolved names, versions and licenses must be visible to that reviewer.
  The tree is larger than listing `gpui` alone: gpui-kit's
  default features pull the gpui-pre family (`gpui`, `gpui_platform`, `gpui_web`), `gpui-base`,
  `gpui-component` and `gpui-kit-assets`, plus `x11` and `web-threads`
  (`cargo info gpui-kit`). Feature trimming (`default-features = false`) was considered and
  rejected for this first change: the crate's documented startup path (`application()`,
  `with_assets`, `init`) is what the default features exercise, and trimming them risks a window
  that fails to open on macOS. Trimming is recorded as an explicit follow-up change (open
  question 4), not part of this one.
- No binary artifact is fetched, vendored or committed; only crate sources resolved through the
  lockfile. The installer's binary bundling is out of scope and routed to the spec route when it
  first lands, per the instance rules.
- `cargo info gpui-kit` reports `rust-version: unknown`, so the MSRV is unverified; the
  implementation builds with the current stable toolchain and records the toolchain version if a
  minimum becomes discoverable.

## Open questions

1. Pin style for `gpui-kit`: exact `=0.13.0` (chosen above) versus caret `0.13`. Exact is
   recommended while the repo has no upgrade cadence; a human may prefer caret to pick up patch
   releases.
2. Crate layout: `crates/app` (chosen, leaves room for later workspace members such as an
   installer or CLI crate) versus a root package `enclave-desktop`. `crates/app` is recommended
   because the project goal already names at least one more deliverable (the installer).
3. Whether the later installer crate should live in this same workspace or a separate one; not
   decided here, out of scope for this change.
4. Feature trimming of the `gpui-kit` default features (`default-features = false` plus only the
   macOS-relevant features) to drop `gpui_web`, `web-threads` and `x11` from the locked tree.
   Deferred out of this change because the documented startup path exercises the default
   features; it needs its own change with the skeleton building, so the follow-up lives here and
   in the item record rather than only in prose. A later run should route it as a new item.
