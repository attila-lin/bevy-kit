# bevy_kit_input

Shared Bevy 0.20.1 input *mechanics*. Products keep key bindings, action
maps, focus targets, and UI widgets.

| Piece | What it owns | Evidence |
| --- | --- | --- |
| `InputOwnership<K>` | stack of owners; top entry owns input; `close` arms the release gate | relic-seeker #18 (focus stack + modal ownership) |
| `ReleaseGate` | after a transition, drop edges until held buttons are up; a same-frame press+release is still gated | relic-seeker #22 (tap leaked to next screen), cyber #117 (swallow on settings return) |
| `DisconnectLatch` | on pad disconnect: require a neutral pad after reconnect; opt-in pause of `Time<Virtual>` | relic-seeker #22 (resume replayed paused time, HP 300 -> 278), cyber #117 (stick recentre) |
| `InputBlockers` | named reasons (loading, inspector) that drop player input; arms the gate when the last clears | ride-ready #120 (drop input while loading) |
| `testing` | fake gamepad connect / disconnect / button / axis messages through Bevy's real `InputPlugin` | all three |

## `DisconnectLatch`: pausing is opt-in

Since bevy-kit #6 the default is `pause_on_disconnect = false`: a disconnect
only arms the recentre gate. When enabled, a disconnect pauses
`Time<Virtual>` and reconnecting does not resume it; the game must call
`DisconnectLatch::resume` (usually from its pause menu). Enable it only where
a resume path exists, or the clock stays frozen.

- Whole game has a pause screen: `KitInputPlugin { pause_on_disconnect: true, ..default() }`.
  `freeze_time` (default `true`) is also a plugin field.
- Only some screens can resume (relic-seeker battle): leave the plugin
  default, set `latch.pause_on_disconnect = true` on `OnEnter`, and on
  `OnExit` set it back to `false` and call `latch.resume(&mut time)`.
- A `DisconnectLatch` inserted before the plugin is kept as is.

Reported by relic-seeker #34 and ride-ready #126.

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
