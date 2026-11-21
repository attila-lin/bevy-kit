# bevy-kit

Shared Bevy 0.20.1 helpers. Crates here are the single implementation for the
behavior they own. A consumer should depend on the crate and pin a git
revision. A fix in this repository does not change a game until that game
bumps its pin.

Current crates:

- `bevy_kit_lighting`: thin native PBR light config and stable flicker, plus
  an independent 3D room example. First designated crate; one intended
  consumer so far.
- `bevy_kit_debug`: diagnostics env switch, frame/entity diagnostic plugins,
  inspector input gate, and hidden FPS overlay state. Extracted from two
  readable implementations (cyber-xiuxian-factory and ride-ready). See
  `crates/bevy_kit_debug/README.md` and `docs/commonality.md`.
- `bevy_kit_input`: input ownership stack, release gate, gamepad disconnect
  latch (pause + frozen virtual time + recentre), loading sink, and fake
  gamepad test fixtures. Extracted from cyber-xiuxian-factory #117,
  relic-seeker #18/#22, and ride-ready #120.
- `bevy_kit_save` (no Bevy dependency): atomic write, versioned migration
  hook, corrupt-save recovery policy. Extracted from cyber-xiuxian-factory
  #102/#125 and relic-seeker #4/#20.
- `bevy_kit_pixel_normals` (no Bevy dependency): byte-identical port of the
  Pixel Art Lighter v3.6.0 normal map / light mask generator (MIT, Red Hat
  Sprite), with an optional batch PNG CLI.
- `bevy_kit_window`: desktop window icons and platform window identity for
  Bevy 0.20.1. Windows title-bar/taskbar icons, X11 runtime icons, `Window.name`
  helpers, and packing for ICO / macOS iconset / Linux hicolor + `.desktop`.
  Product artwork and bundle IDs stay in each game. See
  `crates/bevy_kit_window/README.md`.

Offline tools live under `tools/`. `subset_cjk_fonts.py` is a parameterized
CJK font subsetter (l10n codepoints plus ASCII). It is not usable in a
product repo until this change is merged and that repo pins the revision
and keeps its own config. This repository does not bundle Noto CJK.

`cargo run -p bevy_kit_window --bin package_app_icons` derives desktop icon
files from a materialized RGB or RGBA PNG. It rejects Git LFS pointers and
does not compile `.icns` except on macOS with `--compile-icns`.

New crates are not usable until their PR is merged; consumers then pin the
merge SHA as `rev` (see each crate README).

This repository does not choose a consumer product's renderer. A title-screen
`Camera2d` is not a world-rendering decision.

## Crates

- `bevy_kit_lighting` wraps Bevy's native `PointLight`. Callers spawn lights
  with `LightEmitter` and optional `LightFlicker`. The plugin copies those
  values onto `PointLight` each update and applies flicker to the emitter's
  base intensity, so brightness cannot drift.
- `bevy_kit_debug` owns the shared debug switch and input gate. Callers add
  `KitDiagnosticsPlugin` and `DebugInputGate` instead of copying
  `debug_tools.rs` or `runtime_diagnostics.rs`.

- `bevy_kit_input` owns *who* gets input and *when* it is swallowed. Key
  bindings, focus targets, and widgets stay in each game.
- `bevy_kit_save` owns how bytes reach disk and how old / corrupt files are
  handled. Serializers and schema structs stay in each game.
- `bevy_kit_pixel_normals` generates textures offline or at load time. The
  light mask has no `StandardMaterial` slot and no shader ships here.
- `bevy_kit_window` applies native window icons after `WindowCreated` and
  derives platform icon files from a square PNG. It does not ship artwork,
  compile PE resources, sign macOS apps, or set AppUserModelIDs unless a
  product calls the explicit helper before any window is created.

`bevy_kit_lighting` does **not** depend on `bevy_light_2d` or `bevy_sprite3d`,
and it does not ship a second 2D lighting backend.

## Example: lit pixel room

Independent example that assembles a native-PBR lighting setup you can compile
and run locally:

- orthographic `Camera3d`
- ground and a back wall (`Mesh3d` + `StandardMaterial`, `unlit: false`)
- two nearest-sampled pixel planes (player and crate)
- a handheld `PointLight` parented to the player
- two wall torches
- room hierarchy spawned with native `bsn!`

