//! Regression tests for the bugs each product hit before this crate existed.

use bevy::input::gamepad::{GamepadAxis, GamepadButton};
use bevy::prelude::*;
use bevy_kit_input::testing::*;
use bevy_kit_input::*;

/// Product-side stand-in: records Confirm edges that survived the verdict,
/// tagged with the owner that received them.
#[derive(Resource, Default)]
struct Delivered(Vec<(Owner, &'static str)>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Owner {
    World,
    Dialogue,
    Settings,
}

fn deliver(
    verdict: Res<InputVerdict>,
    ownership: Res<InputOwnership<Owner>>,
    pads: Query<&Gamepad>,
    mut out: ResMut<Delivered>,
) {
    if !verdict.gameplay_allowed() {
        return;
    }
    let Some(owner) = ownership.top().copied() else {
        return;
    };
    for pad in &pads {
        if pad.just_pressed(GamepadButton::South) {
            out.0.push((owner, "confirm"));
        }
        if pad.pressed(GamepadButton::East) {
            out.0.push((owner, "guard"));
        }
        if pad.left_stick().length() > 0.5 {
            out.0.push((owner, "move"));
        }
    }
}

fn app() -> App {
    app_with(KitInputPlugin::default())
}

fn app_with(plugin: KitInputPlugin) -> App {
    let mut app = input_test_app(plugin);
    app.init_resource::<Delivered>()
        .init_resource::<InputOwnership<Owner>>()
        .add_systems(Update, deliver);
    app.world_mut()
        .resource_mut::<InputOwnership<Owner>>()
        .push(Owner::World);
    app
}

fn take(app: &mut App) -> Vec<(Owner, &'static str)> {
    std::mem::take(&mut app.world_mut().resource_mut::<Delivered>().0)
}

fn close(app: &mut App, owner: Owner) {
    let world = app.world_mut();
    world.resource_scope(|world, mut gate: Mut<ReleaseGate>| {
        world
            .resource_mut::<InputOwnership<Owner>>()
            .close(&owner, &mut gate);
    });
}

#[test]
fn same_frame_press_and_release_does_not_leak_past_the_gate() {
    let mut app = app();
    let pad = connect_new_pad(&mut app);
    app.world_mut()
        .resource_mut::<InputOwnership<Owner>>()
        .push(Owner::Dialogue);
    close(&mut app, Owner::Dialogue);
    tap_same_frame(&mut app, pad, GamepadButton::South);
    assert!(take(&mut app).is_empty(), "release-frame Confirm leaked");
    assert!(!app.world().resource::<ReleaseGate>().is_armed());
    press(&mut app, pad, GamepadButton::South);
    assert_eq!(take(&mut app), vec![(Owner::World, "confirm")]);
}

#[test]
fn held_confirm_after_close_is_swallowed_until_release() {
    let mut app = app();
    let pad = connect_new_pad(&mut app);
    app.world_mut()
        .resource_mut::<InputOwnership<Owner>>()
        .push(Owner::Settings);
    press(&mut app, pad, GamepadButton::South);
    assert_eq!(take(&mut app), vec![(Owner::Settings, "confirm")]);
    close(&mut app, Owner::Settings);
    app.update();
    assert!(take(&mut app).is_empty());
    release(&mut app, pad, GamepadButton::South);
    press(&mut app, pad, GamepadButton::South);
    assert_eq!(take(&mut app), vec![(Owner::World, "confirm")]);
}

#[test]
fn disconnect_pause_does_not_apply_accumulated_time_on_resume() {
    let mut app = app_with(KitInputPlugin {
        pause_on_disconnect: true,
        ..default()
    });
    let pad = connect_new_pad(&mut app);
    disconnect(&mut app, pad);
    assert!(app.world().resource::<DisconnectLatch>().is_paused());
    assert!(app.world().resource::<Time<Virtual>>().is_paused());
    let before = app.world().resource::<Time<Virtual>>().elapsed();
    for _ in 0..100 {
        app.update(); // 10 s of real time while the pad is away
    }
    assert_eq!(app.world().resource::<Time<Virtual>>().elapsed(), before);
    reconnect(&mut app, pad);
    let world = app.world_mut();
    world.resource_scope(|world, mut latch: Mut<DisconnectLatch>| {
        latch.resume(&mut world.resource_mut::<Time<Virtual>>());
    });
    app.update();
    let after = app.world().resource::<Time<Virtual>>().elapsed();
    assert_eq!(
        after - before,
        TEST_FRAME,
        "resume caught up the disconnected span"
    );
    let real = app.world().resource::<Time<Real>>().elapsed();
    assert!(real >= before + TEST_FRAME * 100);
}

#[test]
fn default_plugin_does_not_freeze_time_on_disconnect() {
    // ride-ready#126 / relic-seeker#34: a product without a resume screen
    // must not lose its clock forever after one disconnect.
    let mut app = app();
    let pad = connect_new_pad(&mut app);
    disconnect(&mut app, pad);
    assert!(!app.world().resource::<DisconnectLatch>().is_paused());
    assert!(!app.world().resource::<Time<Virtual>>().is_paused());
    let before = app.world().resource::<Time<Virtual>>().elapsed();
    app.update();
    assert!(app.world().resource::<Time<Virtual>>().elapsed() > before);
    // The recentre gate still arms without a pause.
    assert!(
        app.world()
            .resource::<DisconnectLatch>()
            .awaiting_reconnect()
    );
    reconnect(&mut app, pad);
    assert!(!app.world().resource::<Time<Virtual>>().is_paused());
}

#[test]
fn preinserted_latch_is_kept_by_plugin() {
    let mut app = App::new();
    let mut latch = DisconnectLatch::default();
    latch.pause_on_disconnect = true;
    latch.freeze_time = false;
    app.insert_resource(latch);
    app.add_plugins(KitInputPlugin::default());
    let kept = app.world().resource::<DisconnectLatch>();
    assert!(kept.pause_on_disconnect && !kept.freeze_time);
}

#[test]
fn reconnect_requires_stick_recentre_before_gameplay_input() {
    let mut app = app();
    let pad = connect_new_pad(&mut app);
    set_axis(&mut app, pad, GamepadAxis::LeftStickX, 1.0);
    assert_eq!(take(&mut app), vec![(Owner::World, "move")]);
    disconnect(&mut app, pad);
    take(&mut app);
    // Reconnect with the stick still deflected.
    write_connect(&mut app, pad);
    write_axis(&mut app, pad, GamepadAxis::LeftStickX, 1.0);
    app.update();
    for _ in 0..3 {
        app.update();
    }
    assert!(take(&mut app).is_empty(), "deflected stick drove gameplay");
    assert!(
        app.world()
            .resource::<DisconnectLatch>()
            .requires_recentre()
    );
    set_axis(&mut app, pad, GamepadAxis::LeftStickX, 0.0);
    assert!(
        !app.world()
            .resource::<DisconnectLatch>()
            .requires_recentre()
    );
    set_axis(&mut app, pad, GamepadAxis::LeftStickX, 1.0);
    assert_eq!(take(&mut app), vec![(Owner::World, "move")]);
}

#[test]
fn held_button_across_reconnect_does_not_replay() {
    let mut app = app();
    let pad = connect_new_pad(&mut app);
    press(&mut app, pad, GamepadButton::South);
    take(&mut app);
    disconnect(&mut app, pad);
    write_connect(&mut app, pad);
    write_button(&mut app, pad, GamepadButton::South, 1.0);
    app.update();
    app.update();
    assert!(take(&mut app).is_empty(), "reconnect replayed Confirm");
    release(&mut app, pad, GamepadButton::South);
    press(&mut app, pad, GamepadButton::South);
    assert_eq!(take(&mut app), vec![(Owner::World, "confirm")]);
}

#[test]
fn loading_sink_drops_input_and_gates_the_first_playable_frame() {
    let mut app = app();
    let pad = connect_new_pad(&mut app);
    app.world_mut()
        .resource_mut::<InputBlockers>()
        .block("loading");
    press(&mut app, pad, GamepadButton::South);
    press(&mut app, pad, GamepadButton::East);
    assert!(app.world().resource::<InputVerdict>().blocked);
    assert!(take(&mut app).is_empty(), "input applied while loading");
    // Loading ends with a held action: it must not fire until released.
    app.world_mut()
        .resource_mut::<InputBlockers>()
        .unblock("loading");
    app.update();
    app.update();
    assert!(
        take(&mut app).is_empty(),
        "held input leaked out of loading"
    );
    release(&mut app, pad, GamepadButton::South);
    release(&mut app, pad, GamepadButton::East);
    press(&mut app, pad, GamepadButton::South);
    assert_eq!(take(&mut app), vec![(Owner::World, "confirm")]);
}

#[test]
fn ownership_stack_routes_to_the_top_owner_only() {
    let mut app = app();
    let pad = connect_new_pad(&mut app);
    {
        let mut own = app.world_mut().resource_mut::<InputOwnership<Owner>>();
        own.push(Owner::Dialogue);
        own.push(Owner::Settings);
        own.push(Owner::Dialogue); // idempotent
        assert_eq!(own.len(), 3);
        assert!(own.owns(&Owner::Settings));
        assert!(!own.owns(&Owner::World));
    }
    press(&mut app, pad, GamepadButton::South);
    assert_eq!(take(&mut app), vec![(Owner::Settings, "confirm")]);
    release(&mut app, pad, GamepadButton::South);
    close(&mut app, Owner::Settings);
    app.update(); // gate clears on this release frame
    press(&mut app, pad, GamepadButton::South);
    assert_eq!(take(&mut app), vec![(Owner::Dialogue, "confirm")]);
}

#[test]
fn run_condition_defaults_to_allowed_without_the_plugin() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    #[derive(Resource, Default)]
    struct Ran(bool);
    app.init_resource::<Ran>().add_systems(
        Update,
        (|mut r: ResMut<Ran>| r.0 = true).run_if(gameplay_input_allowed),
    );
    app.update();
    assert!(app.world().resource::<Ran>().0);
}
