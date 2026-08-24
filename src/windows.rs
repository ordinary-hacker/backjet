// SPDX-License-Identifier: MPL-2.0

use crate::{Backend, BackjetError, WindowInfo};

use windows::Win32::Foundation::{BOOL, HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
    PostMessageW, WM_LBUTTONDOWN, WM_LBUTTONUP,
};

pub struct WindowsBackend;

impl Backend for WindowsBackend {
    fn list_windows() -> Result<Vec<WindowInfo>, BackjetError> {
        let mut windows: Vec<WindowInfo> = Vec::new();

        let result = unsafe {
            EnumWindows(
                Some(enum_window_callback),
                LPARAM(&mut windows as *mut Vec<WindowInfo> as isize),
            )
        };

        if result.is_err() {
            return Err(BackjetError::ListFailed("EnumWindows failed".into()));
        }

        Ok(windows)
    }

    fn click(window: &WindowInfo, x: f64, y: f64) -> Result<(), BackjetError> {
        let hwnd = HWND(window.window_id as *mut _);
        let xi = x as i32;
        let yi = y as i32;

        let lparam = LPARAM(((yi as u16 as usize) << 16 | (xi as u16 as usize)) as isize);

        unsafe {
            PostMessageW(hwnd, WM_LBUTTONDOWN, WPARAM(0x0001), lparam)
                .map_err(|e| BackjetError::ClickFailed(format!("PostMessageW mouse-down failed: {e}")))?;
            PostMessageW(hwnd, WM_LBUTTONUP, WPARAM(0), lparam)
                .map_err(|e| BackjetError::ClickFailed(format!("PostMessageW mouse-up failed: {e}")))?;
        }

        Ok(())
    }
}

unsafe extern "system" fn enum_window_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
    unsafe {
        let windows = &mut *(lparam.0 as *mut Vec<WindowInfo>);

        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }

        let text_len = GetWindowTextLengthW(hwnd);
        if text_len == 0 {
            return BOOL(1);
        }

        let mut buffer = vec![0u16; (text_len + 1) as usize];
        let actual_len = GetWindowTextW(hwnd, &mut buffer);
        if actual_len == 0 {
            return BOOL(1);
        }

        let title = String::from_utf16_lossy(&buffer[..actual_len as usize]);

        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));

        windows.push(WindowInfo {
            title,
            pid,
            window_id: hwnd.0 as u64,
        });

        BOOL(1) // continue enumeration
    }
}
