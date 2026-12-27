use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px, white,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::GTextExt;
use crate::tokens::text;
use crate::tooltip::GTooltip;

#[derive(IntoElement)]
pub struct GBarPill {
    id: ElementId,
    icon: &'static str,
    label: SharedString,
    name: SharedString,
    color: Hsla,
    large: bool,
    compact: bool,
    hint: Option<SharedString>,
    click: Option<ClickHandler>,
}

impl GBarPill {
    pub fn new(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
        color: impl Into<Hsla>,
    ) -> Self {
        let label = label.into();
        GBarPill {
            id: id.into(),
            icon,
            name: label.clone(),
            label,
            color: color.into(),
            large: false,
            compact: false,
            hint: None,
            click: None,
        }
    }

    pub fn large(mut self) -> Self {
        self.large = true;
        self
    }

    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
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

impl RenderOnce for GBarPill {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color;
        let (height, side, gap, style) = if self.large {
            (28., 12., 6., text::HEADLINE)
        } else {
            (24., 10., 5., text::CALLOUT)
        };
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.name)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(gap))
            .h(px(height))
            .px(px(if self.compact { 5. } else { side }))
            .rounded(px(8.))
            .bg(color)
            .child(icon(self.icon, px(14.), white()))
            .when(!self.compact, |pill| {
                pill.child(
                    div()
                        .g_text(style)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(white())
                        .child(self.label),
                )
            })
            .when_some(self.hint, |pill, hint| {
                pill.tooltip(move |_, cx| cx.new(|_| GTooltip::new(hint.clone())).into())
            })
            .map(|pill| match self.click {
                Some(click) => pill
                    .reachable(cx)
                    .cursor_pointer()
                    .hover_veil_of(color.opacity(0.85))
                    .active(move |style| style.bg(color.opacity(0.7)))
                    .on_click(move |event, window, cx| click(event, window, cx)),
                None => pill.opacity(0.85),
            })
    }
}
