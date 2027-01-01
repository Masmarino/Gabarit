use crate::corners::GCorners as _;
use crate::layouts::wheel::SmoothWheel;
use gpui::{App, Corners, IntoElement, ParentElement, Pixels, Styled, Window, div};

pub fn round_as_window<E: Styled>(element: E, corners: Corners<Pixels>) -> E {
    element.corners(corners)
}

pub fn window_frame(
    content: impl IntoElement,
    _window: &mut Window,
    _cx: &mut App,
) -> gpui::AnyElement {
    let content = div()
        .relative()
        .size_full()
        .child(SmoothWheel)
        .child(content);
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    {
        on_linux::frame(content.into_any_element(), _window, _cx)
    }
    #[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
    content.into_any_element()
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod on_linux {
    use gpui::{
        AnyElement, App, BoxShadow, CursorStyle, Decorations, HitboxBehavior, InteractiveElement,
        IntoElement, MouseButton, ParentElement, Pixels, Point, ResizeEdge, Size, Styled, Tiling,
        Window, canvas, div, hsla, point, prelude::FluentBuilder, px,
    };

    const SHADOW: Pixels = px(10.);

    pub fn frame(content: AnyElement, window: &mut Window, cx: &mut App) -> AnyElement {
        let Decorations::Client { tiling } = window.window_decorations() else {
            // The window manager draws the frame (X11 without a compositor, KDE).
            window.set_client_inset(px(0.));
            return content;
        };
        window.set_client_inset(SHADOW);
        let corners = crate::title_bar::window_corners(window);
        window.set_client_corner_radii(corners);
        let last = window.use_keyed_state("g-window-edge", cx, |_, _| None::<ResizeEdge>);
        div()
            .id("g-window-frame")
            .size_full()
            .when(!tiling.top, |d| d.pt(SHADOW))
            .when(!tiling.bottom, |d| d.pb(SHADOW))
            .when(!tiling.left, |d| d.pl(SHADOW))
            .when(!tiling.right, |d| d.pr(SHADOW))
            .child(
                canvas(
                    |_, window, _| {
                        window.insert_hitbox(
                            gpui::Bounds::new(point(px(0.), px(0.)), window.viewport_size()),
                            HitboxBehavior::Normal,
                        )
                    },
                    move |_, zone, window, _| {
                        if let Some(edge) =
                            edge(window.mouse_position(), window.viewport_size(), tiling)
                        {
                            window.set_cursor_style(cursor(edge), &zone);
                        }
                    },
                )
                .absolute()
                .size_full(),
            )
            .on_mouse_move(move |event, window, cx| {
                let edge = edge(event.position, window.viewport_size(), tiling);
                if *last.read(cx) != edge {
                    last.update(cx, |last, _| *last = edge);
                    window.refresh();
                }
            })
            .on_mouse_down(MouseButton::Left, move |event, window, _| {
                if let Some(edge) = edge(event.position, window.viewport_size(), tiling) {
                    window.start_window_resize(edge);
                }
            })
            .child(
                super::round_as_window(div(), corners)
                    .id("g-window-content")
                    .size_full()
                    .cursor(CursorStyle::Arrow)
                    .when(!tiling.is_tiled(), |d| {
                        d.shadow(vec![
                            BoxShadow::new(px(0.), px(0.), hsla(0., 0., 0., 0.4))
                                .blur_radius(SHADOW / 2.),
                        ])
                    })
                    .on_mouse_move(|_, _, cx| cx.stop_propagation())
                    .child(content),
            )
            .into_any_element()
    }

    fn edge(position: Point<Pixels>, size: Size<Pixels>, tiling: Tiling) -> Option<ResizeEdge> {
        let (top, bottom) = (
            !tiling.top && position.y < SHADOW,
            !tiling.bottom && position.y > size.height - SHADOW,
        );
        let (left, right) = (
            !tiling.left && position.x < SHADOW,
            !tiling.right && position.x > size.width - SHADOW,
        );
        if !(top || bottom || left || right) {
            return None;
        }
        let corner = SHADOW * 2.;
        let (near_top, near_bottom) = (
            !tiling.top && position.y < corner,
            !tiling.bottom && position.y > size.height - corner,
        );
        let (near_left, near_right) = (
            !tiling.left && position.x < corner,
            !tiling.right && position.x > size.width - corner,
        );
        Some(match () {
            _ if near_top && near_left => ResizeEdge::TopLeft,
            _ if near_top && near_right => ResizeEdge::TopRight,
            _ if near_bottom && near_left => ResizeEdge::BottomLeft,
            _ if near_bottom && near_right => ResizeEdge::BottomRight,
            _ if top => ResizeEdge::Top,
            _ if bottom => ResizeEdge::Bottom,
            _ if left => ResizeEdge::Left,
            _ => ResizeEdge::Right,
        })
    }

    fn cursor(edge: ResizeEdge) -> CursorStyle {
        match edge {
            ResizeEdge::Top | ResizeEdge::Bottom => CursorStyle::ResizeUpDown,
            ResizeEdge::Left | ResizeEdge::Right => CursorStyle::ResizeLeftRight,
            ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorStyle::ResizeUpLeftDownRight,
            ResizeEdge::TopRight | ResizeEdge::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_edges_are_in_the_shadow_only() {
            let size = gpui::size(px(800.), px(600.));
            let at = |x: f32, y: f32, tiling| edge(point(px(x), px(y)), size, tiling);
            let free = Tiling::default();
            assert_eq!(at(400., 300., free), None);
            assert_eq!(at(400., 12., free), None, "on the content");
            assert_eq!(at(400., 4., free), Some(ResizeEdge::Top));
            assert_eq!(at(4., 15., free), Some(ResizeEdge::TopLeft));
            assert_eq!(at(795., 595., free), Some(ResizeEdge::BottomRight));
            assert_eq!(at(795., 300., free), Some(ResizeEdge::Right));
            assert_eq!(at(400., 4., Tiling::tiled()), None, "maximized: no edge");
        }
    }
}
