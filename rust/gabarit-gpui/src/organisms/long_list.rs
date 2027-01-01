use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Corners, Div, ElementId, Empty, IntoElement, ListAlignment, ListState,
    ParentElement, Pixels, RenderOnce, Role, SharedString, Styled, Window, canvas, div,
    linear_color_stop, linear_gradient, list, point, prelude::*, px,
};

use crate::glass::{GGlassDensity, GMaterial};
use crate::ground::{self, GBackdrop, GGroundPaint};
use crate::theme::{ActiveTheme, alpha};
use crate::tokens::radius;

type RenderRow = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;

/// The rows fade this far above what floats over the end of the list.
const FADE_ABOVE: f32 = 36.;
/// What is left below when the fade is full: at the very end, there is none.
const FADE_FULL: f32 = 48.;
const FADE_DEPTH: f32 = 0.94;
const FADE_LENGTH: f32 = 50.;
const FADE_STEP: f32 = 1.;

/// The rows vanish into the very ground of the panel they lie in (`glass::regular_panel`), wherever it is in the window.
fn fade(height: Pixels, strength: f32, cx: &App) -> Div {
    let tint = GMaterial::content(GGlassDensity::Regular).tint(cx);
    let depth = FADE_DEPTH * strength;
    let whole = height + px(FADE_ABOVE);
    // The corners of the panel, inside its line.
    let corner = px(radius::GLASS - 1.);
    let band =
        |top: f32, height: Pixels| div().absolute().left_0().right_0().top(px(top)).h(height);
    // What the tint lets through is the ground: laid first, so that both together are the panel's own colour.
    let under = |shade: f32| 1. - (1. - shade) / (1. - shade * tint.a);
    let paint = GGroundPaint::of(cx);
    let grounds = (tint.a < 1.).then(|| {
        let steps = (FADE_LENGTH / FADE_STEP) as usize;
        let rising = (0..steps).map(move |step| {
            let shade = depth * (step as f32 + 0.5) / steps as f32;
            band(step as f32 * FADE_STEP, px(FADE_STEP))
                .opacity(under(shade))
                .child(ground::layer(paint, GBackdrop::Sharp, Corners::default()).size_full())
        });
        let corners = Corners {
            bottom_left: corner,
            bottom_right: corner,
            ..Default::default()
        };
        rising.chain([band(FADE_LENGTH, whole - px(FADE_LENGTH))
            .opacity(under(depth))
            .child(ground::layer(paint, GBackdrop::Sharp, corners).size_full())])
    });
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(whole)
        .children(grounds.into_iter().flatten())
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .rounded_b(corner)
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(alpha(tint, 0.), 0.),
                    linear_color_stop(
                        alpha(tint, tint.a * depth),
                        (px(FADE_LENGTH) / whole).min(1.),
                    ),
                )),
        )
}

struct ThumbDrag {
    grab: Pixels,
}

#[derive(IntoElement)]
pub struct GLongList {
    id: ElementId,
    state: ListState,
    render_row: RenderRow,
    label: SharedString,
    top: Pixels,
    bottom: Pixels,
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
            top: px(0.),
            bottom: px(0.),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// What floats over the two ends of the list: the rows pass beneath, and its first and last rows stop clear of it.
    pub fn insets(mut self, top: impl Into<Pixels>, bottom: impl Into<Pixels>) -> Self {
        self.top = top.into();
        self.bottom = bottom.into();
        self
    }
}

impl RenderOnce for GLongList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let state = self.state.clone();
        let render_row = self.render_row.clone();
        let track = window.use_keyed_state(self.id.clone(), cx, |_, _| Bounds::<Pixels>::default());

        let (inset_top, inset_bottom) = (self.top, self.bottom);
        let viewport = state.viewport_bounds().size.height;
        // gpui leaves the insets out of its own end, and a list held at its end has no place of its own.
        let content = viewport + state.max_offset_for_scrollbar().y;
        let max_offset = (content + inset_top + inset_bottom - viewport).max(px(0.));
        let offset = if state.logical_scroll_top().item_ix >= state.item_count() {
            max_offset
        } else {
            -state.scroll_px_offset_for_scrollbar().y
        };
        let total = viewport + max_offset;
        let thumb = (max_offset > px(0.) && viewport > px(0.)).then(|| {
            let span = (viewport - inset_top - inset_bottom).max(px(32.));
            let height = (span * (viewport / total)).max(px(32.));
            let top = (span - height) * (offset / max_offset).clamp(0., 1.);
            (top, height)
        });

        let strength = ((max_offset - offset).as_f32() / FADE_FULL).clamp(0., 1.);
        let fading =
            (inset_bottom > px(0.) && strength > 0.).then(|| fade(inset_bottom, strength, cx));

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
                .top(inset_top)
                .right_0()
                .bottom(inset_bottom)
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
                .size_full()
                .pt(inset_top)
                .pb(inset_bottom),
            )
            .children(fading)
            .children(scrollbar)
    }
}
