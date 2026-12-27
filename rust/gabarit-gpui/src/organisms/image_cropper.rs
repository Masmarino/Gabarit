use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, Bounds, Corners, Image, InteractiveElement, IntoElement, MouseButton, ParentElement,
    PathBuilder, Pixels, Point, RenderOnce, SharedString, Styled, Window, canvas, div, point, px,
    size,
};

use crate::theme::{black, white};
use crate::tokens::radius;

type OnMove = Rc<dyn Fn(f64, f64, &mut Window, &mut App)>;
type OnZoom = Rc<dyn Fn(f64, &mut Window, &mut App)>;

const RADIUS: f32 = radius::GLASS;

#[derive(IntoElement)]
pub struct GImageCropper {
    id: SharedString,
    image: Arc<Image>,
    size: f32,
    shown: Bounds<f32>,
    on_move: Option<OnMove>,
    on_zoom: Option<OnZoom>,
}

impl GImageCropper {
    pub fn new(
        id: impl Into<SharedString>,
        image: Arc<Image>,
        size: f32,
        shown: Bounds<f32>,
    ) -> Self {
        GImageCropper {
            id: id.into(),
            image,
            size,
            shown,
            on_move: None,
            on_zoom: None,
        }
    }

    pub fn on_move(mut self, moved: impl Fn(f64, f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_move = Some(Rc::new(moved));
        self
    }

    pub fn on_zoom(mut self, zoomed: impl Fn(f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_zoom = Some(Rc::new(zoomed));
        self
    }
}

fn paint_veil(frame: Bounds<Pixels>, side: f32, window: &mut Window) {
    const STEPS: usize = 16;
    let (o, c, r) = (frame.origin, side / 2., RADIUS);
    for (sx, sy) in [(-1f32, -1f32), (1., -1.), (1., 1.), (-1., 1.)] {
        let p = |dx: f32, dy: f32| point(o.x + px(c + sx * dx), o.y + px(c + sy * dy));
        let angle = |i: usize| std::f32::consts::FRAC_PI_2 * i as f32 / STEPS as f32;
        // `PathBuilder` cuts a hollow shape into triangles; `Path` only makes a fan.
        let mut path = PathBuilder::fill();
        path.move_to(p(c, 0.));
        path.line_to(p(c, c - r));
        for i in 0..=STEPS {
            path.line_to(p(c - r + r * angle(i).cos(), c - r + r * angle(i).sin()));
        }
        path.line_to(p(0., c));
        for i in (0..=STEPS).rev() {
            path.line_to(p(c * angle(i).cos(), c * angle(i).sin()));
        }
        path.close();
        if let Ok(path) = path.build() {
            window.paint_path(path, black(0.55));
        }
    }
}

impl RenderOnce for GImageCropper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let held = window.use_keyed_state(self.id.clone(), cx, |_, _| None::<Point<Pixels>>);
        let (picture, shown, side) = (self.image, self.shown, self.size);
        let picture = canvas(
            move |_, window, cx| picture.use_render_image(window, cx),
            move |frame, picture, window, _| {
                let Some(picture) = picture else { return };
                let bounds = Bounds::new(
                    point(
                        frame.origin.x + px(shown.origin.x),
                        frame.origin.y + px(shown.origin.y),
                    ),
                    size(px(shown.size.width), px(shown.size.height)),
                );
                let _ =
                    window.paint_image(frame, bounds, Corners::all(px(RADIUS)), picture, 0, false);
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let veil = canvas(
            |_, _, _| {},
            move |frame, _, window, _| paint_veil(frame, side, window),
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let (down, moving, up, out) = (held.clone(), held.clone(), held.clone(), held);
        let (on_move, on_zoom) = (self.on_move, self.on_zoom);
        div()
            .id(self.id)
            .relative()
            .size(px(side))
            .flex_none()
            .rounded(px(RADIUS))
            .bg(black(1.))
            .cursor_grab()
            .child(picture)
            .child(veil)
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .size(px(side))
                    .rounded_full()
                    .border_2()
                    .border_color(white(0.85)),
            )
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                down.write(cx, Some(event.position));
                cx.stop_propagation();
            })
            .on_mouse_move(move |event, window, cx| {
                let Some(before) = *moving.read(cx) else {
                    return;
                };
                if event.pressed_button != Some(MouseButton::Left) {
                    moving.write(cx, None);
                    return;
                }
                moving.write(cx, Some(event.position));
                if let Some(on_move) = &on_move {
                    let by = event.position - before;
                    on_move(
                        f64::from(f32::from(by.x)),
                        f64::from(f32::from(by.y)),
                        window,
                        cx,
                    );
                }
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| up.write(cx, None))
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| out.write(cx, None))
            .on_scroll(move |event, window, cx| {
                if let Some(on_zoom) = &on_zoom {
                    let by = f32::from(event.delta.pixel_delta(window.line_height()).y);
                    on_zoom(1. + f64::from(by) * 0.004, window, cx);
                }
            })
    }
}
