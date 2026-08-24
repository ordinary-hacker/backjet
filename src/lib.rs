// SPDX-License-Identifier: MPL-2.0

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub title: String,
    pub pid: u32,
    pub window_id: u64,
}

#[derive(Debug)]
pub enum BackjetError {
    ListFailed(String),
    ClickFailed(String),
}

impl std::fmt::Display for BackjetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ListFailed(msg) => write!(f, "failed to list windows: {msg}"),
            Self::ClickFailed(msg) => write!(f, "failed to inject click: {msg}"),
        }
    }
}

impl std::error::Error for BackjetError {}

pub trait Backend {
    fn list_windows() -> Result<Vec<WindowInfo>, BackjetError>;

    fn click(window: &WindowInfo, x: f64, y: f64) -> Result<(), BackjetError>;
}

#[cfg(target_os = "macos")]
pub use macos::MacosBackend as PlatformBackend;

#[cfg(target_os = "windows")]
pub use windows::WindowsBackend as PlatformBackend;


pub fn list_windows() -> Result<Vec<WindowInfo>, BackjetError> {
    PlatformBackend::list_windows()
}

pub fn click(window: &WindowInfo, x: f64, y: f64) -> Result<(), BackjetError> {
    PlatformBackend::click(window, x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_windows_returns_ok() {
        let result = list_windows();
        assert!(result.is_ok(), "list_windows() failed: {:?}", result.err());
    }

    #[test]
    fn list_windows_returns_nonempty() {
        let windows = list_windows().unwrap();
        assert!(
            !windows.is_empty(),
            "Expected at least one window, got none"
        );
    }

    #[test]
    fn window_info_fields_populated() {
        let windows = list_windows().unwrap();
        for w in &windows {
            assert!(!w.title.is_empty(), "Window title should not be empty");
            assert!(w.pid > 0, "Window PID should be > 0, got {}", w.pid);
        }
    }

    #[test]
    fn no_duplicate_window_ids() {
        let windows = list_windows().unwrap();
        let mut ids: Vec<u64> = windows.iter().map(|w| w.window_id).collect();
        ids.sort();
        let before = ids.len();
        ids.dedup();
        assert_eq!(before, ids.len(), "Found duplicate window IDs");
    }

    #[test]
    fn click_invalid_window_does_not_panic() {
        let fake = WindowInfo {
            title: "nonexistent".into(),
            pid: 99999,
            window_id: 0xDEAD_BEEF,
        };
        let _ = click(&fake, 10.0, 10.0);
    }

    #[test]
    fn error_display_formatting() {
        let e = BackjetError::ListFailed("test error".into());
        assert_eq!(format!("{e}"), "failed to list windows: test error");

        let e = BackjetError::ClickFailed("click error".into());
        assert_eq!(format!("{e}"), "failed to inject click: click error");
    }

    #[test]
    fn window_info_clone_and_debug() {
        let w = WindowInfo {
            title: "Test".into(),
            pid: 42,
            window_id: 123,
        };
        let w2 = w.clone();
        assert_eq!(w2.title, "Test");
        assert_eq!(w2.pid, 42);
        assert_eq!(w2.window_id, 123);
        let _ = format!("{:?}", w);
    }
}
