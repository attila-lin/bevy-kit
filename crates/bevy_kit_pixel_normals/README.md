# bevy_kit_pixel_normals

Normal maps and light masks for pixel art. **No Bevy dependency.**

Rust port of the generator in [Pixel Art Lighter](https://www.moonfell-rpg.com/pixel-lighter)
v3.6.0 by Red Hat Sprite (MIT). There is no upstream git repository; the page
is the source, pinned by page.html sha256
`060561405f0a3e0604956a1e1b8dc82f5ae4e04378f67a71c459c2183bd89c11`.
Ported code keeps the upstream notice: Copyright (c) 2026 Red Hat Sprite, MIT
License. See `NOTICE`.

## API

```rust
use bevy_kit_pixel_normals::*;

let normal = generate_normal_map(&rgba, w, h, &NormalParams::preset(Preset::Character));
let mask = generate_light_mask(&rgba, w, h, &MaskParams::default());
```

Input: 8-bit sRGB RGBA, row-major, top row first. Output: same size RGBA.
Normals are `round((n + 1) * 127.5)`, OpenGL / Y+ (+G faces image up),
background `(128, 128, 255)`, alpha copied from the input. Mask is grey RGB.

Presets (`NormalParams::preset`) match upstream UI defaults:

| Preset | Shape % | Facets | Edge passes | Height |
| --- | --- | --- | --- | --- |
| Object | 100 | 35 | 3 | sqrt(min(d,16))*0.65 + lum*2.1 |
| Character | 65 | 15 | 2 | sqrt(min(d,8))*0.65 + lum*1.2 |
| Terrain | 110 | 50 | 3 | sqrt(min(d,16))*0.12 + lum*4.0 |
| Architecture | 100 | 20 | 1 | lum*3.5, single tilt |

`background: Some(rgb)` is upstream "hide background". Manual surface hints
(the upstream editor) are not ported; hand-fix outputs in the web tool, which
loads the same PNGs.

## CLI

```sh
cargo run -p bevy_kit_pixel_normals --features cli -- \
  --preset character --mask --out-dir assets/normals assets/sprites/*.png
```

Writes `<stem>_n.png` and (with `--mask`) `<stem>_m.png`. The `png`
dependency is only pulled in by the `cli` feature.

## Using the output in Bevy 0.20.1

1. Mesh: `Mesh::from(Rectangle::new(..)).with_generated_tangents()` (needs
   `bevy_mikktspace`, included by the `3d` profile). Without tangents the
   quad renders flat.
2. Load the normal map linear:
   `asset_server.load_builder().with_settings(|s: &mut ImageLoaderSettings| s.is_srgb = false).load(path)`.
   (Bevy 0.20.1 has no `AssetServer::load_with_settings`.)
   For procedural `Image`s use `Rgba8Unorm`, not `Rgba8UnormSrgb`.
3. Nearest sampling, like the albedo, so facets stay crisp.
4. `StandardMaterial { normal_map_texture: Some(handle), flip_normal_map_y: false, .. }`.
   Do not flip G; the output already matches Bevy's convention.
5. Mirrored sprites: regenerate tangents for the flipped mesh or check
   lighting on both facings.

The light mask has no `StandardMaterial` slot. `occlusion_texture` only darkens
ambient light, not point lights. Either ignore the mask (normals alone give
most of the effect), bake it into the albedo, or write an
`ExtendedMaterial` shader later. No shader ships here.

## Art limits (from upstream)

- Exact RGB equality defines regions: anti-aliasing, dithering, and noise
  shatter them. Use a clean palette.
- Thresholds are absolute pixel counts (facet split at about 142 px for
  Object), so results depend on sprite resolution.
- Luminance is height: painted highlights tilt toward the painted light.
  Large hard-surface sprites usually need hand fixes.

## Golden tests

`tests/reference/processor.js` is the upstream code. `tests/reference/gen.js`
builds 10 seeded fixtures x 8 parameter sets (80 cases: 4 presets, two
non-default normal settings, two mask settings, including hide-background,
1x1, and empty images). `tests/golden/manifest.txt` stores FNV-1a hashes of
the JavaScript output; the Rust port is byte-identical on all 80. With `node`
on PATH the test also re-runs the reference and diffs full buffers.

To keep identity, `f32` is used where the JavaScript uses `Float32Array`,
`Math.round` is ported as round-half-up, `Math.hypot` follows V8's
Kahan-summed algorithm, and `atan2` / `sin` / `cos` / `pow` use the
fdlibm-derived `libm` crate.

```sh
CARGO_BUILD_JOBS=2 cargo test -p bevy_kit_pixel_normals
node crates/bevy_kit_pixel_normals/tests/reference/gen.js   # regenerate
```
