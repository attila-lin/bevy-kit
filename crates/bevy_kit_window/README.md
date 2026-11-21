# bevy_kit_window

Shared Bevy 0.20.1 helpers for **desktop** window icons and platform window
identity. Consumers depend on this crate and pin a git revision. This crate is
not usable in a product until the pull request is merged and that product bumps
its pin.

It is extracted from the ride-ready Windows embed + `WindowCreated` path and
the relic-seeker runtime PNG path. Product artwork, bundle IDs, signing, and
which binary receives a PE resource stay in each game.

## What this crate does

- Applies a window icon on the main thread after `WindowCreated`, through
  Bevy 0.20.1 `bevy::winit::WINIT_WINDOWS`.
- On Windows: loads an optional embedded resource (ordinal, usually `1`) and
  calls `set_window_icon` plus `set_taskbar_icon`. A PNG can be used as a
  fallback, but an embedded `.ico` is what Explorer and the executable file
  show.
- On Linux/X11: calls `set_window_icon` from a decoded RGB or RGBA PNG.
- Helps set `Window.name` **before** the window is created (Wayland `app_id`,
  X11 `WM_CLASS`, Windows class name). Changing the field later has no effect.
- Derives a Vista ICO, a macOS `.iconset`, Linux hicolor PNGs, a `.desktop`
  template, and an `app.rc` template from one square PNG master.
- Rejects Git LFS pointer files. Accepts RGB and RGBA masters (minimum 256px,
  1024px recommended).

## What this crate does not do

