use crate::artwork::GArtwork;
use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::relief;
use crate::theme::{GTextExt, black, white};
use crate::tokens::text;
use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, ElementId, FontWeight, Hsla, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, Styled, Window, div, hsla, linear_color_stop,
    linear_gradient, prelude::*, px,
};
use std::rc::Rc;

const SHEET_RADIUS: f32 = 18.;

#[derive(IntoElement)]
pub struct GNowPlaying {
    id: SharedString,
    tint: Hsla,
    body: Vec<AnyElement>,
    foot: Vec<AnyElement>,
    close: Option<ClickHandler>,
}

impl GNowPlaying {
    pub fn new(id: impl Into<SharedString>, tint: impl Into<Hsla>) -> Self {
        GNowPlaying {
            id: id.into(),
            tint: tint.into(),
            body: Vec::new(),
            foot: Vec::new(),
            close: None,
        }
    }

    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.body.push(body.into_any_element());
        self
    }

    pub fn foot(mut self, foot: impl IntoElement) -> Self {
        self.foot.push(foot.into_any_element());
        self
    }

    pub fn on_close(
        mut self,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.close = Some(Rc::new(close));
        self
    }
}

impl RenderOnce for GNowPlaying {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let base = self.tint;
        let light = hsla(base.h, base.s, (base.l + 0.12).min(0.75), 1.);
        let dark = hsla((base.h + 0.05) % 1., base.s * 0.8, base.l * 0.45, 1.);
        let sheet = div()
            .id(self.id.clone())
            .occlude()
            .relative()
            .w(px(440.))
            .h_full()
            .max_h(px(760.))
            .flex()
            .flex_col()
            .gap(px(18.))
            .px(px(26.))
            .rounded(px(SHEET_RADIUS))
            .overflow_hidden()
            .bg(linear_gradient(
                160.,
                linear_color_stop(light, 0.),
                linear_color_stop(dark, 1.),
            ))
            .shadow(relief::floating_shadow())
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(SHEET_RADIUS))
                    .bg(black(0.38)),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .justify_center()
                    .pt(px(8.))
                    .child(div().w(px(38.)).h(px(5.)).rounded_full().bg(white(0.35))),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .gap(px(18.))
                    .children(self.body),
            )
            .children(
                self.foot
                    .into_iter()
                    .map(|part| div().relative().child(part)),
            );
        div()
            .id(SharedString::from(format!("{}-veil", self.id)))
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .py(px(16.))
            .bg(black(0.35))
            .cursor_pointer()
            .when_some(self.close, |veil, close| {
                veil.on_click(move |event, window, cx| close(event, window, cx))
            })
            .child(sheet)
    }
}

#[derive(IntoElement)]
pub struct GPlayingTitle {
    title: SharedString,
    subtitle: SharedString,
    artwork: GArtwork,
    back: Option<(ElementId, SharedString, ClickHandler)>,
}

impl GPlayingTitle {
    pub fn new(
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
        artwork: GArtwork,
    ) -> Self {
        GPlayingTitle {
            title: title.into(),
            subtitle: subtitle.into(),
            artwork,
            back: None,
        }
    }

    pub fn compact(
        mut self,
        id: impl Into<ElementId>,
        said: impl Into<SharedString>,
        back: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.back = Some((id.into(), said.into(), Rc::new(back)));
        self
    }
}

impl RenderOnce for GPlayingTitle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some((id, said, back)) = self.back {
            return div()
                .id(id)
                .role(Role::Button)
                .aria_label(said)
                .reachable(cx)
                .flex()
                .items_center()
                .gap(px(12.))
                .hover_dim()
                .cursor_pointer()
                .on_click(move |event, window, cx| back(event, window, cx))
                .child(self.artwork)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .g_text(text::HEADLINE)
                                .text_color(white(1.))
                                .truncate()
                                .child(self.title),
                        )
                        .child(
                            div()
                                .g_text(text::SUBHEADLINE)
                                .text_color(white(0.7))
                                .truncate()
                                .child(self.subtitle),
                        ),
                )
                .child(
                    div()
                        .size(px(34.))
                        .rounded(px(8.))
                        .bg(white(0.18))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon("caret-down", px(14.), white(1.))),
                )
                .into_any_element();
        }
        div()
            .flex()
            .flex_col()
            .flex_1()
            .gap(px(18.))
            .child(div().flex_1().flex().items_center().justify_center().child(
                self.artwork.shadow(vec![
                    BoxShadow::new(px(0.), px(14.), black(0.5)).blur_radius(px(26.)),
                ]),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .g_text(text::TITLE_2)
                            .font_weight(FontWeight::BOLD)
                            .text_color(white(1.))
                            .truncate()
                            .child(self.title),
                    )
                    .child(
                        div()
                            .g_text(text::TITLE_3)
                            .text_color(white(0.7))
                            .truncate()
                            .child(self.subtitle),
                    ),
            )
            .into_any_element()
    }
}
