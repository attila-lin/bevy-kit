# bevy_kit_input

Shared Bevy 0.20.1 input *mechanics*. Products keep key bindings, action
maps, focus targets, and UI widgets.

| Piece | What it owns | Evidence |
| --- | --- | --- |
| `InputOwnership<K>` | stack of owners; top entry owns input; `close` arms the release gate | relic-seeker #18 (focus stack + modal ownership) |
| `ReleaseGate` | after a transition, drop edges until held buttons are up; a same-frame press+release is still gated | relic-seeker #22 (tap leaked to next screen), cyber #117 (swallow on settings return) |
| `DisconnectLatch` | on pad disconnect: pause, pause `Time<Virtual>`, require a neutral pad after reconnect | relic-seeker #22 (resume replayed paused time, HP 300 -> 278), cyber #117 (stick recentre) |
| `InputBlockers` | named reasons (loading, inspector) that drop player input; arms the gate when the last clears | ride-ready #120 (drop input while loading) |
| `testing` | fake gamepad connect / disconnect / button / axis messages through Bevy's real `InputPlugin` | all three |

## `DisconnectLatch`: scope the pause to screens that can resume

With the default `pause_on_disconnect = true`, any pad disconnect pauses
`Time<Virtual>`, on every screen. Reconnecting does not resume time on its
own; the game must call `DisconnectLatch::resume` (usually from its pause
menu). If a screen has no pause UI, a disconnect there leaves the clock
frozen with no way back.

Enable it only on screens that own a resume path, for example:

- `OnEnter(Battle)`: `latch.pause_on_disconnect = true`.
- `OnExit(Battle)`: `latch.pause_on_disconnect = false`, then
  `latch.resume(&mut time)` so a pause taken in battle does not leak out.

Set `pause_on_disconnect = false` at startup if the game has no pause screen
at all; the recentre gate after reconnect still works. (Reported by
relic-seeker #34.)

## Install

```toml
bevy_kit_input = { git = "https://github.com/attila-lin/bevy-kit", rev = "<merge sha>", package = "bevy_kit_input" }
```

Pin the merge SHA of the PR that added this crate (or a later QA'd SHA). Do
not depend on an unpinned branch.

```rust
use bevy_kit_input::*;

app.add_plugins(KitInputPlugin::default())
    .init_resource::<InputOwnership<MyFocus>>()
    .add_systems(Update, gameplay_input.run_if(gameplay_input_allowed));
```

The plugin runs in `PreUpdate` after Bevy's `InputSystems`
(`KitInputSystems::{Track, Evaluate}`) and writes `InputVerdict`.

- Transitions: `ownership.close(&MyFocus::Settings, &mut gate)` or
  `gate.arm()` when a screen returns.
- Loading: `blockers.set("loading", !ready)`. Replaces a local
  `input_allowed` / `StartupGate` run condition (ride-ready keeps
  `StartupGate` itself for the splash).
- Disconnect: the latch pauses on its own. Resume from your pause UI with
  `latch.resume(&mut time_virtual)`; it never fabricates a confirm.
- Product action maps: use `KitInputPlugin { observe: ReleaseObserve::Manual,
  .. }` and call `gate.observe(any_bound_action_held)` yourself before
  reading edges (relic-seeker's `ActionsPressed`). The default
  `ReleaseObserve::AnyButton` treats any key, mouse button, or pad button as
  held.
- Switching the active pad or leaving a rebind screen:
  `latch.require_recentre()` (cyber `armed = false`).

## Time rule

The latch pauses `Time<Virtual>`. Paused virtual time does not accumulate, so
resume advances by one normal frame. This only protects simulation that reads
`Time` / `Time<Virtual>` / `Time<Fixed>`. Combat clocks driven by `Instant` or
`Time<Real>` (the relic-seeker #22 bug) still catch up; move them to virtual
time when adopting.

## Not included

Key bindings, chords, rebinding UI, focus targets / navigation geometry,
pause menus, and keyboard gating while a pad is away (keyboard stays usable
so the player can resume).

## Tests

```sh
CARGO_BUILD_JOBS=2 cargo test -p bevy_kit_input
```

Regressions: same-frame tap does not leak; held confirm after close is
swallowed; disconnect pause does not apply accumulated time; reconnect
requires recentre; held button across reconnect does not replay; loading sink
drops input and gates the first playable frame; ownership routes to the top
owner only.
