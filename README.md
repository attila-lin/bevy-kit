# bevy-kit

Shared Bevy 0.20.1 helpers for HD-2D style games. The first crate is
`bevy_kit_lighting`: thin native PBR light config and stable flicker, plus an
independent 3D room example.

This repository does not choose a consumer product's renderer. A title-screen
`Camera2d` is not a world-rendering decision.

## Crates

- `bevy_kit_lighting` wraps Bevy's native `PointLight`. Callers spawn lights
  with `LightEmitter` and optional `LightFlicker`. The plugin copies those
  values onto `PointLight` each update and applies flicker to the emitter's
  base intensity, so brightness cannot drift.

The crate does **not** depend on `bevy_light_2d` or `bevy_sprite3d`, and it
does not ship a second 2D lighting backend.

## Example: lit pixel room

Independent spike used to verify that native lights can illuminate ground,
walls, and pixel-art planes:

- orthographic `Camera3d`
- ground and a back wall (`Mesh3d` + `StandardMaterial`, `unlit: false`)
- two nearest-sampled pixel planes (player and crate)
- a handheld `PointLight` parented to the player
- two wall torches
- room hierarchy spawned with native `bsn!`

Low-resolution offscreen render targets and nearest upscale are **deferred**.
Asset sizes such as 640x360 or a 96px character are texture dimensions, not a
render target.

Run:

```sh
CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 \
  cargo run -p bevy_kit_lighting --example lit_pixel_room --features example_3d
```

Move the player with WASD or arrow keys.

Headless CI or machines without a display can compile the example without
running it:

```sh
CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 \
  cargo check -p bevy_kit_lighting --example lit_pixel_room --features example_3d
```

## Using the crate from another Bevy 0.20.1 app

The consumer still needs Bevy's `3d` profile so `Camera3d`, `StandardMaterial`,
and `PointLight` exist. If the app currently uses
`default-features = false` with only `2d` / `ui` / `default_font`, add `3d`:

```toml
bevy = { version = "0.20.1", default-features = false, features = ["2d", "3d", "ui"] }

bevy_kit_lighting = { git = "https://github.com/attila-lin/bevy-kit", package = "bevy_kit_lighting" }
```

`2d` already includes `scene` (`bevy_scene` / `bsn!`) and `png`. Adding `3d`
pulls in `bevy_pbr`, `bevy_light`, `bevy_post_process`, and `tonemapping_luts`.
Keep a title `Camera2d` if you still have 2D UI; spawn a separate orthographic
`Camera3d` for the world.

World meshes that should receive light must use `Mesh3d` + `StandardMaterial`
with `unlit: false`. Ordinary `Sprite` / `ColorMaterial` entities are not lit
by native 3D lights. Pixel planes should use nearest sampling and
`AlphaMode::Mask` rather than default alpha blending.

Suggested integration:

1. Add `LightingKitPlugin`.
2. Author static lights with `bsn!` and `LightEmitter` / `LightFlicker`.
3. Parent a handheld emitter to a socket entity so it follows the carrier.
4. Keep visual flame/glow (`emissive` or unlit meshes) separate from the
   `PointLight` that actually illuminates the room.
5. Leave `shadow_maps_enabled` off unless you are ready to budget one or two
   shadow-casting lights. `PointLight` shadows use a cubemap.

Example gist:

```rust
commands.spawn_scene(bsn! {
    Transform::from_xyz(0.3, 0.2, 0.1)
    LightEmitter {
        color: Color::srgb(1.0, 0.84, 0.52),
        intensity: 320_000.0,
        range: 7.5,
        shadow_maps_enabled: false,
        ..default()
    }
    LightFlicker {
        amplitude: 0.08,
        frequency: 4.0,
        seed: 3,
        ..default()
    }
});
```

Bevy 0.20.1 intensities are lumens under the engine's default exposure. The
engine default for `PointLight::intensity` is `1_000_000`. Household lumen
tables (a few hundred lumens) will look almost black.

## Verification

Library tests do not need a GPU:

```sh
CARGO_BUILD_JOBS=2 cargo test -p bevy_kit_lighting
```

Not verified in the initial headless pass: on-screen look, Steam Deck
performance, and low-resolution offscreen upscale (deferred).

## License

MIT OR Apache-2.0
