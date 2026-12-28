use gpui::{
    AnyElement, App, CursorStyle, ElementId, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, WindowControlArea, div, prelude::*, px,
};

use crate::assets::icon;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt};
use crate::title_bar::{draws_window_buttons, window_button_click, window_drag};
use crate::tokens::{radius, text};

pub const HEADER_HEIGHT: f32 = 52.;

#[derive(IntoElement)]
pub struct GWindowHeader {
    title: SharedString,
    subtitle: Option<SharedString>,
    icon: Option<&'static str>,
    leading: f32,
    trailing: Vec<AnyElement>,
    radius: f32,
    top_radius: f32,
    window_controls: bool,
    window_buttons: bool,
}

impl GWindowHeader {
    pub fn new(title: impl Into<SharedString>) -> Self {
        GWindowHeader {
            title: title.into(),
            subtitle: None,
            icon: None,
            leading: 16.,
            trailing: Vec::new(),
            radius: 0.,
            top_radius: 0.,
            window_controls: false,
            window_buttons: true,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon = Some(name);
        self
    }

    pub fn leading(mut self, margin: f32) -> Self {
        self.leading = margin;
        self
    }

    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing.push(element.into_any_element());
        self
    }

    pub fn window_title_bar(mut self) -> Self {
        self.window_controls = true;
        self
    }

    pub fn without_window_buttons(mut self) -> Self {
        self.window_buttons = false;
        self
    }

    // GPUI clips a child to a rectangle only: the band rounds itself.
    pub fn rounded(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    pub fn window_corners(mut self, radius: f32) -> Self {
        self.top_radius = radius;
        self
    }
}

impl RenderOnce for GWindowHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let frame = cx.theme().bars;
        let buttons = self.window_controls && self.window_buttons && draws_window_buttons(window);
        let drag = self.window_controls;
        let header = div()
            .id("g-window-header")
            .role(Role::Banner)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .w_full()
            .h(px(HEADER_HEIGHT))
            .pl(px(self.leading))
            .pr(px(14.))
            .rounded(px(self.radius))
            .when(self.top_radius > 0., |this| {
                this.rounded_t(px(self.top_radius))
            })
            .when_some(self.icon, |this, name| {
                this.child(icon(name, px(18.), frame.text))
            })
            .child(
                div()
                    .id("g-window-title")
                    .role(Role::Heading)
                    .aria_label(self.title.clone())
                    .flex()
                    .flex_col()
                    .flex_1()
                    .child(
                        div()
                            .g_text(text::HEADLINE)
                            .text_color(frame.text)
                            .child(gpui::Text::new_inaccessible(self.title)),
                    )
                    .when_some(self.subtitle, |this, subtitle| {
                        this.child(
                            div()
                                .g_text(text::CAPTION)
                                .text_color(frame.text_discret)
                                .child(subtitle),
                        )
                    }),
            )
            // Windows answers the hit test as the caption: a press on what sits here would move the window.
            .when(!self.trailing.is_empty(), |this| {
                if self.window_controls {
                    this.child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(px(10.))
                            .occlude()
                            .children(self.trailing),
                    )
                } else {
                    this.children(self.trailing)
                }
            })
            .when(self.window_controls, |this| {
                this.window_control_area(WindowControlArea::Drag)
            })
            .when(buttons, |this| {
                let button = |id: &'static str,
                              symbol: &'static str,
                              area: WindowControlArea,
                              close: bool| {
                    let hover = if close {
                        cx.theme().colors.error
                    } else {
                        frame.hover
                    };
                    div()
                        .id(id)
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(40.))
                        .h(px(32.))
                        .rounded(px(radius::SM))
                        .role(Role::Button)
                        .aria_label(match area {
                            WindowControlArea::Min => "Minimize",
                            WindowControlArea::Max => "Maximize",
                            _ => "Close",
                        })
                        .hover(move |style| style.bg(hover))
                        // Windows takes the first control area under the pointer, and the header's is laid before its buttons'.
                        .occlude()
                        .cursor(CursorStyle::Arrow)
                        .window_control_area(area)
                        .on_click(move |_, window, _| window_button_click(area, window))
                        .child(icon(symbol, px(14.), frame.text))
                };
                this.child(
                    div()
                        .flex()
                        .gap(px(2.))
                        .ml(px(8.))
                        .child(button(
                            "g-window-min",
                            "window-minimize",
                            WindowControlArea::Min,
                            false,
                        ))
                        .child(button(
                            "g-window-max",
                            "window-maximize",
                            WindowControlArea::Max,
                            false,
                        ))
                        .child(button(
                            "g-window-close",
                            "window-close",
                            WindowControlArea::Close,
                            true,
                        )),
                )
            });
        if drag {
            window_drag(header, "g-window-header-drag", window, cx)
        } else {
            header
        }
    }
}

pub fn window_button(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    symbol: &'static str,
    area: WindowControlArea,
    cx: &App,
) -> gpui::Stateful<gpui::Div> {
    let frame = cx.theme().bars;
    let hover = if matches!(area, WindowControlArea::Close) {
        cx.theme().colors.error
    } else {
        frame.hover
    };
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(44.))
        .h(px(32.))
        .rounded(px(radius::SM))
        .hover_veil_of(hover)
        .window_control_area(area)
        .role(Role::Button)
        .aria_label(name)
        .reachable(cx)
        .cursor_pointer()
        .on_click(move |_, window, _| window_button_click(area, window))
        .child(icon(symbol, px(14.), frame.text))
}
