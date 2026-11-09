# bevy_kit_debug

Single implementation of the shared Bevy 0.20.1 debug diagnostics switch,
frame/entity diagnostic plugins, inspector input gate, and hidden FPS overlay
state. Consumers depend on this crate and pin a git revision. Copying the
helpers into a game repo creates a fork that will not receive later fixes.

A fix in this crate is **not** a fix in a product. The product is updated only
after it bumps `rev` and ships that upgrade. See [Fix propagation](#fix-propagation)
and `docs/commonality.md`.

## Why this crate

Two readable consumers already implement the same idea:

| Piece | cyber-xiuxian-factory (`8a117f6`) | ride-ready (`d496b1b`, added in `#108` / `250633a`) |
| --- | --- | --- |
| Frame + entity diagnostics | `prototypes/bevy-render/src/runtime_diagnostics.rs` | `crates/ride_ready_desktop/src/desktop/debug_tools.rs` |
| Env off switch | `XIUXIAN_DIAGNOSTICS` equals `"off"` (sampler only) | `RIDE_READY_DIAGNOSTICS` is trimmed `off` / `0` / `false` (skips plugins) |
| Render diagnostics | separate `XIUXIAN_RENDER_DIAGNOSTICS=on` | added whenever the main env is not off |
| FPS overlay | `ui_debug.rs`, `debug_assertions`, starts hidden, scene key + slot dock | same plugin, `debug_assertions`, starts hidden, `F3` |
| Input gate | `dev_inspector.rs` `InputGate(bool)` + `unblocked` | `DebugInputGate { blocked }` + `ride_input_allowed` |

g00 (`b4619f5`) has no `FpsOverlay` / inspector install yet (handbook still
lists issue `#167` as the adoption ticket). relic-seeker (`de21645`) has a BSN
explore preview and no debug recipe. Those two should depend on this crate
instead of copying either game.

This crate does **not** vendor `bevy-inspector-egui`, `bevy_egui`,
`bevy_mod_debugdump`, or `bevy/trace_chrome`. Both consumers already agree on
optional features and versions (`0.38.0` / `0.43.1` / `0.17.0`); keep those
optional in each app so default and test builds stay small.

## Shared contract

- `diagnostics_disabled`: trimmed `off`, `0`, or `false` means off. Unset,
  empty, and any other value mean on. Case-sensitive (`OFF` stays on).
- `KitDiagnosticsPlugin`: when enabled, adds `FrameTimeDiagnosticsPlugin` and
  `EntityCountDiagnosticsPlugin` if they are not already present. Construct
  with `from_env` or `enabled`; `is_enabled` reports that choice. It does not
  add `RenderDiagnosticsPlugin` unless the optional `render-diagnostics`
  feature is enabled. That path is compiled and tested with
  `--features render-diagnostics`; default tests do not enable it.
- `DebugInputGate`: missing resource allows input; `blocked` denies it.
  `block_while_open_or_just_closed(open, was_open)` keeps the close frame
  blocked so the toggle key is not also gameplay. `input_allowed` is the
  pure helper; `input_unblocked` is the Bevy run condition.
- `HiddenFpsOverlay`: starts with overlay and graph off; `toggle()` keeps them
  in sync; `apply_to` writes both flags into two independent `&mut bool`s.
  When assigning into nested fields of one config (for example Bevy's
  `FpsOverlayConfig.enabled` and `frame_time_graph_config.enabled`), use
  `flags()` or `apply_via` instead -- Rust rejects simultaneous mutable borrows
  of those fields through `apply_to`. Plugin install stays in the consumer
  because `FpsOverlayPlugin` needs `bevy_dev_tools` (UI). Call this type so
  that start-hidden / sync behavior is not reimplemented.

```rust
let (enabled, graph) = overlay.flags();
config.enabled = enabled;
config.frame_time_graph_config.enabled = graph;
```

### Release profile is not an automatic off switch

`KitDiagnosticsPlugin` has no `cfg(debug_assertions)` check. This matches
ride-ready: `from_env` with an unset env adds frame/entity diagnostics in
debug **and** release. cyber always installs those two plugins and only uses
the env for a local JSON sampler.

Do not claim a release build turns diagnostics off by itself.

| Behavior | Guaranteed here? | How to get it / how to verify |
| --- | --- | --- |
| Env `off` / `0` / `false` (trimmed) skips plugins via `from_env` | yes | `diagnostics_env_off_values`; example with `BEVY_KIT_DIAGNOSTICS=off` |
| Unset / empty / `OFF` / `on` leaves plugins on | yes | same test; example with unset env |
| Frame/entity plugins off automatically in release | **no** | Consumer `#[cfg(debug_assertions)] app.add_plugins(KitDiagnosticsPlugin::from_env("FOO_DIAGNOSTICS"));` or `KitDiagnosticsPlugin::enabled(cfg!(debug_assertions) && !diagnostics_disabled(std::env::var("FOO_DIAGNOSTICS").ok().as_deref()))` or launch with `FOO_DIAGNOSTICS=off` |
| `RenderDiagnosticsPlugin` | only with feature `render-diagnostics` **and** the plugin enabled | `cargo test -p bevy_kit_debug --features render-diagnostics` |
| FPS overlay absent in release | **no** (this crate does not install it) | Consumer must wrap `FpsOverlayPlugin` in `#[cfg(debug_assertions)]`, as cyber `ui_debug.rs` and ride-ready `install_fps_overlay` already do |
| Inspector / schedule dump / chrome trace | not in this crate | keep them as optional consumer features that default off |

ride-ready and cyber currently install frame/entity diagnostics in release.
Migrating them to `from_env` (ride-ready) or `enabled(true)` (cyber, if they
keep always-on plugins) preserves that. New consumers that want release-off
must use one of the consumer-side options above.

## Pin a revision

Pin a tested implementation revision. Do not use an unpinned git URL.

Lighting first landed at `f5f9b71d349bd23faccffc5d67356b318325b1d1`. The
first commit that contains this debug crate is:

```toml
bevy_kit_debug = { git = "https://github.com/attila-lin/bevy-kit", rev = "7697bcbd16dc53e86be13d1bc932b7c3b5a35674", package = "bevy_kit_debug" }
```

`7697bcb` is the merge commit of pull request #2 (lighting + debug on `main`).
The historical first implementation SHA of this crate alone was
`3b2765bf78613fdd097f2815885a8d75797656e7`. For new consumers, pin the current
SHA that passed QA instead of a branch name or an unpinned git URL. After the
`HiddenFpsOverlay::flags` helper lands, bump again to that merge SHA.

## Consumer status

Library present is not the same as a consumer upgrade. ride-ready adopted
via its own PR `#124`; other products still need their own pin bump.

| Consumer | Status | Notes |
| --- | --- | --- |
| ride-ready | adopted | PR `#124` merge `b6e2be4`; pin rev `7697bcbd16dc53e86be13d1bc932b7c3b5a35674`. Uses field assignment for FPS flags today; optional bump after `HiddenFpsOverlay::flags` merges. |
| cyber-xiuxian-factory | not upgraded | still uses local diagnostics + `InputGate` |
| g00 | not integrated | no local debug recipe yet; Bevy pin in the readable tree is `0.20.0` |
| relic-seeker | not integrated | no local debug recipe |

## Migration / replacement points

### ride-ready (closest match)

File: `crates/ride_ready_desktop/src/desktop/debug_tools.rs`.

1. Add the git dep above to `crates/ride_ready_desktop`.
2. Replace local `diagnostics_disabled` with `bevy_kit_debug::diagnostics_disabled`.
   The accepted values are the same (`off` / `0` / `false` plus trim).
3. Replace the `if !diagnostics_disabled(...) { app.add_plugins((FrameTime..., EntityCount..., Render...)) }`
   block with `app.add_plugins(KitDiagnosticsPlugin::from_env("RIDE_READY_DIAGNOSTICS"))`.
   To keep today's render-diagnostics behavior, enable feature
   `render-diagnostics`. Default kit behavior does **not** add
   `RenderDiagnosticsPlugin` (cyber treats that as an expensive opt-in).
4. Replace local `DebugInputGate` and `ride_input_allowed` with
   `bevy_kit_debug::{DebugInputGate, input_unblocked}`. Field name `blocked`
   stays the same. Call sites of `ride_input_allowed` become `input_unblocked`.
5. In `toggle_inspector`, replace `gate.blocked = open.open || was_open` with
   `gate.block_while_open_or_just_closed(open.open, was_open)`.
6. FPS: keep installing `FpsOverlayPlugin` under `debug_assertions`. Seed
   `enabled` / `frame_time_graph_config.enabled` from `HiddenFpsOverlay::hidden()`
   and use `HiddenFpsOverlay::toggle` plus `flags()` (or `apply_via`) on `F3`
   so graph sync is shared without disjoint borrows of one `FpsOverlayConfig`.
   `apply_to` remains for two independent `&mut bool`s. Hotkey `F3` stays
   local.
7. Delete the local `diagnostics_env_off_values` test; the crate covers it.
8. Leave `dev-inspector` / `dev-schedule` / `profile-trace` as local features
   with the versions already in the workspace.

### cyber-xiuxian-factory (same ideas, different edges)

Files: `prototypes/bevy-render/src/runtime_diagnostics.rs`,
`prototypes/bevy-render/src/ui_debug.rs`,
`prototypes/bevy-render/src/dev_inspector.rs`.

1. Add the git dep to `prototypes/bevy-render`.
2. Replace `std::env::var("XIUXIAN_DIAGNOSTICS").as_deref() != Ok("off")` with
   `!diagnostics_disabled(std::env::var("XIUXIAN_DIAGNOSTICS").ok().as_deref())`.
   This also treats `0` and `false` as off (compatible extension) and trims
   whitespace.
3. Do **not** blindly replace `install()` plugin adds with
   `KitDiagnosticsPlugin::from_env`. Today FrameTime + EntityCount are always
   added; the env only stops the JSON sampler (`SamplingPolicy.enabled`). To
   keep that behavior, keep the plugin adds (or call
   `KitDiagnosticsPlugin::enabled(true)`) and use `diagnostics_disabled` only
   for the sampler. Switching to `from_env` would stop installing the plugins
   when the env is off.
4. Keep `XIUXIAN_RENDER_DIAGNOSTICS=on` local. Do not enable crate feature
   `render-diagnostics`.
5. Replace `InputGate(pub bool)` and `unblocked` with `DebugInputGate` and
   `input_unblocked`. Call sites that read `.0` should read `.blocked`.
6. FPS overlay, scene docking, scene-configured hotkey, `PlaySystems` ordering,
   and the JSON sampler stay local. Use `HiddenFpsOverlay` only if the overlay
   flags themselves should follow the shared start-hidden / graph-sync rule.
7. Do not open a BSN ticket for this project from kit work.

### g00 and relic-seeker (new consumers)

Add `KitDiagnosticsPlugin::from_env` with a project-prefixed `*_DIAGNOSTICS`
variable. That call also enables diagnostics in release unless the env is off;
wrap it in `#[cfg(debug_assertions)]` or use `enabled(cfg!(debug_assertions)
&& !diagnostics_disabled(...))` if the release binary should not start them.
Install `FpsOverlayPlugin` under `debug_assertions` using
`HiddenFpsOverlay::hidden()`, and use `DebugInputGate` if an inspector feature
is added later. Do not copy `runtime_diagnostics.rs` or `debug_tools.rs`.
Enable crate feature `render-diagnostics` only if the game should add
`RenderDiagnosticsPlugin` whenever the main diagnostics plugin is enabled
(ride-ready today; not cyber).

g00 readable tree pins Bevy `0.20.0`; this crate targets `0.20.1`. Confirm
that pin before depending on the kit.

## Example

```sh
CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0   cargo run -p bevy_kit_debug --example debug_install

BEVY_KIT_DIAGNOSTICS=off CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0   cargo run -p bevy_kit_debug --example debug_install
```

The example is headless and prints whether the plugins were added. It is not a
GPU or overlay visual check.

## Tests

```sh
CARGO_BUILD_JOBS=2 cargo test -p bevy_kit_debug
CARGO_BUILD_JOBS=2 cargo test -p bevy_kit_debug --features render-diagnostics
CARGO_BUILD_JOBS=2 cargo clippy -p bevy_kit_debug --all-targets --features render-diagnostics -- -D warnings
```

## Fix propagation

1. Change the shared helper in this crate and add a regression test here.
2. Do not copy the same patch into game repositories.
3. Each consumer bumps `rev` to the SHA that contains the fix, then verifies
   its own remaining local glue (hotkeys, docking, render-diagnostics choice,
   sampler).
4. Record the new consumer pin. Until that bump happens, the product still
   runs the old copy or the old pin.

Verified inspector companion versions, for apps that already use them:

- `bevy-inspector-egui = 0.38.0`
- `bevy_egui = 0.43.1` with `render` and `bevy_ui`
- `bevy_mod_debugdump = 0.17.0`
- `profile-trace = ["bevy/trace_chrome"]`
