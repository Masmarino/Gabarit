use gpui::{
    AnyElement, App, Div, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, prelude::*, px,
};

use crate::atoms::icon_tile::GIconTile;
use crate::atoms::waveform::GWaveform;
use crate::glass::thick_ground;
use crate::theme::{ActiveTheme, GTextExt, alpha, mix, white};
use crate::tokens::{GGroundMode, text};

const RADIUS: f32 = 10.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GBubbleSide {
    Mine(Hsla),
    Other,
    Named,
}

#[derive(Clone, Copy, Debug)]
pub struct GBubbleInk {
    pub text: Hsla,
    pub detail: Hsla,
    pub faint: Hsla,
    pub accent: Hsla,
    pub quoted: Hsla,
    pub name: Hsla,
    pub mark: Hsla,
    pub hollow: Hsla,
}

impl GBubbleInk {
    pub fn of(side: GBubbleSide, cx: &App) -> Self {
        let colors = cx.theme().colors;
        match side {
            GBubbleSide::Mine(_) => GBubbleInk {
                text: white(1.),
                detail: white(0.7),
                faint: white(0.6),
                accent: white(1.),
                quoted: white(0.75),
                name: white(0.9),
                mark: white(0.6),
                hollow: white(0.10),
            },
            _ => GBubbleInk {
                text: colors.ink,
                detail: colors.text_secondary,
                faint: colors.text_discret,
                accent: colors.accent_text,
                quoted: colors.text_secondary,
                name: colors.accent_text,
                mark: colors.accent,
                hollow: alpha(colors.track, 0.6),
            },
        }
    }
}

/// The ground of a message received: apart from the card it lies on, which is almost white on a light ground.
pub fn received_ground(cx: &App) -> Hsla {
    let theme = cx.theme();
    match theme.ground.mode {
        GGroundMode::Light => mix(thick_ground(cx), theme.colors.ink, 0.06),
        GGroundMode::Dark => theme.colors.glass_thick,
    }
}

pub fn chat_bubble(side: GBubbleSide, last: bool, cx: &App) -> Div {
    let colors = cx.theme().colors;
    let bubble = div().rounded(px(RADIUS));
    let bubble = match side {
        GBubbleSide::Mine(color) => bubble.bg(color).text_color(white(1.)),
        GBubbleSide::Other => bubble.bg(received_ground(cx)).text_color(colors.ink),
        GBubbleSide::Named => bubble
            .text_color(colors.ink)
            .bg(mix(received_ground(cx), colors.accent, 0.10))
            .border_1()
            .border_color(alpha(colors.accent, 0.35)),
    };
    match (last, side) {
        (false, _) => bubble,
        (true, GBubbleSide::Mine(_)) => bubble.rounded_br(px(4.)),
        (true, _) => bubble.rounded_bl(px(4.)),
    }
}

#[derive(IntoElement)]
pub struct GChatBubble {
    side: GBubbleSide,
    last: bool,
    faded: bool,
    children: Vec<AnyElement>,
}

impl GChatBubble {
    pub fn new(side: GBubbleSide) -> Self {
        GChatBubble {
            side,
            last: false,
            faded: false,
            children: Vec::new(),
        }
    }

    pub fn last(mut self, last: bool) -> Self {
        self.last = last;
        self
    }

    pub fn faded(mut self) -> Self {
        self.faded = true;
        self
    }
}

impl ParentElement for GChatBubble {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GChatBubble {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = GBubbleInk::of(self.side, cx);
        chat_bubble(self.side, self.last, cx)
            .px(px(14.))
            .py(px(9.))
            .g_text(text::BODY)
            .when(self.faded, |bubble| bubble.italic().text_color(ink.faint))
            .children(self.children)
    }
}

#[derive(IntoElement)]
pub struct GBubbleItem {
    leading: Option<AnyElement>,
    title: SharedString,
    detail: SharedString,
    ink: GBubbleInk,
    cut: bool,
}

impl GBubbleItem {
    pub fn new(
        title: impl Into<SharedString>,
        detail: impl Into<SharedString>,
        ink: GBubbleInk,
    ) -> Self {
        GBubbleItem {
            leading: None,
            title: title.into(),
            detail: detail.into(),
            ink,
            cut: false,
        }
    }

    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    pub fn cut(mut self) -> Self {
        self.cut = true;
        self
    }
}

impl RenderOnce for GBubbleItem {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .children(self.leading)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(
                        div()
                            .g_text(text::HEADLINE)
                            .when(self.cut, |title| {
                                title.whitespace_nowrap().overflow_hidden().text_ellipsis()
                            })
                            .child(self.title),
                    )
                    .child(
                        div()
                            .g_text(text::CAPTION)
                            .text_color(self.ink.detail)
                            .child(self.detail),
                    ),
            )
    }
}

#[derive(IntoElement)]
pub struct GVoiceNote {
    side: GBubbleSide,
    levels: Vec<f32>,
    playing: bool,
    progress: Option<f64>,
    time: SharedString,
}

impl GVoiceNote {
    pub fn new(side: GBubbleSide, levels: Vec<f32>, time: impl Into<SharedString>) -> Self {
        GVoiceNote {
            side,
            levels,
            playing: false,
            progress: None,
            time: time.into(),
        }
    }

    pub fn playing(mut self, playing: bool, progress: Option<f64>) -> Self {
        self.playing = playing;
        self.progress = progress;
        self
    }
}

impl RenderOnce for GVoiceNote {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let mine = matches!(self.side, GBubbleSide::Mine(_));
        let (played, rest, ground) = if mine {
            (white(1.), white(0.45), white(0.16))
        } else {
            (
                colors.accent,
                alpha(colors.text_secondary, 0.6),
                colors.accent,
            )
        };
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(
                GIconTile::new(if self.playing {
                    "pause-fill"
                } else {
                    "play-fill"
                })
                .icon_size(14.)
                .tint(white(1.))
                .ground(ground),
            )
            .child(
                GWaveform::new(self.levels)
                    .progress(self.progress)
                    .colors(played, rest),
            )
            .child(div().g_text(text::CAPTION).child(self.time))
    }
}

#[derive(IntoElement)]
pub struct GLinkPreview {
    title: SharedString,
    summary: SharedString,
    site: SharedString,
    ink: GBubbleInk,
}

impl GLinkPreview {
    pub fn new(
        title: impl Into<SharedString>,
        summary: impl Into<SharedString>,
        site: impl Into<SharedString>,
        ink: GBubbleInk,
    ) -> Self {
        GLinkPreview {
            title: title.into(),
            summary: summary.into(),
            site: site.into(),
            ink,
        }
    }
}

impl RenderOnce for GLinkPreview {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(div().g_text(text::HEADLINE).child(self.title))
            .child(
                div()
                    .g_text(text::CALLOUT)
                    .text_color(self.ink.detail)
                    .child(self.summary),
            )
            .child(
                div()
                    .g_text(text::CAPTION)
                    .text_color(self.ink.faint)
                    .child(self.site),
            )
    }
}
