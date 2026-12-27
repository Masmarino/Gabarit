use std::rc::Rc;

use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, FontWeight, Hsla, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::artwork::GArtwork;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt, alpha, black};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GMediaShelf {
    id: SharedString,
    margin: f32,
    gap: f32,
    children: Vec<AnyElement>,
}

impl GMediaShelf {
    pub fn new(id: impl Into<SharedString>, margin: f32) -> Self {
        GMediaShelf {
            id: id.into(),
            margin,
            gap: 12.,
            children: Vec::new(),
        }
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
}

impl ParentElement for GMediaShelf {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GMediaShelf {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let indent = || div().flex_none().w(px(self.margin - self.gap));
        div()
            .id(self.id.clone())
            .flex()
            .gap(px(self.gap))
            .mx(px(-self.margin))
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .child(indent())
            .children(self.children)
            .child(indent())
    }
}

#[derive(IntoElement)]
pub struct GMediaCard {
    id: SharedString,
    width: f32,
    title: SharedString,
    subtitle: SharedString,
    artwork: GArtwork,
    click: Option<ClickHandler>,
}

impl GMediaCard {
    pub fn new(
        id: impl Into<SharedString>,
        width: f32,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
        artwork: GArtwork,
    ) -> Self {
        GMediaCard {
            id: id.into(),
            width,
            title: title.into(),
            subtitle: subtitle.into(),
            artwork,
            click: None,
        }
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GMediaCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(SharedString::from(format!(
                "{}, {}",
                self.title, self.subtitle
            )))
            .reachable(cx)
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(5.))
            .w(px(self.width))
            .hover_dim()
            .cursor_pointer()
            .when_some(self.click, |card, click| {
                card.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(self.artwork.shadow(vec![
                BoxShadow::new(px(0.), px(4.), black(0.12)).blur_radius(px(10.)),
            ]))
            .child(
                div()
                    .g_text(text::FOOTNOTE)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.text_primary)
                    .truncate()
                    .child(self.title),
            )
            .child(
                div()
                    .g_text(text::CAPTION_2)
                    .text_color(colors.text_secondary)
                    .truncate()
                    .child(self.subtitle),
            )
    }
}

#[derive(IntoElement)]
pub struct GMediaHeader {
    kind: SharedString,
    title: SharedString,
    subtitle: SharedString,
    artwork: GArtwork,
    glow: Option<Hsla>,
    actions: Vec<AnyElement>,
}

impl GMediaHeader {
    pub fn new(
        kind: impl Into<SharedString>,
        title: impl Into<SharedString>,
        artwork: GArtwork,
    ) -> Self {
        GMediaHeader {
            kind: kind.into(),
            title: title.into(),
            subtitle: SharedString::default(),
            artwork,
            glow: None,
            actions: Vec::new(),
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    pub fn glow(mut self, glow: Option<Hsla>) -> Self {
        self.glow = glow;
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

impl RenderOnce for GMediaHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let glow = self.glow.unwrap_or(colors.accent);
        div()
            .flex()
            .items_center()
            .gap(px(28.))
            .pb(px(12.))
            .child(self.artwork.shadow(vec![
                BoxShadow::new(px(0.), px(8.), alpha(glow, 0.28)).blur_radius(px(18.)),
            ]))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap(px(6.))
                    .child(
                        div()
                            .g_text(text::CAPTION)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(colors.text_discret)
                            .child(self.kind),
                    )
                    .child(
                        div()
                            .g_text(text::LARGE_TITLE)
                            .text_color(colors.text_primary)
                            .child(self.title),
                    )
                    .when(!self.subtitle.is_empty(), |column| {
                        column.child(
                            div()
                                .g_text(text::CALLOUT)
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(colors.accent_text)
                                .child(self.subtitle),
                        )
                    })
                    .child(div().flex().gap(px(8.)).pt(px(12.)).children(self.actions)),
            )
    }
}