A native Metal smoke capture on Apple M1 Ultra verified the upright figure,
visible room geometry, and point-light illumination. This is not a visual
quality or performance sign-off for a consumer game.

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
`default-features = false` with only `2d` / `ui` / `default_font`, add `3d`.

Pin a tested implementation commit instead of an unpinned git URL. The first
commit that contains the lighting crate is:

```toml
bevy = { version = "0.20.1", default-features = false, features = ["2d", "3d", "ui"] }

bevy_kit_lighting = { git = "https://github.com/attila-lin/bevy-kit", rev = "f5f9b71d349bd23faccffc5d67356b318325b1d1", package = "bevy_kit_lighting" }
```

These first implementation revisions were introduced in pull request #2
(merge `7697bcb`). `bevy_kit_debug` consumers should pin that merge SHA (or a
later fix SHA) -- see that crate's README. For new consumers, replace any
historical `rev` with the specific current SHA that passed QA instead of a
branch name or an unpinned git URL.

`bevy_kit_debug` has one adopted consumer: ride-ready PR `#124` (merge
`b6e2be4`, pin `7697bcbd16dc53e86be13d1bc932b7c3b5a35674`). `bevy_kit_lighting`
still has no product pin. Library presence is not a consumer upgrade for any
other title.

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

### Light lifecycle

- While `LightEmitter` is present, the plugin inserts a missing `PointLight`
  or overwrites the synced fields (`color`, `intensity`, `range`,
  `shadow_maps_enabled`).
- Removing `LightFlicker` restores the emitter base intensity on the next
  update.
- Removing `LightEmitter` does **not** remove `PointLight`. The kit does not
  claim ownership of native lights and will not delete one that may have been
  authored separately on the same entity.
- To turn a light off or leave a scene, despawn the light entity or the scene
  root. In Bevy 0.20.1, `World::despawn` / `EntityCommands::despawn` also
  recursively despawn `Children`. Alternatively, remove both `LightEmitter`
  and `PointLight` yourself.

Example gist:

```rust
commands.spawn_scene(bsn! {
    Transform::from_xyz(0.3, 0.2, 0.1)
    LightEmitter {
        color: Color::srgb(1.0, 0.84, 0.52),
        intensity: 320_000.0,
        range: 7.5,
        shadow_maps_enabled: false,
    }
    LightFlicker {
        amplitude: 0.08,
        frequency: 4.0,
        seed: 3,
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
CARGO_BUILD_JOBS=2 cargo test -p bevy_kit_debug
CARGO_BUILD_JOBS=2 cargo test -p bevy_kit_lighting --example lit_pixel_room --features example_3d
CARGO_BUILD_JOBS=2 cargo run -p bevy_kit_debug --example debug_install
CARGO_BUILD_JOBS=2 cargo test -p bevy_kit_input
CARGO_BUILD_JOBS=2 cargo test -p bevy_kit_save
CARGO_BUILD_JOBS=2 cargo test -p bevy_kit_pixel_normals
```

The example tests check top-to-bottom pixel rows (head, tunic, feet) and
Bevy Rectangle UV orientation, and room-root transform/visibility propagation.
They require the renderer feature to compile, but do not create a window or
use a GPU.

Native visual smoke checked on Apple M1 Ultra / Metal: the head appears above
the tunic and feet, the room and crate are visible, and the point lights
illuminate the scene. The capture used the example scene with a temporary
screenshot-and-exit system; it was inspected separately from the unit tests.

Not verified: Steam Deck performance or consumer-game visual quality.
Low-resolution offscreen upscale remains deferred. Compiling or starting the
example alone is not visual QA.

## Tools

`tools/subset_cjk_fonts.py` subsets a consumer-provided font by the
codepoints in that repo's l10n inputs, plus printable ASCII. Paths,
locale lists, and sha256 pins stay in a JSON config or a thin wrapper in
the product repo. See `tools/README.md` for adoption, the shared
algorithm, and documented divergences between relic-seeker and wujindian.

```sh
pip install -r tools/requirements.txt
python tools/subset_cjk_fonts.py --config path/to/font-subset.json --root .
python -m unittest discover -s tools/tests -v
```

## License

MIT OR Apache-2.0. `bevy_kit_pixel_normals` contains code ported from
Pixel Art Lighter, Copyright (c) 2026 Red Hat Sprite, MIT License; see
`crates/bevy_kit_pixel_normals/NOTICE`.
