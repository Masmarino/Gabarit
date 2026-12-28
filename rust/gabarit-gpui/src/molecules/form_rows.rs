use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, Hsla, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::foundations::form_metrics as metrics;
use crate::hover::GPurpose;
use crate::keyboard::GReachable;
use crate::relief::GPointer;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{opacity, radius, text};

#[derive(IntoElement)]
pub struct GLabeledContent {
    title: SharedString,
    value: AnyElement,
}

impl GLabeledContent {
    pub fn new(title: impl Into<SharedString>, value: impl IntoElement) -> Self {
        GLabeledContent {
            title: title.into(),
            value: value.into_any_element(),
        }
    }
}

impl RenderOnce for GLabeledContent {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .w_full()
            .g_text(text::BODY)
            .child(
                div()
                    .flex_1()
                    .text_color(colors.text_primary)
                    .child(self.title),
            )
            .child(div().text_color(colors.text_secondary).child(self.value))
    }
}

#[derive(IntoElement)]
pub struct GFormRowButton {
    id: ElementId,
    title: SharedString,
    icon: Option<&'static str>,
    destructive: bool,
    disabled: bool,
    preview: Option<GPointer>,
    on_click: Option<ClickHandler>,
}

impl GFormRowButton {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        GFormRowButton {
            id: id.into(),
            title: title.into(),
            icon: None,
            destructive: false,
            disabled: false,
            preview: None,
            on_click: None,
        }
    }

    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon = Some(name);
        self
    }

    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn preview(mut self, preview: Option<GPointer>) -> Self {
        self.preview = preview;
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

impl RenderOnce for GFormRowButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let foreground = if self.destructive {
            colors.error_text
        } else {
            colors.accent_text
        };
        let purpose = match self.icon {
            _ if self.destructive => Some(GPurpose::Remove),
            Some("check" | "seal-check") => Some(GPurpose::Confirm),
            _ => None,
        };
        let active = !self.disabled;
        let follows = active && self.preview.is_none();
        let lit = active && self.preview.is_some();
        let (name, title) = (self.icon, self.title.clone());
        let label = move |ink: Hsla| {
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .g_text(text::BODY)
                .text_color(ink)
                .when_some(name, |this, name| this.child(icon(name, px(15.), ink)))
                .child(gpui::Text::new_inaccessible(title.clone()))
        };
        let row = div()
            .flex()
            .items_center()
            .w_full()
            .min_h(px(metrics::ROW_HEIGHT));
        let button = div()
            .id(self.id)
            .group(ROW)
            .relative()
            .rounded(px(radius::ROW))
            .role(Role::Button)
            .aria_label(self.title)
            .when(!active, |this| this.opacity(opacity::DISABLED))
            .when(follows, |this| {
                this.reachable(cx)
                    .cursor(CursorStyle::PointingHand)
                    .when_some(self.on_click, |this, handler| {
                        this.on_click(move |event, window, cx| handler(event, window, cx))
                    })
            });
        if let Some(purpose) = purpose {
            let cover = active.then(|| purpose.cover(ROW, px(radius::ROW), lit, cx));
            return row.px(px(16.)).justify_end().child(
                button
                    .mx(px(-8.))
                    .px(px(8.))
                    .py(px(5.))
                    .child(label(foreground))
                    .children(cover.map(|(cover, ink)| {
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .child(cover.px(px(8.)).child(label(ink)))
                    })),
            );
        }
        row.child(
            button
                .flex()
                .items_center()
                .w_full()
                .min_h(px(metrics::ROW_HEIGHT))
                .px(px(16.))
                .child(
                    div()
                        .absolute()
                        .top(px(metrics::ROW_GAP))
                        .bottom(px(metrics::ROW_GAP))
                        .left(px(metrics::ROW_INSET))
                        .right(px(metrics::ROW_INSET))
                        .rounded(px(radius::ROW))
                        .bg(colors.row_hover)
                        .opacity(if lit { 1. } else { 0. })
                        .when(follows, |this| {
                            this.group_hover(ROW, |style| style.opacity(1.))
                        }),
                )
                .child(
                    label(foreground)
                        .relative()
                        .when(self.preview == Some(GPointer::Pressed), |this| {
                            this.opacity(0.6)
                        }),
                ),
        )
    }
}

const ROW: &str = "g-row-button";

pub(crate) enum Row {
    Card(AnyElement),
    Button(AnyElement),
    Bare(AnyElement),
}

pub(crate) fn row_hover_fill(cx: &App) -> gpui::Hsla {
    alpha(cx.theme().colors.row_hover, 1.0)
}
