//! Gamepad disconnect latch: pause simulation, freeze virtual time, and
//! require a neutral pad before gameplay input is accepted again.

use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent};
use bevy::prelude::*;

/// Disconnect state shared by the gate systems.
///
/// On disconnect the latch can pause and freeze `Time<Virtual>` (opt in with
/// `pause_on_disconnect`).
/// Paused virtual time does not accumulate, so resume advances by one normal
/// frame instead of catching up the disconnected span. This is the
/// relic-seeker #22 fix (HP 300 -> 278 from replayed wall time): drive
/// simulation from `Time` / `Time<Virtual>` or `Time<Fixed>`, never from
/// `Instant` or `Time<Real>`, or the latch cannot protect it.
///
/// After reconnect, gameplay input stays gated until every pad is neutral
/// (no button held, both sticks inside the dead zone). Keyboard input is not
/// gated by this latch while the pad is away, so a player can still resume.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisconnectLatch {
    awaiting_reconnect: bool,
    require_recentre: bool,
    paused: bool,
    gated_this_frame: bool,
    /// Pause simulation on disconnect. Default `false`: a pause needs a
    /// screen that calls [`DisconnectLatch::resume`], or time stays frozen.
    pub pause_on_disconnect: bool,
    /// Also pause `Time<Virtual>` while paused. Default `true`.
    pub freeze_time: bool,
}

impl Default for DisconnectLatch {
    fn default() -> Self {
        Self {
            awaiting_reconnect: false,
            require_recentre: false,
            paused: false,
            gated_this_frame: false,
            pause_on_disconnect: false,
            freeze_time: true,
        }
    }
}

impl DisconnectLatch {
    pub fn awaiting_reconnect(&self) -> bool {
        self.awaiting_reconnect
    }

    pub fn requires_recentre(&self) -> bool {
        self.require_recentre
    }

    /// Whether the latch paused the simulation and no resume happened yet.
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Whether gamepad-derived gameplay input is gated this frame.
    pub fn gated(&self) -> bool {
        self.gated_this_frame
    }

    /// Require a neutral pad before gameplay input passes, for example after
    /// switching the active pad or leaving a rebind screen.
    pub fn require_recentre(&mut self) {
        self.require_recentre = true;
        self.gated_this_frame = true;
    }

    /// Enter the latched pause and freeze virtual time.
    pub fn pause(&mut self, time: &mut Time<Virtual>) {
        self.paused = true;
        if self.freeze_time {
            time.pause();
        }
    }

    /// Resume after an intentional player action. Unpauses virtual time
    /// without applying the paused span. Returns whether it was paused.
    pub fn resume(&mut self, time: &mut Time<Virtual>) -> bool {
        let was = self.paused;
        self.paused = false;
        if was && self.freeze_time {
            time.unpause();
        }
        was
    }

    /// Apply one connection change.
    pub fn on_connection(&mut self, connection: &GamepadConnection, time: &mut Time<Virtual>) {
        match connection {
            GamepadConnection::Disconnected => {
                self.awaiting_reconnect = true;
                self.require_recentre = true;
                if self.pause_on_disconnect && !self.paused {
                    self.pause(time);
                }
            }
            GamepadConnection::Connected { .. } => {
                if self.awaiting_reconnect {
                    self.awaiting_reconnect = false;
                    self.require_recentre = true;
                }
            }
        }
    }

    /// Observe pad neutrality once per frame. Returns whether gamepad
    /// gameplay input is gated this frame. Like the release gate, the state
    /// is snapshotted before the requirement clears, so the neutral frame
    /// itself is still gated.
    pub fn observe(&mut self, all_pads_neutral: bool) -> bool {
        let gated = self.require_recentre && !self.awaiting_reconnect;
        if gated && all_pads_neutral {
            self.require_recentre = false;
        }
        self.gated_this_frame = gated;
        gated
    }
}

/// No button held and both sticks inside `deadzone` (vector length).
pub fn pad_is_neutral(pad: &Gamepad, deadzone: f32) -> bool {
    pad.get_pressed().next().is_none()
        && pad.left_stick().length() <= deadzone
        && pad.right_stick().length() <= deadzone
}

pub(crate) fn track_connections(
    mut events: MessageReader<GamepadConnectionEvent>,
    mut latch: ResMut<DisconnectLatch>,
    mut time: ResMut<Time<Virtual>>,
) {
    for event in events.read() {
        latch.on_connection(&event.connection, &mut time);
    }
}
