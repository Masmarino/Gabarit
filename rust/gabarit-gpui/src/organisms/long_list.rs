use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ElementId, Empty, IntoElement, ListAlignment, ListState,
    ParentElement, Pixels, RenderOnce, Role, SharedString, Styled, Window, canvas, div, list,
    point, prelude::*, px,
};

use crate::theme::{ActiveTheme, alpha};

type RenderRow = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;

struct ThumbDrag {
    grab: Pixels,
}

#[derive(IntoElement)]
pub struct GLongList {
    id: ElementId,
    state: ListState,
    render_row: RenderRow,
    label: SharedString,
}

impl GLongList {
    pub fn state(count: usize, from_end: bool) -> ListState {
        let alignment = if from_end {
            ListAlignment::Bottom
        } else {
            ListAlignment::Top
        };
        ListState::new(count, alignment, px(600.))
    }

    pub fn new(
        id: impl Into<ElementId>,
        state: ListState,
        render_row: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        GLongList {
            id: id.into(),
            state,
            render_row: Rc::new(render_row),
            label: SharedString::default(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for GLongList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let state = self.state.clone();
        let render_row = self.render_row.clone();
        let track = window.use_keyed_state(self.id.clone(), cx, |_, _| Bounds::<Pixels>::default());

        let viewport = state.viewport_bounds().size.height;
        let max_offset = state.max_offset_for_scrollbar().y;
        let offset = -state.scroll_px_offset_for_scrollbar().y;
        let total = viewport + max_offset;
        let thumb = (max_offset > px(0.) && viewport > px(0.)).then(|| {
            let height = (viewport * (viewport / total)).max(px(32.));
            let top = (viewport - height) * (offset / max_offset).clamp(0., 1.);
            (top, height)
        });

        let thumb_color = alpha(colors.border, 0.45);
        let thumb_hover = alpha(colors.border, 0.75);
        let scrollbar = thumb.map(|(top, height)| {
            let drag_state = state.clone();
            let end_state = state.clone();
            let track = track.clone();
            div()
                .id("g-scrollbar")
                .group("g-scrollbar")
                .absolute()
                .top_0()
                .right_0()
                .bottom_0()
                .w(px(12.))
                .child({
                    let track = track.clone();
                    canvas(
                        move |bounds, _, cx| track.update(cx, |stored, _| *stored = bounds),
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full()
                })
                .child(
                    div()
                        .id("g-scrollbar-thumb")
                        .absolute()
                        .top(top)
                        .right(px(3.))
                        .w(px(5.))
                        .h(height)
                        .rounded_full()
                        .bg(thumb_color)
                        .group_hover("g-scrollbar", move |style| style.w(px(7.)).bg(thumb_hover))
                        .on_drag(ThumbDrag { grab: px(0.) }, move |_, offset, _, cx| {
                            let _ = offset;
                            cx.new(|_| Empty)
                        })
                        .on_drag_move::<ThumbDrag>(move |event, window, cx| {
                            if !drag_state.is_scrollbar_dragging() {
                                drag_state.scrollbar_drag_started();
                            }
                            let bounds = *track.read(cx);
                            let grab = event.drag(cx).grab;
                            let span = (bounds.size.height - height).max(px(1.));
                            let fraction =
                                ((event.event.position.y - bounds.top() - grab - height / 2.)
                                    / span)
                                    .clamp(0., 1.);
                            drag_state
                                .set_offset_from_scrollbar(point(px(0.), -(max_offset * fraction)));
                            window.refresh();
                        })
                        .on_mouse_up_out(gpui::MouseButton::Left, move |_, _, _| {
                            end_state.scrollbar_drag_ended()
                        })
                        .on_mouse_up(gpui::MouseButton::Left, {
                            let state = state.clone();
                            move |_, _, _| state.scrollbar_drag_ended()
                        }),
                )
        });

        div()
            .id(self.id)
            .role(Role::List)
            .aria_label(self.label)
            .relative()
            .size_full()
            .child(
                list(self.state, move |index, window, cx| {
                    render_row(index, window, cx)
                })
                .size_full(),
            )
            .children(scrollbar)
    }
}
