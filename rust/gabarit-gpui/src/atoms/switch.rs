use std::rc::Rc;

use gpui::{
    App, CursorStyle, ElementId, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, Role,
    SharedString, Styled, Toggled, Window, div, prelude::*, px,
};

use crate::motion;
use crate::relief::{GPointer, Live, knob};
use crate::theme::{ActiveTheme, GTextExt, alpha, black};
use crate::tokens::{opacity, text};

pub type ChangeHandler<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

pub(crate) fn row_label(
    title: SharedString,
    detail: Option<SharedString>,
    ink: Option<Hsla>,
    cx: &App,
) -> impl IntoElement + use<> {
    let colors = cx.theme().colors;
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(2.))
        .child(
            div()
                .g_text(text::BODY)
                .text_color(ink.unwrap_or(colors.text_primary))
                .child(title),
        )
        .when_some(detail, |this, detail| {
            this.child(
                div()
                    .g_text(text::CAPTION)
                    .text_color(colors.text_discret)
                    .child(detail),
            )
        })
}

#[derive(IntoElement)]
pub struct GSwitch {
    id: ElementId,
    on: bool,
    live: Live,
    held: bool,
}

impl GSwitch {
    pub(crate) fn new(id: impl Into<ElementId>, on: bool, live: Live, held: bool) -> Self {
        GSwitch {
            id: id.into(),
            on,
            live,
            held,
        }
    }
}

pub(crate) fn glass_knob(size: Pixels, held: bool, cx: &App) -> gpui::Div {
    let radius = size / 2.;
    div()
        .relative()
        .rounded_full()
        .child(crate::glass::control_glass(
            "g-knob-glass",
            crate::glass::GMaterial::liquid().nested(),
            radius,
            held,
            cx,
        ))
        .child(motion::spring_to(
            knob(size).absolute().top_0().left_0().size_full(),
            "g-knob-white",
            motion::SNAPPY,
            held,
            cx,
            |white, phase: gpui::AnimationPhase| white.opacity(1. - phase.0.clamp(0., 1.)),
        ))
}

pub(crate) const SWITCH_WIDTH: f32 = 36.0;

pub(crate) const SWITCH_HEIGHT: f32 = 20.0;

impl RenderOnce for GSwitch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let reduce_motion = cx.theme().reduce_motion;
        let (on, live, held) = (self.on, self.live, self.held);
        let knob_size = SWITCH_HEIGHT - 4.0;
        let travel = SWITCH_WIDTH - 4.0 - knob_size;
        let group = SharedString::new_static(live.group);
        let rim = if on {
            alpha(colors.border, 0.0)
        } else if live.hovered() {
            colors.border
        } else {
            alpha(colors.border, 0.35)
        };
        let mut track = div()
            .id(self.id.clone())
            .relative()
            .flex_none()
            .w(px(SWITCH_WIDTH))
            .h(px(SWITCH_HEIGHT))
            .rounded_full()
            .border_1()
            .border_color(rim);
        if live.follows() {
            let hover_rim = if on { rim } else { colors.border };
            track = track.group_hover(group.clone(), move |style| style.border_color(hover_rim));
        }
        let stretch = knob_size * 0.18;
        let mut thumb = glass_knob(px(knob_size), held, cx)
            .id("g-knob")
            .absolute()
            .top(px(1.))
            .size(px(knob_size))
            .shadow(vec![
                gpui::BoxShadow::new(px(0.), px(1.), black(if held { 0.1 } else { 0.18 }))
                    .blur_radius(px(1.5)),
            ]);
        if held && !reduce_motion {
            thumb = thumb.w(px(knob_size + stretch));
        }
        let target = if on { 1. } else { 0. };
        let thumb = motion::spring_to(
            thumb,
            "g-knob-slide",
            motion::SNAPPY,
            target,
            cx,
            move |thumb, t: f32| {
                if (t - target).abs() < 0.002 && on {
                    thumb.right(px(1.))
                } else {
                    thumb.left(px(1. + travel * t))
                }
            },
        );
        let (off_ground, on_ground) = (colors.track, colors.accent);
        motion::fade_color(
            track.child(thumb),
            "g-switch-ground",
            on,
            off_ground,
            on_ground,
            |track, color| track.bg(color),
        )
    }
}

#[derive(IntoElement)]
pub struct GToggle {
    id: ElementId,
    title: SharedString,
    detail: Option<SharedString>,
    on: bool,
    disabled: bool,
    ink: Option<Hsla>,
    preview: Option<GPointer>,
    on_change: Option<ChangeHandler<bool>>,
}

impl GToggle {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>, on: bool) -> Self {
        GToggle {
            id: id.into(),
            title: title.into(),
            detail: None,
            on,
            disabled: false,
            ink: None,
            preview: None,
            on_change: None,
        }
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn ink(mut self, ink: impl Into<Hsla>) -> Self {
        self.ink = Some(ink.into());
        self
    }

    pub fn preview(mut self, preview: Option<GPointer>) -> Self {
        self.preview = preview;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |value, window, cx| {
            handler(&value, window, cx)
        }));
        self
    }
}

impl RenderOnce for GToggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let live = Live::new("g-toggle", self.preview, !self.disabled);
        let (held, press) = motion::use_press(self.id.clone(), window, cx);
        let held = live.pressed() || (live.follows() && held);
        let on = self.on;
        let mut row = div()
            .id(self.id.clone())
            .group("g-toggle")
            .flex()
            .items_center()
            .gap(px(12.))
            .w_full()
            .role(Role::Switch)
            .aria_label(self.title.clone())
            .aria_toggled(if on { Toggled::True } else { Toggled::False })
            .when(self.disabled, |this| this.opacity(opacity::DISABLED));
        if live.follows() {
            row = motion::on_press(row, &press)
                .cursor(CursorStyle::PointingHand)
                .focusable()
                .tab_stop(true);
            if let Some(handler) = self.on_change.clone() {
                row = row.on_click(move |_, window, cx| handler(!on, window, cx));
            }
        }
        let title = self.title.clone();
        row.child(row_label(title, self.detail.clone(), self.ink, cx))
            .child(GSwitch::new("g-switch", on, live, held))
    }
}
