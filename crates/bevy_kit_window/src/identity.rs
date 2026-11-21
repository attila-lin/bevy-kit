//! Window identity helpers. `Window.name` must be set before the window is created.
use bevy::prelude::Window;

/// Wayland application ID, X11 `WM_CLASS`, and Windows class name.
///
/// Bevy 0.20.1 applies this only while building the native window. Changing
/// `Window.name` later has no effect. Products own the actual ID string.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WindowIdentity {
    name: String,
}

impl WindowIdentity {
    /// Creates an identity. The name is trimmed; empty names are rejected.
    pub fn new(name: impl Into<String>) -> Result<Self, IdentityError> {
        let name = name.into();
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(IdentityError::Empty);
        }
        Ok(Self {
            name: trimmed.to_string(),
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Writes `Window.name`. Call this before `WindowPlugin` creates the window.
    pub fn apply_to(&self, window: &mut Window) {
        window.name = Some(self.name.clone());
    }
}

/// Builds a default `Window` with a title and identity name already set.
pub fn window_with_identity(
    title: impl Into<String>,
    name: impl Into<String>,
) -> Result<Window, IdentityError> {
    let identity = WindowIdentity::new(name)?;
    let mut window = Window {
        title: title.into(),
        ..Default::default()
    };
    identity.apply_to(&mut window);
    Ok(window)
}

/// Failure while constructing a window identity.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum IdentityError {
    /// The identity name was empty or only whitespace.
    Empty,
}

impl std::fmt::Display for IdentityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => write!(f, "window identity name must not be empty"),
        }
    }
}

impl std::error::Error for IdentityError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_blank_identity() {
        assert!(matches!(
            WindowIdentity::new("  "),
            Err(IdentityError::Empty)
        ));
    }

    #[test]
    fn sets_window_name_before_creation() {
        let window = window_with_identity("Title", "com.example.game").unwrap();
        assert_eq!(window.title, "Title");
        assert_eq!(window.name.as_deref(), Some("com.example.game"));
    }
}
