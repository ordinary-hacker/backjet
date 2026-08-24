// SPDX-License-Identifier: MPL-2.0

use crate::{Backend, BackjetError, WindowInfo};

use core_foundation::base::{CFType, TCFType, ToVoid};
use core_foundation::number::CFNumber;
use core_foundation::string::{CFString, CFStringRef};
use core_graphics::event::{CGEvent, CGEventType, CGMouseButton};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
use core_graphics::geometry::CGPoint;
use core_graphics::window::{
    copy_window_info, kCGNullWindowID, kCGWindowListExcludeDesktopElements,
    kCGWindowListOptionOnScreenOnly, kCGWindowName, kCGWindowNumber, kCGWindowOwnerName,
    kCGWindowOwnerPID,
};

pub struct MacosBackend;

impl Backend for MacosBackend {
    fn list_windows() -> Result<Vec<WindowInfo>, BackjetError> {
        let options = kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements;

        let window_list = copy_window_info(options, kCGNullWindowID)
            .ok_or_else(|| BackjetError::ListFailed("CGWindowListCopyWindowInfo returned null".into()))?;

        let mut windows = Vec::new();

        for entry in window_list.iter() {
            let dict: core_foundation::dictionary::CFDictionary<CFString, CFType> =
                unsafe { TCFType::wrap_under_get_rule(*entry as *const _) };

            let pid = match get_number_value(&dict, unsafe { kCGWindowOwnerPID }) {
                Some(v) => v as u32,
                None => continue,
            };

            let window_id = match get_number_value(&dict, unsafe { kCGWindowNumber }) {
                Some(v) => v as u64,
                None => continue,
            };

            let title = get_string_value(&dict, unsafe { kCGWindowName })
                .or_else(|| get_string_value(&dict, unsafe { kCGWindowOwnerName }))
                .unwrap_or_default();

            if title.is_empty() {
                continue;
            }

            windows.push(WindowInfo {
                title,
                pid,
                window_id,
            });
        }

        Ok(windows)
    }

    fn click(window: &WindowInfo, x: f64, y: f64) -> Result<(), BackjetError> {
        let pid = window.pid as i32;

        let source = CGEventSource::new(CGEventSourceStateID::CombinedSessionState)
            .map_err(|_| BackjetError::ClickFailed("failed to create CGEventSource".into()))?;

        let point = CGPoint::new(x, y);

        let mouse_down = CGEvent::new_mouse_event(
            source.clone(),
            CGEventType::LeftMouseDown,
            point,
            CGMouseButton::Left,
        )
        .map_err(|_| BackjetError::ClickFailed("failed to create mouse-down event".into()))?;

        let mouse_up = CGEvent::new_mouse_event(
            source,
            CGEventType::LeftMouseUp,
            point,
            CGMouseButton::Left,
        )
        .map_err(|_| BackjetError::ClickFailed("failed to create mouse-up event".into()))?;

        mouse_down.post_to_pid(pid);
        mouse_up.post_to_pid(pid);

        Ok(())
    }
}

fn get_number_value(
    dict: &core_foundation::dictionary::CFDictionary<CFString, CFType>,
    key: CFStringRef,
) -> Option<i64> {
    let key_cfstring: CFString = unsafe { TCFType::wrap_under_get_rule(key) };
    if dict.contains_key(&key_cfstring) {
        let value = dict.get(&key_cfstring);
        let cf_number: CFNumber = unsafe {
            TCFType::wrap_under_get_rule(value.to_void() as *const _)
        };
        cf_number.to_i64()
    } else {
        None
    }
}

fn get_string_value(
    dict: &core_foundation::dictionary::CFDictionary<CFString, CFType>,
    key: CFStringRef,
) -> Option<String> {
    let key_cfstring: CFString = unsafe { TCFType::wrap_under_get_rule(key) };
    if dict.contains_key(&key_cfstring) {
        let value = dict.get(&key_cfstring);
        let cf_string: CFString = unsafe {
            TCFType::wrap_under_get_rule(value.to_void() as *const _)
        };
        Some(cf_string.to_string())
    } else {
        None
    }
}
