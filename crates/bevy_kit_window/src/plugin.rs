//! Apply native window icons after `WindowCreated`, on the main thread.
use bevy::ecs::system::NonSendMarker;
use bevy::prelude::*;
use bevy::window::WindowCreated;
use bevy::winit::WINIT_WINDOWS;
use winit::window::Icon;

use crate::error::IconError;
use crate::icon::DecodedIcon;

/// Resource holding the icons the plugin should apply.
#[derive(Clone, Resource)]
pub struct WindowIconSettings {
    /// Windows PE resource ordinal, usually `1` to match `app.rc`.
    pub windows_resource: Option<u16>,
    /// Decoded PNG used on X11, and as a Windows fallback when no resource is set.
    pub rgba: Option<Icon>,
    /// Optional larger icon for the Windows taskbar (`ICON_BIG`, up to 256).
    pub taskbar: Option<Icon>,
}

/// Adds systems that apply icons when a window is created.
///
/// Products still have to set [`bevy::window::Window::name`] at construction
/// time and, on Windows, embed an `.ico` from their own `build.rs`. This
/// plugin does not set AppUserModelIDs and does not package `.app` or
/// `.desktop` files.
pub struct WindowIconPlugin {
    settings: WindowIconSettings,
}

impl WindowIconPlugin {
    /// An empty plugin. Chain [`Self::windows_resource`] and/or PNG loaders.
    pub fn new() -> Self {
        Self {
            settings: WindowIconSettings {
                windows_resource: None,
                rgba: None,
                taskbar: None,
            },
        }
    }

    /// Prefer an icon embedded in the Windows executable (resource ID).
    ///
    /// The value is stored on every target, but it is only loaded on Windows.
    pub fn windows_resource(mut self, ordinal: u16) -> Self {
        self.settings.windows_resource = Some(ordinal);
        self
    }

    /// Load a square RGB or RGBA PNG from a path. Git LFS pointers are rejected.
    pub fn with_png_path(self, path: impl AsRef<std::path::Path>) -> Result<Self, IconError> {
        self.with_decoded(DecodedIcon::from_path(path)?)
    }

    /// Load a square RGB or RGBA PNG from bytes. Git LFS pointers are rejected.
    pub fn with_png_bytes(self, bytes: &[u8]) -> Result<Self, IconError> {
        self.with_decoded(DecodedIcon::from_bytes(bytes)?)
    }

    fn with_decoded(mut self, decoded: DecodedIcon) -> Result<Self, IconError> {
        // 32 is a common title-bar / WM size; 256 is the usual Windows taskbar ceiling.
        self.settings.rgba = Some(decoded.to_winit_icon(32)?);
        self.settings.taskbar = Some(decoded.to_winit_icon(256)?);
        Ok(self)
    }
}

impl Default for WindowIconPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl Plugin for WindowIconPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.settings.clone())
            .add_systems(PreUpdate, apply_native_icons);
    }
}

fn apply_native_icons(
    mut created: MessageReader<WindowCreated>,
    settings: Res<WindowIconSettings>,
    _main_thread: NonSendMarker,
) {
    if created.is_empty() {
        return;
    }

    let windows_icons = load_windows_resource_icons(settings.windows_resource);
    let rgba = settings.rgba.clone();
    let taskbar = settings.taskbar.clone().or_else(|| rgba.clone());

    WINIT_WINDOWS.with_borrow(|windows| {
        for event in created.read() {
            let Some(window) = windows.get_window(event.window) else {
                continue;
            };

            #[cfg(target_os = "windows")]
            {
                use winit::platform::windows::WindowExtWindows;
                if let Some((small, large)) = windows_icons.clone() {
                    window.set_window_icon(Some(small));
                    window.set_taskbar_icon(Some(large));
                    continue;
                }
                if let Some(icon) = rgba.clone() {
                    window.set_window_icon(Some(icon));
                }
                if let Some(icon) = taskbar.clone() {
                    window.set_taskbar_icon(Some(icon));
                }
            }

            // X11 uses this for the title-bar / task-bar icon. Wayland
            // compositors normally ignore it and resolve the icon from a
            // matching .desktop file. macOS Dock / Finder icons come from
            // the .app bundle, not this call, so macOS is intentionally skipped.
            #[cfg(all(unix, not(target_os = "macos"), not(target_os = "ios")))]
            {
                let _ = windows_icons;
                let _ = taskbar;
                if let Some(icon) = rgba.clone() {
                    window.set_window_icon(Some(icon));
                }
            }
        }
    });
}

#[cfg(target_os = "windows")]
fn load_windows_resource_icons(ordinal: Option<u16>) -> Option<(Icon, Icon)> {
    use winit::dpi::PhysicalSize;
    use winit::platform::windows::IconExtWindows;

    let ordinal = ordinal?;
    match (
        Icon::from_resource(ordinal, None),
        Icon::from_resource(ordinal, Some(PhysicalSize::new(256, 256))),
    ) {
        (Ok(small), Ok(large)) => Some((small, large)),
        (Err(error), _) | (_, Err(error)) => {
            warn!("Could not load the embedded Windows app icon (resource {ordinal}): {error}");
            None
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn load_windows_resource_icons(_ordinal: Option<u16>) -> Option<(Icon, Icon)> {
    None
}
