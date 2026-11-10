//! Plugin wiring and the per-frame verdict.

use crate::gate::ReleaseGate;
use crate::latch::{DisconnectLatch, pad_is_neutral, track_connections};
use crate::sink::InputBlockers;
use bevy::input::InputSystems;
use bevy::prelude::*;

/// How the plugin decides that "everything is released" for the release gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReleaseObserve {
    /// Any keyboard key, mouse button, or gamepad button held keeps the gate
    /// armed. Simple and safe; a held movement key also delays the gate.
    #[default]
    AnyButton,
    /// The product calls [`ReleaseGate::observe`] itself with its own
    /// "any bound action held" set, before it reads action edges.
    Manual,
}

/// System set for the kit input systems (in `PreUpdate`, after Bevy input).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum KitInputSystems {
    /// Reads gamepad connection messages and updates the latch.
    Track,
    /// Observes releases / neutral pads and publishes [`InputVerdict`].
    Evaluate,
}

/// Per-frame result. Products read it instead of re-deriving the rules.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct InputVerdict {
    /// An [`InputBlockers`] reason is active (loading, inspector, ...).
    pub blocked: bool,
    /// The release gate drops edges this frame.
    pub release_gated: bool,
    /// A pad must return to neutral after reconnect before gameplay input.
    pub gamepad_gated: bool,
    /// The disconnect latch paused the simulation.
    pub paused: bool,
}

impl InputVerdict {
    /// Player gameplay input may be applied this frame. Pause is not part of
    /// this check: the pause screen still needs input to resume.
    pub fn gameplay_allowed(&self) -> bool {
        !self.blocked && !self.release_gated && !self.gamepad_gated
    }

    /// UI confirm/navigation edges may be applied this frame. Same as
    /// gameplay today; kept separate so products can diverge per screen.
    pub fn ui_allowed(&self) -> bool {
        !self.blocked && !self.release_gated && !self.gamepad_gated
    }
}

/// Run condition: gameplay input allowed this frame.
pub fn gameplay_input_allowed(verdict: Option<Res<InputVerdict>>) -> bool {
    verdict.is_none_or(|v| v.gameplay_allowed())
}

/// Run condition: UI edges allowed this frame.
pub fn ui_input_allowed(verdict: Option<Res<InputVerdict>>) -> bool {
    verdict.is_none_or(|v| v.ui_allowed())
}

/// Installs the gate resources and systems.
#[derive(Debug, Clone, Copy)]
pub struct KitInputPlugin {
    pub observe: ReleaseObserve,
    /// Stick length treated as neutral for the recentre requirement.
    pub recentre_deadzone: f32,
    /// Initial `DisconnectLatch::pause_on_disconnect`. Default `false`; only
    /// enable it when every screen that can see a disconnect offers resume.
    pub pause_on_disconnect: bool,
    /// Initial `DisconnectLatch::freeze_time`. Default `true`.
    pub freeze_time: bool,
}

impl Default for KitInputPlugin {
    fn default() -> Self {
        Self {
            observe: ReleaseObserve::AnyButton,
            recentre_deadzone: 0.2,
            pause_on_disconnect: false,
            freeze_time: true,
        }
    }
}

#[derive(Resource, Debug, Clone, Copy)]
struct KitInputConfig {
    observe: ReleaseObserve,
    recentre_deadzone: f32,
    was_blocked: bool,
}

impl Plugin for KitInputPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<DisconnectLatch>() {
            let mut latch = DisconnectLatch::default();
            latch.pause_on_disconnect = self.pause_on_disconnect;
            latch.freeze_time = self.freeze_time;
            app.insert_resource(latch);
        }
        app.init_resource::<ReleaseGate>()
            .init_resource::<InputBlockers>()
            .init_resource::<InputVerdict>()
            .insert_resource(KitInputConfig {
                observe: self.observe,
                recentre_deadzone: self.recentre_deadzone,
                was_blocked: false,
            })
            .configure_sets(
                PreUpdate,
                (KitInputSystems::Track, KitInputSystems::Evaluate)
                    .chain()
                    .after(InputSystems),
            )
            .add_systems(
                PreUpdate,
                (
                    track_connections.in_set(KitInputSystems::Track),
                    evaluate.in_set(KitInputSystems::Evaluate),
                ),
            );
    }
}

type HeldButtons<'w> = (
    Option<Res<'w, ButtonInput<KeyCode>>>,
    Option<Res<'w, ButtonInput<MouseButton>>>,
);

fn evaluate(
    mut config: ResMut<KitInputConfig>,
    mut gate: ResMut<ReleaseGate>,
    mut latch: ResMut<DisconnectLatch>,
    blockers: Res<InputBlockers>,
    mut verdict: ResMut<InputVerdict>,
    (keys, mouse): HeldButtons,
    pads: Query<&Gamepad>,
) {
    let blocked = blockers.is_blocked();
    if config.was_blocked && !blocked {
        gate.arm();
    }
    config.was_blocked = blocked;

    let any_pad_held = pads.iter().any(|pad| pad.get_pressed().next().is_some());
    if config.observe == ReleaseObserve::AnyButton {
        let any_held = any_pad_held
            || keys.is_some_and(|k| k.get_pressed().next().is_some())
            || mouse.is_some_and(|m| m.get_pressed().next().is_some());
        gate.observe(any_held);
    }
    let neutral = pads
        .iter()
        .all(|pad| pad_is_neutral(pad, config.recentre_deadzone));
    latch.observe(neutral);

    *verdict = InputVerdict {
        blocked,
        release_gated: gate.gated(),
        gamepad_gated: latch.gated(),
        paused: latch.is_paused(),
    };
}
