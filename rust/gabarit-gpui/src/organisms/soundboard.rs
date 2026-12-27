use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;
use crate::zoom::{GScaledText, scaled};

pub const WIDTH: f32 = 296.;
const TILE: f32 = 89.;

#[derive(IntoElement)]
pub struct GSoundTile {
    id: ElementId,
    name: SharedString,
    said: Option<SharedString>,
    picture: AnyElement,
    click: Option<ClickHandler>,
}

impl GSoundTile {
    pub fn new(
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        picture: impl IntoElement,
    ) -> Self {
        GSoundTile {
            id: id.into(),
            name: name.into(),
            said: None,
            picture: picture.into_any_element(),
            click: None,
        }
    }

    pub fn said(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GSoundTile {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.said.unwrap_or_else(|| self.name.clone()))
            .reachable(cx)
            .w(px(TILE))
            .min_h(px(64.))
            .p(px(6.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .rounded(px(10.))
            .bg(colors.hover)
            .hover_veil_of(colors.press)
            .active(|style| style.opacity(0.8))
            .cursor_pointer()
            .when_some(self.click, |tile, click| {
                tile.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(div().h(px(30.)).flex().items_center().child(self.picture))
            .child(
                div()
                    .w_full()
                    .text_center()
                    .g_text(text::CAPTION)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.text_primary)
                    .line_clamp(2)
                    .child(self.name),
            )
    }
}

#[derive(IntoElement)]
pub struct GSoundboard {
    id: ElementId,
    empty: SharedString,
    items: Vec<Item>,
}

enum Item {
    Section(SharedString),
    Tile(AnyElement),
}

impl GSoundboard {
    pub fn new(id: impl Into<ElementId>, empty: impl Into<SharedString>) -> Self {
        GSoundboard {
            id: id.into(),
            empty: empty.into(),
            items: Vec::new(),
        }
    }

    pub fn section(mut self, title: impl Into<SharedString>) -> Self {
        self.items.push(Item::Section(title.into()));
        self
    }

    pub fn tile(mut self, tile: GSoundTile) -> Self {
        self.items.push(Item::Tile(tile.into_any_element()));
        self
    }
}

impl RenderOnce for GSoundboard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        if self.items.is_empty() {
            return div()
                .w(px(WIDTH - 8.))
                .px(px(8.))
                .py(px(6.))
                .g_text(text::CALLOUT)
                .text_color(colors.text_secondary)
                .child(self.empty)
                .into_any_element();
        }
        div()
            .id(self.id)
            .w(px(WIDTH - 8.))
            .max_h(px(280.))
            .overflow_y_scroll()
            .restrict_scroll_to_axis()
            .flex()
            .flex_wrap()
            .gap(px(6.))
            .px(px(4.))
            .pb(px(4.))
            .children(self.items.into_iter().map(|item| {
                match item {
                    Item::Tile(tile) => tile,
                    Item::Section(title) => div()
                        .w_full()
                        .pt(px(6.))
                        .px(px(2.))
                        .g_text(text::CAPTION)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(colors.text_secondary)
                        .child(title)
                        .into_any_element(),
                }
            }))
            .into_any_element()
    }
}

#[derive(IntoElement)]
pub struct GOffer {
    id: ElementId,
    icon: &'static str,
    label: SharedString,
    scale: Option<f32>,
    click: Option<ClickHandler>,
}

impl GOffer {
    pub fn new(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
    ) -> Self {
        GOffer {
            id: id.into(),
            icon,
            label: label.into(),
            scale: None,
            click: None,
        }
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = Some(scale);
        self
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GOffer {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let boxed = self.scale.is_some();
        let k = scaled(self.scale.unwrap_or(1.));
        let (ground, over, ink) = if boxed {
            (
                alpha(colors.accent, 0.08),
                alpha(colors.accent, 0.14),
                colors.accent_text,
            )
        } else {
            (colors.hover, colors.press, colors.accent)
        };
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .reachable(cx)
            .map(|line| {
                if boxed {
                    line.size_full().px(k(12.)).rounded(k(12.))
                } else {
                    line.mt(px(6.))
                        .mx(px(4.))
                        .px(px(10.))
                        .py(px(8.))
                        .rounded(px(10.))
                }
            })
            .flex()
            .items_center()
            .gap(k(8.))
            .bg(ground)
            .hover_veil_of(over)
            .cursor_pointer()
            .when_some(self.click, |line, click| {
                line.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(icon(self.icon, k(if boxed { 15. } else { 14. }), ink))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .g_text_at(self.scale.unwrap_or(1.), text::FOOTNOTE)
                    .text_color(colors.text_secondary)
                    .child(self.label),
            )
            .when(boxed, |line| {
                line.child(icon("caret-right", k(12.), colors.ink_3))
            })
    }
}
