use bevy::prelude::*;

use crate::LightEmitter;

/// Stable, deterministic intensity flicker applied on top of [`LightEmitter`].
///
/// The factor is a pure function of elapsed seconds and this component, so the
/// same inputs always produce the same multiplier. Flicker never accumulates
/// on the live [`PointLight::intensity`] value.
#[derive(Component, Clone, Debug)]
pub struct LightFlicker {
    /// How far the intensity may move away from the emitter base, in `0.0..=1.0`.
    /// A value of `0.2` yields a multiplier in `[0.8, 1.2]`.
    pub amplitude: f32,
    /// Oscillation speed in Hertz.
    pub frequency: f32,
    /// Per-light phase seed so nearby lights do not flicker in lockstep.
    pub seed: u32,
}

impl Default for LightFlicker {
    fn default() -> Self {
        Self {
            amplitude: 0.12,
            frequency: 5.0,
            seed: 1,
        }
    }
}

/// Deterministic intensity multiplier for `elapsed_secs` and `flicker`.
#[must_use]
pub fn flicker_factor(elapsed_secs: f32, flicker: &LightFlicker) -> f32 {
    let amplitude = flicker.amplitude.clamp(0.0, 1.0);
    if amplitude == 0.0 {
        return 1.0;
    }

    let seed = flicker.seed as f32;
    let phase = seed * 12.989_8;
    let omega = flicker.frequency.max(0.0) * core::f32::consts::TAU;
    let t = elapsed_secs * omega;
    let noise = (t + phase).sin() * 0.65 + (t * 2.31 + phase * 1.7).sin() * 0.35;
    (1.0 + amplitude * noise).max(0.0)
}

/// Combined intensity that systems should write to [`PointLight`].
#[must_use]
pub fn flickered_intensity(
    elapsed_secs: f32,
    emitter: &LightEmitter,
    flicker: Option<&LightFlicker>,
) -> f32 {
    match flicker {
        Some(flicker) => emitter.intensity * flicker_factor(elapsed_secs, flicker),
        None => emitter.intensity,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_amplitude_is_identity() {
        let flicker = LightFlicker {
            amplitude: 0.0,
            frequency: 8.0,
            seed: 9,
        };
        assert_eq!(flicker_factor(1.25, &flicker), 1.0);
    }

    #[test]
    fn factor_is_stable_for_the_same_inputs() {
        let flicker = LightFlicker {
            amplitude: 0.2,
            frequency: 6.0,
            seed: 17,
        };
        let first = flicker_factor(0.4, &flicker);
        let second = flicker_factor(0.4, &flicker);
        assert_eq!(first, second);
    }

    #[test]
    fn factor_stays_within_amplitude_bounds() {
        let flicker = LightFlicker {
            amplitude: 0.2,
            frequency: 6.0,
            seed: 4,
        };
        for step in 0..80 {
            let factor = flicker_factor(step as f32 * 0.05, &flicker);
            assert!(factor >= 0.8 - f32::EPSILON);
            assert!(factor <= 1.2 + f32::EPSILON);
        }
    }

    #[test]
    fn different_seeds_change_the_phase() {
        let left = LightFlicker {
            amplitude: 0.25,
            frequency: 5.0,
            seed: 1,
        };
        let right = LightFlicker {
            seed: 2,
            ..left.clone()
        };
        assert_ne!(flicker_factor(0.33, &left), flicker_factor(0.33, &right));
    }

    #[test]
    fn flickered_intensity_uses_emitter_base() {
        let emitter = LightEmitter {
            intensity: 1000.0,
            ..default()
        };
        let flicker = LightFlicker {
            amplitude: 0.0,
            frequency: 3.0,
            seed: 1,
        };
        assert_eq!(flickered_intensity(2.0, &emitter, Some(&flicker)), 1000.0);
        assert_eq!(flickered_intensity(2.0, &emitter, None), 1000.0);
    }
}
