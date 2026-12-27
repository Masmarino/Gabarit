use gpui::{
    App, Bounds, Entity, Pixels, Render, SharedString, Size, TitlebarOptions, Window,
    WindowBackgroundAppearance, WindowBounds, WindowHandle, WindowKind, WindowOptions, point, px,
};

pub struct GWindow {
    options: WindowOptions,
    framed: bool,
}

impl GWindow {
    pub fn titled(title: impl Into<SharedString>, bounds: Bounds<Pixels>) -> Self {
        GWindow {
            options: WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some(title.into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(18.), px(18.))),
                }),
                ..Default::default()
            },
            framed: true,
        }
    }

    pub fn panel(bounds: Bounds<Pixels>) -> Self {
        GWindow {
            options: WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                focus: false,
                show: true,
                kind: WindowKind::PopUp,
                is_movable: false,
                is_resizable: false,
                is_minimizable: false,
                window_background: WindowBackgroundAppearance::Transparent,
                ..Default::default()
            },
            framed: false,
        }
    }

    pub fn min_size(mut self, size: Size<Pixels>) -> Self {
        self.options.window_min_size = Some(size);
        self
    }

    pub fn app_id(mut self, id: impl Into<String>) -> Self {
        self.options.app_id = Some(id.into());
        self
    }

    pub fn focused(mut self) -> Self {
        self.options.focus = true;
        self
    }

    pub fn movable(mut self) -> Self {
        self.options.is_movable = true;
        self
    }

    pub fn not_minimizable(mut self) -> Self {
        self.options.is_minimizable = false;
        self
    }

    // GPUI holds the animations to 30 a second when another app is in front.
    pub fn full_frame_rate(mut self) -> Self {
        self.options.inactive_frame_interval = None;
        self
    }

    pub fn options(self) -> WindowOptions {
        if self.framed {
            framed(self.options)
        } else {
            self.options
        }
    }
}

pub fn framed(options: WindowOptions) -> WindowOptions {
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    {
        WindowOptions {
            window_decorations: Some(gpui::WindowDecorations::Client),
            window_background: WindowBackgroundAppearance::Transparent,
            ..options
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
    options
}

// GPUI opens the window on the next turn of its loop, never during the call.
pub fn open_window<V: 'static + Render>(
    options: WindowOptions,
    view: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    then: impl FnOnce(Result<WindowHandle<V>, String>, &mut App) + 'static,
    cx: &mut App,
) {
    let opening = cx.open_window(options, view);
    cx.spawn(async move |cx| {
        let window = opening.await.map_err(|error| error.to_string());
        cx.update(|cx| then(window, cx));
    })
    .detach();
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    #[test]
    fn a_panel_has_no_bar_and_lets_what_is_behind_show() {
        let options = GWindow::panel(Bounds::default()).options();
        assert!(options.titlebar.is_none());
        assert!(!options.focus && !options.is_resizable && !options.is_movable);
        let titled = GWindow::titled("Settings", Bounds::default()).options();
        assert!(titled.titlebar.is_some_and(|bar| bar.appears_transparent));
    }
}