- It does **not** redesign or ship product icons.
- It does **not** write PE resources. Products compile `app.rc` with
  [`embed-resource`](https://crates.io/crates/embed-resource) in their own
  `build.rs`, the same way ride-ready does.
- It does **not** call `SetCurrentProcessExplicitAppUserModelID` unless the
  product calls [`set_process_app_user_model_id`] during process startup,
  before any window is created. The same ID must also be set on shortcuts if
  the app will be pinned.
- It does **not** build, sign, or notarize a macOS `.app`. Dock and Finder
  icons come from `AppIcon.icns` plus `CFBundleIconFile` / asset-catalog keys
  that a product packaging script must install. `set_window_icon` is not used
  on macOS here because winit documents it as unsupported there.
- It does **not** make Wayland compositors show a taskbar icon. Wayland uses
  the `.desktop` file whose ID matches `Window.name`. `set_window_icon` is
  only reliable for X11 (and Windows title-bar / taskbar).
- First period is desktop Windows, macOS, and Linux. **iOS is out of scope.**

These limits are not covered by the Linux format tests in this repository.

## Adopt (after this PR is merged)

1. Pin this crate at the merge SHA:

```toml
bevy_kit_window = { git = "https://github.com/attila-lin/bevy-kit", rev = "REPLACE_WITH_MERGE_SHA", package = "bevy_kit_window" }
```

2. Set window identity when creating the primary window (do not wait until
   `Update`):

```rust
use bevy::prelude::*;
use bevy_kit_window::window_with_identity;

App::new().add_plugins(DefaultPlugins.set(WindowPlugin {
    primary_window: Some(
        window_with_identity("Game Title", "com.example.game").expect("identity"),
    ),
    ..default()
}));
```

3. Add the plugin. On Windows prefer an embedded resource; also keep a PNG
   for X11:

```rust
use bevy_kit_window::WindowIconPlugin;

app.add_plugins(
    WindowIconPlugin::new()
        .windows_resource(1)
        .with_png_path("packaging/icons/AppIcon.png")
        .expect("icon PNG"),
);
```

4. Generate platform files from a materialized (non-LFS) square PNG:

```sh
cargo run -p bevy_kit_window --bin package_app_icons -- \
  --source packaging/icons/AppIcon.png \
  --out-dir packaging/icons \
  --app-id com.example.game \
  --app-name "Game Title" \
  --exec game-bin
```

On a Mac, add `--compile-icns` to run `iconutil`. Linux hosts write the
`.iconset` only.

5. In the product `build.rs`, compile the generated `app.rc` for the Windows
   desktop binary only. `embed-resource` is MIT OR Apache-2.0. Example:

```rust
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=packaging/icons/app.rc");
    println!("cargo:rerun-if-changed=packaging/icons/AppIcon.ico");
    embed_resource::compile_for(
        "packaging/icons/app.rc",
        ["game-bin"],
        embed_resource::NONE,
    )
    .manifest_required()
    .expect("Embed the Windows app icon");
}
```

6. Optional, Windows only, before any UI:

```rust
#[cfg(target_os = "windows")]
bevy_kit_window::set_process_app_user_model_id("Company.Product.App")
    .expect("AppUserModelID");
```

Use the same string on the process and on any shortcut you pin.

7. Install the `.desktop` file and hicolor icons on Linux so the Wayland
   `app_id` / X11 `StartupWMClass` match `Window.name`.

## Product migration checklist

Do not treat a committed PNG, Bevy logo, or in-game UI icon as a finished
desktop icon integration.

- [ ] Pin `bevy_kit_window` at a merged revision (not this draft SHA, and not
      a branch name).
- [ ] Keep existing approved artwork for ride-ready and relic-seeker. Do not
      redesign those marks. Derive ICO / iconset / hicolor files from the
      current master.
- [ ] Games without a product icon (g00, wujindian, ink-trail,
      cyber-xiuxian-factory) need a new Design master first. Do not use the
      official Bevy logo as the application icon.
- [ ] Materialize LFS icon files before tests or packaging. Pointers are
      rejected.
- [ ] Set `Window.title` and `Window.name` at window construction.
- [ ] Windows: embed `AppIcon.ico` as resource `1`, apply icons after
      `WindowCreated`, and decide whether to set an AppUserModelID (and the
      matching shortcut property).
- [ ] macOS: package a real `.app`, compile `.icns`, and register it in
      `Info.plist`. A bare executable is not enough for Dock / Finder.
- [ ] Linux: ship a `.desktop` file whose ID, `Icon`, and `StartupWMClass`
      match `Window.name`. Verify X11 title-bar icons separately from Wayland
      compositor icons.
- [ ] Product-owned and out of this crate: display names, bundle IDs,
      AppUserModelIDs, signing, notarization, and iOS.

## Tests and unverified limits

Run on Linux:

```sh
cargo fmt -p bevy_kit_window -- --check
cargo check -p bevy_kit_window --all-targets
cargo test -p bevy_kit_window
cargo clippy -p bevy_kit_window --all-targets -- -D warnings
```

These tests prove PNG/LFS validation, RGB and RGBA packing, ICO directory
sizes, desktop-file fields, plugin resource install without opening a window,
and that `--compile-icns` is refused on a non-macOS host.

They do **not** prove:

- Windows title-bar, taskbar, Alt+Tab, Explorer, or pinned-shortcut behavior
- that `embed-resource` / `rc.exe` produced a valid PE resource
- that `SetCurrentProcessExplicitAppUserModelID` was executed
- macOS Dock, Finder, `iconutil`, or codesign
- Wayland compositor icon lookup

This environment provides only `x86_64-unknown-linux-gnu`. No Windows or
macOS targets or machines were used. Format tests and mocks are not platform
verification.

## Licenses

This crate is MIT OR Apache-2.0, like the rest of bevy-kit. Direct
dependencies used here:

- bevy 0.20.1, MIT OR Apache-2.0
- winit 0.30.13, MIT OR Apache-2.0
- image 0.25.10, MIT OR Apache-2.0
- windows 0.62.2 (Windows-only AppUserModelID helper), MIT OR Apache-2.0

Products that embed a PE resource also take a `build-dependency` on
`embed-resource` (MIT OR Apache-2.0). This crate does not vendor it, so a
Windows resource compiler stays a product build-host concern.

