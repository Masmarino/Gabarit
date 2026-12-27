use std::rc::Rc;

use gpui::{
    App, ClickEvent, CursorStyle, ElementId, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::badge::badge_text;
use crate::button::ClickHandler;
use crate::glass::{GMaterial, glass_layer};
use crate::motion::{self, GMotion, GMotionExt};
use crate::relief::GPointer;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

#[derive(IntoElement)]
pub struct GRailItem {
    id: ElementId,
    title: SharedString,
    icon: &'static str,
    current: bool,
    badge: usize,
    preview: Option<GPointer>,
    on_click: Option<ClickHandler>,
}

impl GRailItem {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        icon: &'static str,
        current: bool,
    ) -> Self {
        GRailItem {
            id: id.into(),
            title: title.into(),
            icon,
            current,
            badge: 0,
            preview: None,
            on_click: None,
        }
    }

    pub fn badge(mut self, count: usize) -> Self {
        self.badge = count;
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

impl RenderOnce for GRailItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (hovered, on_hover) = motion::use_hover(self.id.clone(), window, cx);
        let theme = cx.theme();
        let (frame, accent) = (theme.bars, theme.colors.accent);
        let lit = self.preview.is_some();
        let pressed = self.preview == Some(GPointer::Pressed);
        let foreground = if self.current || lit {
            frame.text
        } else {
            frame.text_secondary
        };
        let icon_color = if self.current { accent } else { foreground };
        let on_accent = theme.on_accent().unwrap_or(theme.colors.on_primary);
        let follows = self.preview.is_none();
        let hover_on = !self.current && (lit || (follows && hovered));
        let (selected, hover_text) = (frame.selected, frame.text);
        let current = self.current;
        let label = if self.badge > 0 {
            format!("{}, {}", self.title, badge_text(self.badge))
        } else {
            self.title.to_string()
        };
        div()
            .id(self.id)
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(3.))
            .w_full()
            .min_h(px(52.))
            .rounded(px(radius::ROW))
            .text_color(foreground)
            .role(Role::Tab)
            .aria_label(label)
            .aria_selected(self.current)
            .when(follows, |this| {
                this.cursor(CursorStyle::PointingHand)
                    .focusable()
                    .tab_stop(true)
                    .on_hover(on_hover)
                    .hover(move |style| {
                        if current {
                            style
                        } else {
                            style.text_color(hover_text)
                        }
                    })
                    .active(move |style| style.bg(selected))
                    .when_some(self.on_click, |this, handler| {
                        this.on_click(move |event, window, cx| handler(event, window, cx))
                    })
            })
            .when(self.current, |this| {
                this.child(glass_layer(GMaterial::liquid(), px(radius::ROW)))
            })
            .child(motion::fading_layer(
                "g-rail-hover",
                hover_on,
                frame.hover,
                px(radius::ROW),
            ))
            .child(motion::fading_layer(
                "g-rail-selected",
                pressed,
                frame.selected,
                px(radius::ROW),
            ))
            .child(
                div()
                    .relative()
                    .h(px(22.))
                    .flex()
                    .items_center()
                    .child(icon(self.icon, px(20.), icon_color))
                    .when(self.badge > 0, |this| {
                        this.child(
                            div().absolute().top(px(-6.)).left(px(14.)).child(
                                div()
                                    .px(px(4.))
                                    .py(px(1.))
                                    .rounded(px(radius::PILL))
                                    .bg(accent)
                                    .text_color(on_accent)
                                    .g_text(text::CAPTION_2)
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .whitespace_nowrap()
                                    .child(badge_text(self.badge))
                                    .g_enter_on_change(
                                        "g-rail-badge",
                                        self.badge as u64,
                                        GMotion::pop(),
                                        window,
                                        cx,
                                    ),
                            ),
                        )
                    }),
            )
            .child(
                div()
                    .g_text(text::CAPTION_2)
                    .font_weight(if self.current && !crate::theme::families_replaced() {
                        gpui::FontWeight::SEMIBOLD
                    } else {
                        gpui::FontWeight::MEDIUM
                    })
                    .whitespace_nowrap()
                    .child(gpui::Text::new_inaccessible(self.title)),
            )
    }
}
