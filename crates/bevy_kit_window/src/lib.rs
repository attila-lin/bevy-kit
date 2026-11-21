//! Desktop window icons and platform window identity for Bevy 0.20.1.
//!
//! This crate does not ship product artwork, does not sign bundles, and does
//! not set AppUserModelIDs unless a product calls
//! [`set_process_app_user_model_id`] during process startup.

pub mod app_id;
pub mod error;
pub mod icon;
pub mod identity;
pub mod packaging;
pub mod plugin;

pub use app_id::set_process_app_user_model_id;
pub use error::{AppUserModelIdError, IconError};
pub use icon::{DecodedIcon, LFS_POINTER_PREFIX, MIN_ICON_EDGE, reject_lfs_pointer};
pub use identity::{IdentityError, WindowIdentity, window_with_identity};
pub use packaging::{
    ICO_SIZES, LINUX_ICON_SIZES, MACOS_ICONSET_POINTS, PackageIcons, PackagedIcons,
    WINDOWS_RESOURCE_TEMPLATE, build_windows_ico, ico_sizes, package_app_icons, write_desktop_file,
    write_linux_hicolor_icons, write_macos_iconset, write_windows_ico,
};
pub use plugin::{WindowIconPlugin, WindowIconSettings};
