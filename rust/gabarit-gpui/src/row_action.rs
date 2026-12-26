//! A settings row (5.2): its icon, its name, what makes it precise below, and its command on the right
//! ([`GRowAction`]), an icon and a word in the accent.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, Hsla, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::{GHover, GPurpose};
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{opacity, radius, text};

/// `GSettingRow::new("bell", "Notifications").detail("On").trailing(…)`, in a `GFormSection::row`.
#[derive(IntoElement)]
pub struct GSettingRow {
    icon: &'static str,
    title: SharedString,
    detail: SharedString,
    trailing: Option<AnyElement>,
}

impl GSettingRow {
    pub fn new(icon: &'static str, title: impl Into<SharedString>) -> Self {
        GSettingRow {
            icon,
            title: title.into(),
            detail: SharedString::default(),
            trailing: None,
        }
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = detail.into();
        self
    }

    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }
}

impl RenderOnce for GSettingRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .w_full()
            // The same height on one line or two: the command keeps the same margins everywhere.
            .min_h(px(38.))
            .child(icon(self.icon, px(17.), colors.text_secondary))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .g_text(text::BODY)
                            .text_color(colors.text_primary)
                            .child(self.title),
                    )
                    .when(!self.detail.is_empty(), |this| {
                        this.child(
                            div()
                                .g_text(text::CALLOUT)
                                .text_color(colors.text_discret)
                                .child(self.detail),
                        )
                    }),
            )
            .children(self.trailing)
    }
}

const GROUP: &str = "g-row-action";

/// A row's command: an icon and a word, all of the same width so that they line up from one row to the next. Green
/// under the pointer when it confirms or adds (a check, a plus), red when it is `destructive()`. Without `on_click`, a
/// `GMenuButton` takes it as its trigger.
#[derive(IntoElement)]
pub struct GRowAction {
    id: ElementId,
    icon: &'static str,
    label: SharedString,
    destructive: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl GRowAction {
    pub fn new(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
    ) -> Self {
        GRowAction {
            id: id.into(),
            icon,
            label: label.into(),
            destructive: false,
            disabled: false,
            on_click: None,
        }
    }

    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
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

impl RenderOnce for GRowAction {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let ink = if self.destructive {
            colors.error_text
        } else {
            colors.accent_text
        };
        let purpose = match self.icon {
            // What opens a menu does nothing yet.
            _ if self.on_click.is_none() => None,
            _ if self.destructive => Some(GPurpose::Remove),
            "check" | "plus" => Some(GPurpose::Confirm),
            _ => None,
        };
        let (name, label) = (self.icon, self.label.clone());
        let content = move |this: gpui::Stateful<gpui::Div>, ink: Hsla| {
            this.flex()
                .items_center()
                .gap(px(6.))
                .px(px(10.))
                .g_text(text::BODY)
                .text_color(ink)
                .child(icon(name, px(15.), ink))
                .child(gpui::Text::new_inaccessible(label.clone()))
        };
        let shape = px(radius::ROW);
        let row = content(div().id(self.id), ink)
            .group(GROUP)
            .relative()
            .role(Role::Button)
            .aria_label(self.label)
            .flex_none()
            .h(px(30.))
            .min_w(px(98.))
            .mr(px(-2.))
            .rounded(shape);
        if self.disabled {
            return row.opacity(opacity::DISABLED);
        }
        row.cursor(CursorStyle::PointingHand)
            .map(|this| match purpose {
                Some(purpose) => {
                    let (cover, ink) = purpose.cover(GROUP, shape, false, cx);
                    this.child(content(cover, ink))
                }
                None => this.hover_veil(cx),
            })
            .when_some(self.on_click, |this, handler| {
                this.reachable(cx)
                    .on_click(move |event, window, cx| handler(event, window, cx))
            })
    }
}
