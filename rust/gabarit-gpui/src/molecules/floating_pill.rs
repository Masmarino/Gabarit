use std::rc::Rc;

use gpui::{
    App, ClickEvent, FontWeight, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::glass::{GGlassDensity, GMaterial, panel};
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

#[derive(IntoElement)]
pub struct GFloatingPill {
    id: SharedString,
    label: SharedString,
    icon: SharedString,
    click: Option<ClickHandler>,
}

impl GFloatingPill {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        GFloatingPill {
            id: id.into(),
            label: label.into(),
            icon: "arrow-down".into(),
            click: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = icon.into();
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

impl RenderOnce for GFloatingPill {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        panel(GMaterial::content(GGlassDensity::Thick), radius::FULL, cx)
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .reachable(cx)
            .occlude()
            .flex()
            .items_center()
            .gap(px(6.))
            .h(px(32.))
            .px(px(14.))
            .cursor_pointer()
            .hover_veil(cx)
            .when_some(self.click, |pill, click| {
                pill.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(icon(&self.icon, px(14.), colors.accent_text))
            .child(
                div()
                    .g_text(text::CALLOUT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.text_primary)
                    .child(self.label),
            )
    }
}
