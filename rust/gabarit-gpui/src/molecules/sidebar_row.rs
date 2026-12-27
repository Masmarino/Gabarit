use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, Hsla, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::motion::{self};
use crate::relief::GPointer;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{radius, text};

#[derive(IntoElement)]
pub struct GSidebarRow {
    id: ElementId,
    title: SharedString,
    icon: &'static str,
    selected: bool,
    warns: bool,
    detail: Option<SharedString>,
    subtitle: Option<SharedString>,
    icon_color: Option<Hsla>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    indent: f32,
    in_tree: bool,
    disclosure: Option<(bool, ClickHandler)>,
    preview: Option<GPointer>,
    on_click: Option<ClickHandler>,
}

pub(crate) const SIDEBAR_ROW_HEIGHT: f32 = 28.0;

impl GSidebarRow {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        icon: &'static str,
        selected: bool,
    ) -> Self {
        GSidebarRow {
            id: id.into(),
            title: title.into(),
            icon,
            selected,
            warns: false,
            detail: None,
            subtitle: None,
            icon_color: None,
            leading: None,
            trailing: None,
            indent: 0.,
            in_tree: false,
            disclosure: None,
            preview: None,
            on_click: None,
        }
    }

    pub fn warns(mut self) -> Self {
        self.warns = true;
        self
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into()).filter(|line: &SharedString| !line.is_empty());
        self
    }

    pub fn icon_color(mut self, color: Option<Hsla>) -> Self {
        self.icon_color = color;
        self
    }

    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    pub fn trailing(mut self, trailing: Option<impl IntoElement>) -> Self {
        self.trailing = trailing.map(IntoElement::into_any_element);
        self
    }

    pub fn indent(mut self, indent: f32) -> Self {
        self.indent = indent;
        self
    }

    pub fn in_tree(mut self) -> Self {
        self.in_tree = true;
        self
    }

    pub fn disclosure(
        mut self,
        open: bool,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.disclosure = Some((open, Rc::new(handler)));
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

impl RenderOnce for GSidebarRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let selected = self.selected;
        let lit = self.preview.is_some();
        let pressed = self.preview == Some(GPointer::Pressed);
        let (hovered, on_hover) = motion::use_hover(self.id.clone(), window, cx);
        let ground = if selected && pressed {
            crate::relief::over(colors.selected_fill, colors.press)
        } else if pressed {
            colors.press
        } else {
            alpha(colors.row_hover, 0.0)
        };
        let hover_on = !selected && !pressed && (lit || hovered);
        let foreground = if selected {
            colors.text_primary
        } else {
            colors.text_secondary
        };
        let follows = self.preview.is_none();
        let press = colors.press;
        let tall = self.subtitle.is_some();
        let room = if self.in_tree && self.disclosure.is_none() {
            14.
        } else {
            0.
        };
        div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .gap(px(10.))
            .w_full()
            .when(tall, |row| row.py(px(7.)))
            .when(!tall, |row| row.h(px(SIDEBAR_ROW_HEIGHT)))
            .pl(px(10. + self.indent + room))
            .pr(px(10.))
            .rounded(px(radius::ROW))
            .bg(ground)
            .role(Role::Tab)
            .aria_label(self.title.clone())
            .aria_selected(selected)
            .when(follows, |this| {
                this.cursor(CursorStyle::PointingHand)
                    .focusable()
                    .tab_stop(true)
                    .on_hover(on_hover)
                    .active(move |style| style.bg(press))
                    .when_some(self.on_click, |this, handler| {
                        this.on_click(move |event, window, cx| handler(event, window, cx))
                    })
            })
            .child(motion::fading_layer(
                "g-row-hover",
                hover_on,
                colors.row_hover,
                px(radius::ROW),
            ))
            .when(selected && !pressed, |this| {
                this.child(crate::glass::selection_layer(px(radius::ROW)))
            })
            .when_some(self.disclosure, |row, (open, toggle)| {
                row.child(
                    div()
                        .id("g-row-caret")
                        .role(Role::Button)
                        .aria_expanded(open)
                        .flex_none()
                        .size(px(16.))
                        .ml(px(-6.))
                        .mr(px(-6.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius::SM))
                        .cursor_pointer()
                        .hover(move |style| style.bg(press))
                        .on_click(move |event, window, cx| {
                            cx.stop_propagation();
                            toggle(event, window, cx);
                        })
                        .child(icon(
                            if open { "caret-down" } else { "caret-right" },
                            px(11.),
                            colors.text_secondary,
                        )),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(20.))
                    .child(self.leading.unwrap_or_else(|| {
                        icon(
                            self.icon,
                            px(16.),
                            self.icon_color.unwrap_or(if selected {
                                colors.accent
                            } else {
                                colors.text_discret
                            }),
                        )
                        .into_any_element()
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .g_text(text::BODY)
                            .when(selected, |this| {
                                this.font_weight(gpui::FontWeight::SEMIBOLD)
                            })
                            .text_color(foreground)
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(gpui::Text::new_inaccessible(self.title)),
                    )
                    .children(self.subtitle.map(|subtitle| {
                        div()
                            .g_text(text::CAPTION)
                            .text_color(colors.text_secondary)
                            .truncate()
                            .child(subtitle)
                    })),
            )
            .when_some(self.detail, |this, detail| {
                this.child(
                    div()
                        .g_text(text::CALLOUT)
                        .text_color(if selected {
                            colors.text_secondary
                        } else {
                            colors.text_discret
                        })
                        .child(detail),
                )
            })
            .children(self.trailing)
            .when(self.warns, |this| {
                this.child(div().size(px(6.)).rounded_full().bg(colors.warning))
            })
    }
}
