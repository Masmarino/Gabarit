use crate::assets::icon;
use crate::button::ClickHandler;
use crate::keyboard::{GReachable, focus_ring_on_dark};
use crate::overlay_pill::GOverlayPill;
use crate::theme::GTextExt;
use crate::tokens::text;
use crate::tooltip::GTooltip;
use gpui::{
    App, ClickEvent, FontWeight, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    Styled, Window, div, prelude::*, px,
};
use std::rc::Rc;

#[derive(Clone)]
pub struct GZoomWords {
    pub out: SharedString,
    pub out_hint: SharedString,
    pub fit: SharedString,
    pub fit_hint: SharedString,
    pub into: SharedString,
    pub into_hint: SharedString,
}

#[derive(IntoElement)]
pub struct GZoomControls {
    words: GZoomWords,
    level: Option<SharedString>,
    least: bool,
    most: bool,
    out: ClickHandler,
    fit: ClickHandler,
    into: ClickHandler,
}

impl GZoomControls {
    pub fn new(
        words: GZoomWords,
        out: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        fit: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        into: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        GZoomControls {
            words,
            level: None,
            least: false,
            most: false,
            out: Rc::new(out),
            fit: Rc::new(fit),
            into: Rc::new(into),
        }
    }

    pub fn level(mut self, level: Option<impl Into<SharedString>>) -> Self {
        self.level = level.map(Into::into);
        self
    }

    pub fn ends(mut self, least: bool, most: bool) -> Self {
        self.least = least;
        self.most = most;
        self
    }
}

fn zoom_step(
    id: &'static str,
    label: SharedString,
    hint: SharedString,
    click: ClickHandler,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .reachable_with(focus_ring_on_dark())
        .tooltip(move |_, cx| cx.new(|_| GTooltip::new(hint.clone())).into())
        .cursor_pointer()
        .on_click(move |event, window, cx| click(event, window, cx))
}

impl RenderOnce for GZoomControls {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let GZoomWords {
            out,
            out_hint,
            fit,
            fit_hint,
            into,
            into_hint,
        } = self.words;
        GOverlayPill::bare()
            .bar()
            .child(
                zoom_step("zoom-out", out, out_hint, self.out)
                    .px(px(10.))
                    .when(self.least, |step| step.opacity(0.4))
                    .child(icon("magnifying-glass-minus", px(16.), gpui::white())),
            )
            .children(self.level.map(|level| {
                zoom_step("zoom-fit", fit, fit_hint, self.fit)
                    .min_w(px(44.))
                    .g_text(text::CALLOUT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(gpui::white())
                    .child(level)
            }))
            .child(
                zoom_step("zoom-in", into, into_hint, self.into)
                    .px(px(10.))
                    .when(self.most, |step| step.opacity(0.4))
                    .child(icon("magnifying-glass-plus", px(16.), gpui::white())),
            )
    }
}
