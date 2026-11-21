//! Explicit Windows AppUserModelID helper. Never called by the plugin.
use crate::error::AppUserModelIdError;

/// Sets the process AppUserModelID.
///
/// Call this once during process startup, before any window or shell UI is
/// created. This crate never calls it automatically.
///
/// On Windows this wraps `SetCurrentProcessExplicitAppUserModelID`. The same
/// ID must also be stored on shortcuts if the app will be pinned, or the
/// taskbar can show a duplicate button. See Microsoft's AppUserModelID docs.
///
/// This helper has not been executed on a Windows host in this kit change.
/// On other platforms it returns [`AppUserModelIdError::UnsupportedPlatform`].
pub fn set_process_app_user_model_id(id: &str) -> Result<(), AppUserModelIdError> {
    if id.trim().is_empty() {
        return Err(AppUserModelIdError::Empty);
    }
    set_process_app_user_model_id_impl(id)
}

#[cfg(target_os = "windows")]
fn set_process_app_user_model_id_impl(id: &str) -> Result<(), AppUserModelIdError> {
    use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
    use windows::core::PCWSTR;

    let mut wide: Vec<u16> = id.encode_utf16().collect();
    wide.push(0);
    // SAFETY: `wide` is a valid null-terminated UTF-16 buffer that lives for
    // the whole call. The Win32 API copies the ID and does not retain `wide`.
    unsafe { SetCurrentProcessExplicitAppUserModelID(PCWSTR::from_raw(wide.as_ptr())) }
        .map_err(|error| AppUserModelIdError::System(error.to_string()))
}

#[cfg(not(target_os = "windows"))]
fn set_process_app_user_model_id_impl(_id: &str) -> Result<(), AppUserModelIdError> {
    Err(AppUserModelIdError::UnsupportedPlatform)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_blank_id() {
        assert!(matches!(
            set_process_app_user_model_id("   "),
            Err(AppUserModelIdError::Empty)
        ));
    }

    #[test]
    fn non_windows_host_is_explicitly_unsupported() {
        if cfg!(target_os = "windows") {
            return;
        }
        assert!(matches!(
            set_process_app_user_model_id("Example.Company.Game"),
            Err(AppUserModelIdError::UnsupportedPlatform)
        ));
    }
}
