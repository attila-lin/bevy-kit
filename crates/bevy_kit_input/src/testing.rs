//! Test fixtures: drive gamepad connect/disconnect/button/axis messages
//! through Bevy's real input pipeline without a device.
//!
//! Helpers named `write_*` only queue messages; call `app.update()` after.
//! Helpers without the prefix also run one update.

use crate::plugin::KitInputPlugin;
use bevy::input::InputPlugin;
use bevy::input::gamepad::{
    GamepadAxis, GamepadButton, GamepadConnection, GamepadConnectionEvent,
    RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent,
};
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

/// Fixed frame step used by [`input_test_app`].
pub const TEST_FRAME: Duration = Duration::from_millis(100);

/// `MinimalPlugins` + `InputPlugin` + [`KitInputPlugin`], with a manual
/// 100 ms time step so time assertions are deterministic.
pub fn input_test_app(plugin: KitInputPlugin) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, InputPlugin, plugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(TEST_FRAME));
    // First update initialises time; later updates advance by TEST_FRAME.
    app.update();
    app
}

pub fn write_connect(app: &mut App, pad: Entity) {
    app.world_mut().write_message(GamepadConnectionEvent::new(
        pad,
        GamepadConnection::Connected {
            name: "kit test pad".into(),
            vendor_id: None,
            product_id: None,
        },
    ));
}

pub fn write_disconnect(app: &mut App, pad: Entity) {
    app.world_mut().write_message(GamepadConnectionEvent::new(
        pad,
        GamepadConnection::Disconnected,
    ));
}

pub fn write_button(app: &mut App, pad: Entity, button: GamepadButton, value: f32) {
    app.world_mut()
        .write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(
            pad, button, value,
        )));
}

pub fn write_axis(app: &mut App, pad: Entity, axis: GamepadAxis, value: f32) {
    app.world_mut()
        .write_message(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(
            pad, axis, value,
        )));
}

/// Spawn a pad entity, connect it, and update once.
pub fn connect_new_pad(app: &mut App) -> Entity {
    let pad = app.world_mut().spawn_empty().id();
    write_connect(app, pad);
    app.update();
    pad
}

/// Reconnect an existing pad entity and update once.
pub fn reconnect(app: &mut App, pad: Entity) {
    write_connect(app, pad);
    app.update();
}

pub fn disconnect(app: &mut App, pad: Entity) {
    write_disconnect(app, pad);
    app.update();
}

pub fn press(app: &mut App, pad: Entity, button: GamepadButton) {
    write_button(app, pad, button, 1.0);
    app.update();
}

pub fn release(app: &mut App, pad: Entity, button: GamepadButton) {
    write_button(app, pad, button, 0.0);
    app.update();
}

/// Press and release `button` inside one frame.
pub fn tap_same_frame(app: &mut App, pad: Entity, button: GamepadButton) {
    write_button(app, pad, button, 1.0);
    write_button(app, pad, button, 0.0);
    app.update();
}

pub fn set_axis(app: &mut App, pad: Entity, axis: GamepadAxis, value: f32) {
    write_axis(app, pad, axis, value);
    app.update();
}

/// Whether `button` produced a just-pressed edge on `pad` this frame.
pub fn just_pressed(app: &App, pad: Entity, button: GamepadButton) -> bool {
    app.world()
        .get::<Gamepad>(pad)
        .is_some_and(|g| g.just_pressed(button))
}
