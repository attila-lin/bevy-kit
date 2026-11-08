use bevy::prelude::*;

/// While `blocked` is true, gameplay input systems should not run.
///
/// Absent from the world (inspector feature off) means input stays open.
/// ride-ready calls this `DebugInputGate`; cyber-xiuxian-factory uses a
/// newtype `InputGate(pub bool)` with the same missing-or-false rule.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct DebugInputGate {
    pub blocked: bool,
}

impl DebugInputGate {
    /// Block while a debug tool is open, and also on the frame it closes so
    /// the close/toggle press is not handled as gameplay.
    ///
    /// ride-ready `toggle_inspector` uses this `open || was_open` rule.
    pub fn block_while_open_or_just_closed(&mut self, open: bool, was_open: bool) {
        self.blocked = open || was_open;
    }
}

/// Pure helper so tests do not need a Bevy `Res`.
pub fn input_allowed(gate: Option<&DebugInputGate>) -> bool {
    gate.is_none_or(|gate| !gate.blocked)
}

/// Bevy run condition: no gate resource, or the gate is not blocked.
pub fn input_unblocked(gate: Option<Res<DebugInputGate>>) -> bool {
    input_allowed(gate.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct Hits(u32);

    fn bump(mut hits: ResMut<Hits>) {
        hits.0 += 1;
    }

    #[test]
    fn missing_gate_allows_input() {
        assert!(input_allowed(None));
    }

    #[test]
    fn blocked_gate_denies_input() {
        assert!(!input_allowed(Some(&DebugInputGate { blocked: true })));
        assert!(input_allowed(Some(&DebugInputGate { blocked: false })));
    }

    #[test]
    fn close_frame_stays_blocked() {
        let mut gate = DebugInputGate::default();
        gate.block_while_open_or_just_closed(true, false);
        assert!(gate.blocked);
        gate.block_while_open_or_just_closed(false, true);
        assert!(gate.blocked);
        gate.block_while_open_or_just_closed(false, false);
        assert!(!gate.blocked);
    }

    #[test]
    fn run_condition_respects_gate() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Hits>()
            .insert_resource(DebugInputGate { blocked: true })
            .add_systems(Update, bump.run_if(input_unblocked));
        app.update();
        assert_eq!(app.world().resource::<Hits>().0, 0);

        app.world_mut().resource_mut::<DebugInputGate>().blocked = false;
        app.update();
        assert_eq!(app.world().resource::<Hits>().0, 1);

        app.world_mut().remove_resource::<DebugInputGate>();
        app.update();
        assert_eq!(app.world().resource::<Hits>().0, 2);
    }
}
