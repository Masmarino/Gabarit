use crate::assets::icon;
use crate::theme::{GTextExt, white};
use crate::tokens::text;
use gpui::{
    App, Bounds, ElementId, FontWeight, IntoElement, MouseButton, MouseDownEvent, ParentElement,
    Pixels, RenderOnce, SharedString, Styled, Window, canvas, div, prelude::*, px,
};
use std::cell::Cell;
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GScrubber {
    id: ElementId,
    share: f32,
    elapsed: SharedString,
    left: SharedString,
    mark: Option<(Option<&'static str>, SharedString)>,
    seek: Rc<dyn Fn(f32, &mut Window, &mut App)>,
}

impl GScrubber {
    pub fn new(
        id: impl Into<ElementId>,
        share: f32,
        elapsed: impl Into<SharedString>,
        left: impl Into<SharedString>,
        seek: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        GScrubber {
            id: id.into(),
            share: share.clamp(0., 1.),
            elapsed: elapsed.into(),
            left: left.into(),
            mark: None,
            seek: Rc::new(seek),
        }
    }

    pub fn mark(mut self, icon: Option<&'static str>, mark: impl Into<SharedString>) -> Self {
        self.mark = Some((icon, mark.into()));
        self
    }
}

impl RenderOnce for GScrubber {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let bounds = window
            .use_keyed_state(self.id.clone(), cx, |_, _| {
                Rc::new(Cell::new(Bounds::<Pixels>::default()))
            })
            .read(cx)
            .clone();
        let (measured, seek) = (bounds.clone(), self.seek);
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .id(self.id)
                    .relative()
                    .h(px(22.))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        move |event: &MouseDownEvent, window, cx| {
                            let track = bounds.get();
                            let width = f32::from(track.size.width).max(1.);
                            let at = f32::from(event.position.x - track.origin.x) / width;
                            seek(at.clamp(0., 1.), window, cx);
                        },
                    )
                    .child(
                        canvas(move |b, _, _| measured.set(b), |_, _, _, _| {})
                            .absolute()
                            .size_full(),
                    )
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .h(px(7.))
                            .rounded_full()
                            .bg(white(0.22))
                            .child(
                                div()
                                    .absolute()
                                    .left_0()
                                    .top_0()
                                    .h_full()
                                    .w(gpui::relative(self.share))
                                    .min_w(px(7.))
                                    .rounded_full()
                                    .bg(white(0.72)),
                            ),
                    ),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .justify_between()
                    .items_center()
                    .g_text(text::CAPTION)
                    .text_color(white(0.6))
                    .child(self.elapsed)
                    .child(self.left)
                    .children(self.mark.map(|(symbol, mark)| {
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .flex()
                            .justify_center()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(3.))
                                    .px(px(6.))
                                    .py(px(2.))
                                    .rounded(px(4.))
                                    .bg(white(0.16))
                                    .children(symbol.map(|name| icon(name, px(9.), white(0.75))))
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(white(0.75))
                                            .child(mark),
                                    ),
                            )
                    })),
            )
    }
}
