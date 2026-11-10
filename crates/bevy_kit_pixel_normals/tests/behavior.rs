//! Behaviour checks that document the upstream conventions.

use bevy_kit_pixel_normals::*;
use std::collections::BTreeSet;

fn ball() -> (Vec<u8>, u32, u32) {
    let input = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/golden/ball24.rgba"
    ))
    .unwrap();
    (input, 24, 24)
}

fn px(out: &[u8], w: u32, x: u32, y: u32) -> [u8; 4] {
    let k = ((y * w + x) * 4) as usize;
    [out[k], out[k + 1], out[k + 2], out[k + 3]]
}

#[test]
fn lit_ball_band_faces_up_left_in_y_up_convention() {
    let (input, w, h) = ball();
    let out = generate_normal_map(&input, w, h, &NormalParams::default());
    // Bright top-left band: x-, y+ (G > 128 means "faces image up").
    assert_eq!(px(&out, w, 6, 6), [84, 171, 239, 255]);
    // Background is flat with the input alpha.
    assert_eq!(px(&out, w, 0, 0), [128, 128, 255, 0]);
    let unique: BTreeSet<[u8; 3]> = out
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[3] > 0)
        .map(|p| [p[0], p[1], p[2]])
        .collect();
    assert_eq!(
        unique.len(),
        3,
        "one normal per colour band, outline merged"
    );
}

#[test]
fn every_preset_stays_within_the_33_normal_palette() {
    let input = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/golden/blobs.rgba"
    ))
    .unwrap();
    for preset in Preset::ALL {
        let out = generate_normal_map(&input, 40, 56, &NormalParams::preset(preset));
        let unique: BTreeSet<[u8; 3]> = out
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| [p[0], p[1], p[2]])
            .collect();
        let limit = if preset == Preset::Architecture {
            9
        } else {
            33
        };
        assert!(unique.len() <= limit, "{preset:?}: {}", unique.len());
    }
}

#[test]
fn light_mask_is_grey_with_input_alpha() {
    let (input, w, h) = ball();
    let out = generate_light_mask(&input, w, h, &MaskParams::default());
    let levels: BTreeSet<u8> = out
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[3] > 0)
        .inspect(|p| assert!(p[0] == p[1] && p[1] == p[2]))
        .map(|p| p[0])
        .collect();
    assert_eq!(
        levels.into_iter().collect::<Vec<_>>(),
        vec![13, 92, 174, 255]
    );
}

#[test]
#[should_panic(expected = "width * height * 4")]
fn wrong_buffer_length_panics() {
    generate_normal_map(&[0; 8], 3, 1, &NormalParams::default());
}
