# Agent rules for bevy-kit

## Engine and format
- Target Bevy 0.20.1 until the workspace version is bumped on purpose.
- Use native `bsn!` and `bsn_list!` for declarative scene, UI, and prefab
  hierarchy. Rust-inline BSN is the supported path; Bevy 0.20.1 does not ship
  a native `.bsn` text loader. Do not add `bevy_bsn` just because of the name.
- Components used in BSN should implement `Clone` and `Default`. Do not derive
  both `Default` and `FromTemplate` on the same type.
- Edits to `bsn!` source require a recompile. Asset `file_watcher` does not
  reload Rust macros.

## Lighting
- This kit's lighting path is native 3D PBR only (`PointLight` and
  `StandardMaterial`). Do not add `bevy_light_2d`, `bevy_sprite3d`, or a second
  lighting backend "just in case".
- `LightEmitter` is authoring data. `LightFlicker` must use the emitter base
  intensity; never accumulate on the live `PointLight` value.
- Removing `LightFlicker` restores the emitter base intensity on the next
  update. Removing `LightEmitter` does not remove `PointLight`. Do not add
  ownership markers or automatic native-light cleanup.
- Scene teardown uses Bevy 0.20 `despawn()`, which recursively despawns
  `Children`.
- Do not document an unpinned git dependency as usable. `main` may only have
  the bootstrap README; pin a real implementation SHA, and after QA pin the
  SHA that passed QA.
- Visual glow (`emissive`, unlit flame meshes, particles) is not illumination.
- Keep shadow-casting lights rare. `PointLight` shadow maps are cubemaps.
  The field name in Bevy 0.20.1 is `shadow_maps_enabled`.
- Low-resolution offscreen render targets and nearest upscale are deferred.
  Do not claim they are implemented or verified. Texture sizes are not render
  targets.

## Source and releases
- Keep Rust sources, examples, repo rule files, and files under `tools/`
  in ASCII. Do not add CJK natural language to source. Tests that must
  mention a non-ASCII codepoint should use `\u` escapes.
- Offline tools live under `tools/`. `subset_cjk_fonts.py` is the shared
  CJK font subsetter. Do not copy it into a game as a new fork; consumers
  pin a revision and keep their own config. Do not add Noto CJK font
  files to this repository.
- Do not add GitHub Actions workflows unless explicitly asked.
- Do not publish crates to crates.io and do not create releases or tags unless
  explicitly asked.
- Do not merge pull requests unless explicitly asked.
- Examples here are independent demos. They do not decide a consumer product's
  renderer, camera layout, or whether a title `Camera2d` should become the
  world camera.
- Do not modify consumer product repositories from work in this kit.

## Debug helpers
- `bevy_kit_debug` is the single implementation for diagnostics env parsing,
  frame/entity diagnostic plugin install, `DebugInputGate`, and hidden FPS
  overlay state. Do not copy those helpers back into a game repo.
- Default tests do not enable `render-diagnostics` (it pulls `bevy_render`).
  After changing that feature path, also run clippy/tests with
  `--features render-diagnostics`. Do not add `bevy-inspector-egui`,
  `bevy_egui`, or `bevy_mod_debugdump` as crate dependencies.
- `KitDiagnosticsPlugin` is not gated on `debug_assertions`. `from_env`
  enables plugins unless the env value is `off`/`0`/`false`, in debug and
  release. Do not document release as automatically off. FPS overlay install
  stays a consumer `#[cfg(debug_assertions)]` responsibility.
- A fix in this crate is not a consumer upgrade. Document replacement points
  and pin SHAs; do not modify product repositories from kit work.
- Do not extract i18n, gameplay tick/economy/sync, or a pattern seen in only
  one readable project.

## Input, save, pixel normals
- `bevy_kit_input` owns input ownership, the release gate, the disconnect
  latch, and the loading sink. Do not add key bindings, focus targets, or UI
  widgets here. The release gate snapshots before observing release; keep the
  same-frame tap regression test.
- The disconnect latch freezes `Time<Virtual>`. Never "fix" resume by
  replaying elapsed wall time.
- `bevy_kit_save` and `bevy_kit_pixel_normals` must not depend on Bevy.
  `bevy_kit_save` stays format-agnostic: no serde, RON, or JSON.
- `bevy_kit_pixel_normals` output must stay byte-identical to
  `tests/reference/processor.js`. Keep `f32` where the JavaScript uses
  `Float32Array` and keep the upstream MIT notice (Red Hat Sprite) in
  `NOTICE` and ported files. Do not add a light-mask shader without an ask.

## Window icons
- `bevy_kit_window` owns desktop window-icon application and packing helpers.
  Do not copy ride-ready or relic-seeker icon glue back into a game once that
  game pins this crate. Product artwork, bundle IDs, AppUserModelIDs, and
  signing stay in the product.
- Set `Window.name` before the window is created. Do not claim that changing
  it at runtime works. Do not treat `set_window_icon` as a macOS Dock icon or
  a Wayland taskbar icon.
- Accept RGB and RGBA PNG masters. Reject Git LFS pointers. Do not add a PE
  writer; products compile `app.rc` with `embed-resource`.
- `set_process_app_user_model_id` is explicit and optional. The plugin must
  not call it. First period is desktop only; do not add iOS packaging here.
- Linux format tests are not Windows, macOS, or Wayland compositor proof.
