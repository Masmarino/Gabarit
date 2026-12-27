use gpui::{Pixels, Window, px};

pub fn opened(_window: &Window) {
    #[cfg(windows)]
    {
        let _ = on_windows::round(_window);
    }
}

// Under Windows the window is not transparent: the system cuts it, 8 points on Windows 11, square on Windows 10.
pub fn panel_radius(_window: &Window) -> Pixels {
    #[cfg(windows)]
    {
        if on_windows::round(_window) {
            px(8.)
        } else {
            px(0.)
        }
    }
    #[cfg(not(windows))]
    px(18.)
}

pub fn hide_system_buttons(_window: &Window) {
    #[cfg(target_os = "macos")]
    on_mac::hide_traffic_lights(_window);
}

#[cfg(target_os = "macos")]
mod on_mac {
    use objc2_app_kit::{NSView, NSWindowButton};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    // GPUI puts the buttons back in place at each layout, without showing them again.
    pub fn hide_traffic_lights(window: &gpui::Window) {
        let Ok(handle) = HasWindowHandle::window_handle(window) else {
            return;
        };
        let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
            return;
        };
        // SAFETY: GPUI gives its `GPUIView`, an `NSView` alive as long as the window is.
        let view: &NSView = unsafe { appkit.ns_view.cast::<NSView>().as_ref() };
        let Some(window) = view.window() else { return };
        for button in [
            NSWindowButton::CloseButton,
            NSWindowButton::MiniaturizeButton,
            NSWindowButton::ZoomButton,
        ] {
            if let Some(button) = window.standardWindowButton(button) {
                button.setHidden(true);
            }
        }
    }
}

#[cfg(windows)]
mod on_windows {
    use std::ffi::c_void;

    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            window: *mut c_void,
            attribute: u32,
            value: *const c_void,
            size: u32,
        ) -> i32;
    }

    const CORNER_PREFERENCE: u32 = 33;
    const ROUND: u32 = 2;

    // Windows 10 refuses the attribute (E_INVALIDARG): the window stays square.
    pub fn round(window: &gpui::Window) -> bool {
        let Ok(handle) = HasWindowHandle::window_handle(window) else {
            return false;
        };
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return false;
        };
        let preference = ROUND;
        // SAFETY: GPUI's window is alive; `preference` is a u32 valid during the call, of the given size.
        let result = unsafe {
            DwmSetWindowAttribute(
                win32.hwnd.get() as *mut c_void,
                CORNER_PREFERENCE,
                (&preference as *const u32).cast(),
                size_of::<u32>() as u32,
            )
        };
        result == 0
    }
}
