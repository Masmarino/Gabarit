use std::rc::Rc;

use gpui::{
    App, ClickEvent, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{GTextStyle, text};

#[derive(IntoElement)]
pub struct GTextLink {
    id: SharedString,
    label: SharedString,
    icon: Option<&'static str>,
    style: GTextStyle,
    color: Option<Hsla>,
    strong: bool,
    boxed: bool,
    tight: bool,
    click: Option<ClickHandler>,
}

impl GTextLink {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        GTextLink {
            id: id.into(),
            label: label.into(),
            icon: None,
            style: text::CAPTION,
            color: None,
            strong: false,
            boxed: false,
            tight: false,
            click: None,
        }
    }

    pub fn icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn style(mut self, style: GTextStyle) -> Self {
        self.style = style;
        self
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn strong(mut self) -> Self {
        self.strong = true;
        self
    }

    pub fn boxed(mut self) -> Self {
        self.boxed = true;
        self
    }

    pub fn tight(mut self) -> Self {
        self.boxed = true;
        self.tight = true;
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

impl RenderOnce for GTextLink {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let color = self.color.unwrap_or(colors.accent_text);
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .reachable(cx)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.))
            .g_text(self.style)
            .when(self.strong, |link| link.font_weight(FontWeight::SEMIBOLD))
            .text_color(color)
            .cursor_pointer()
            .map(|link| {
                if self.boxed {
                    link.map(|link| {
                        if self.tight {
                            link.px(px(4.)).rounded(px(4.))
                        } else {
                            link.px(px(6.)).py(px(2.)).rounded(px(6.))
                        }
                    })
                    .hover_veil_of(colors.hover)
                } else {
                    link.hover(|style| style.underline())
                }
            })
            .when_some(self.click, |link, click| {
                link.on_click(move |event, window, cx| click(event, window, cx))
            })
            .children(self.icon.map(|name| icon(name, px(12.), color)))
            .child(gpui::Text::new_inaccessible(self.label))
    }
}
