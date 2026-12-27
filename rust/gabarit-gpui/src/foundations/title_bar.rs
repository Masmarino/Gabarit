use gpui::{
    App, Corners, Decorations, ElementId, InteractiveElement, MouseButton, Pixels, Window,
    WindowControlArea, px,
};

// Under Linux, GPUI leaves the title bar to the app: `window_control_area` acts on Windows and the Mac only.
const LEFT_TO_THE_APP: bool = cfg!(any(target_os = "linux", target_os = "freebsd"));

pub const WINDOW_CORNER_RADIUS: f32 = 10.;

pub fn window_corners(window: &Window) -> Corners<Pixels> {
    match window.window_decorations() {
        Decorations::Server => Corners::default(),
        Decorations::Client { tiling } => {
            let corner = |touches_an_edge: bool| {
                if touches_an_edge {
                    px(0.)
                } else {
                    px(WINDOW_CORNER_RADIUS)
                }
            };
            Corners {
                top_left: corner(tiling.top || tiling.left),
                top_right: corner(tiling.top || tiling.right),
                bottom_left: corner(tiling.bottom || tiling.left),
                bottom_right: corner(tiling.bottom || tiling.right),
            }
        }
    }
}

pub fn draws_window_buttons(window: &Window) -> bool {
    cfg!(windows)
        || (LEFT_TO_THE_APP && matches!(window.window_decorations(), Decorations::Client { .. }))
}

pub fn window_drag<E: InteractiveElement>(
    element: E,
    key: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> E {
    if !LEFT_TO_THE_APP {
        return element;
    }
    let pressed = window.use_keyed_state(key, cx, |_, _| false);
    let (down, out, up) = (pressed.clone(), pressed.clone(), pressed.clone());
    element
        .on_mouse_down(MouseButton::Left, move |_, _, cx| {
            down.update(cx, |p, _| *p = true)
        })
        .on_mouse_down_out(move |_, _, cx| out.update(cx, |p, _| *p = false))
        .on_mouse_up(MouseButton::Left, move |_, _, cx| {
            up.update(cx, |p, _| *p = false)
        })
        .on_mouse_move(move |event, window, cx| {
            if !*pressed.read(cx) {
                return;
            }
            pressed.update(cx, |p, _| *p = false);
            if event.pressed_button == Some(MouseButton::Left) {
                window.start_window_move();
            }
        })
}

pub fn window_button_click(area: WindowControlArea, window: &mut Window) {
    if !LEFT_TO_THE_APP {
        return;
    }
    match area {
        WindowControlArea::Min => window.minimize_window(),
        WindowControlArea::Max => window.zoom_window(),
        WindowControlArea::Close => window.remove_window(),
        WindowControlArea::Drag => {}
    }
}
