use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::foundations::form_metrics as metrics;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{opacity, radius, text};

const GROUP: &str = "g-menu-row";

#[derive(IntoElement)]
pub struct GMenuRow {
    id: ElementId,
    title: SharedString,
    icon: Option<&'static str>,
    value: Option<SharedString>,
    content: Option<AnyElement>,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl GMenuRow {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        GMenuRow {
            id: id.into(),
            title: title.into(),
            icon: None,
            value: None,
            content: None,
            disabled: false,
            on_click: None,
        }
    }

    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon = Some(name);
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for GMenuRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let active = !self.disabled;
        let content = self.content.unwrap_or_else(|| {
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .children(
                    self.icon
                        .map(|name| icon(name, px(17.), colors.accent_text)),
                )
                .child(
                    div()
                        .g_text(text::BODY)
                        .text_color(colors.text_primary)
                        .child(gpui::Text::new_inaccessible(self.title.clone())),
                )
                .into_any_element()
        });
        div()
            .id(self.id)
            .group(GROUP)
            .role(Role::Button)
            .aria_label(self.title)
            .when(active, |this| {
                this.reachable(cx).cursor(CursorStyle::PointingHand)
            })
            .when(!active, |this| this.opacity(opacity::DISABLED))
            .relative()
            .flex()
            .w_full()
            .min_w_0()
            .items_center()
            .gap(px(12.))
            .px(px(16.))
            .py(px(8.))
            .min_h(px(metrics::ROW_HEIGHT))
            .rounded(px(radius::ROW))
            .when_some(self.on_click.filter(|_| active), |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
            .child(
                div()
                    .absolute()
                    .top(px(metrics::ROW_GAP))
                    .bottom(px(metrics::ROW_GAP))
                    .left(px(metrics::ROW_INSET))
                    .right(px(metrics::ROW_INSET))
                    .rounded(px(radius::ROW))
                    .bg(colors.row_hover)
                    .opacity(0.)
                    .when(active, |this| {
                        this.group_hover(GROUP, |style| style.opacity(1.))
                    }),
            )
            .child(div().relative().flex_1().min_w_0().child(content))
            .children(self.value.map(|value| {
                div()
                    .relative()
                    .flex_none()
                    .g_text(text::BODY)
                    .text_color(colors.text_secondary)
                    .child(value)
            }))
            .child(div().relative().flex_none().child(icon(
                "caret-right",
                px(13.),
                colors.text_discret,
            )))
    }
}
