//! A row that opens a page (5.2): its icon, its name, its value and the chevron, in a form's card
//! (`GFormSection::menu`). The same row everywhere, as `GMenuRow` on Apple and on Android.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::form::metrics;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

const GROUP: &str = "g-menu-row";

#[derive(IntoElement)]
pub struct GMenuRow {
    id: ElementId,
    title: SharedString,
    icon: Option<&'static str>,
    value: Option<SharedString>,
    content: Option<AnyElement>,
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
            on_click: None,
        }
    }

    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon = Some(name);
        self
    }

    /// Its value, discreet, before the chevron.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Its own content in place of the icon and the title (a person, a community); the title stays its name for a
    /// screen reader.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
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
            .reachable(cx)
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
            .cursor(CursorStyle::PointingHand)
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
            .child(
                div()
                    .absolute()
                    .top(px(3.))
                    .bottom(px(3.))
                    .left(px(8.))
                    .right(px(8.))
                    .rounded(px(radius::ROW))
                    .bg(colors.row_hover)
                    .opacity(0.)
                    .group_hover(GROUP, |style| style.opacity(1.)),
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
