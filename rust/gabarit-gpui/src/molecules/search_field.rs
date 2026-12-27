use std::rc::Rc;

use gpui::{
    AnyElement, App, Div, ElementId, Entity, Focusable, Hsla, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, Stateful, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::atoms::text_field::{GFieldFrame, GTextInput};
use crate::glass::{GMaterial, control_radius, glass_layer, panel};
use crate::hover::{GHover, GHoverBox};
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt, hsla};
use crate::tokens::{DARK, GTextStyle, text};
use crate::zoom::GScaledText;

type OnClear = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct GSearchField {
    id: SharedString,
    input: Entity<GTextInput>,
    icon: Option<SharedString>,
    tint: Option<Hsla>,
    height: f32,
    scale: f32,
    style: Option<GTextStyle>,
    dark: bool,
    ring: bool,
    still: Option<SharedString>,
    clear: Option<(SharedString, OnClear)>,
    trailing: Vec<AnyElement>,
}

impl GSearchField {
    pub fn new(id: impl Into<SharedString>, input: Entity<GTextInput>) -> Self {
        GSearchField {
            id: id.into(),
            input,
            icon: Some("magnifying-glass".into()),
            tint: None,
            height: 36.,
            scale: 1.,
            style: None,
            dark: false,
            ring: true,
            still: None,
            clear: None,
            trailing: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn no_icon(mut self) -> Self {
        self.icon = None;
        self
    }

    pub fn tint(mut self, tint: Hsla) -> Self {
        self.tint = Some(tint);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    pub fn text_style(mut self, style: GTextStyle) -> Self {
        self.style = Some(style);
        self
    }

    pub fn on_dark(mut self) -> Self {
        self.dark = true;
        self
    }

    pub fn no_ring(mut self) -> Self {
        self.ring = false;
        self
    }

    pub fn still(mut self, prompt: impl Into<SharedString>) -> Self {
        self.still = Some(prompt.into());
        self
    }

    pub fn on_clear(
        mut self,
        label: impl Into<SharedString>,
        clear: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.clear = Some((label.into(), Rc::new(clear)));
        self
    }
}

impl ParentElement for GSearchField {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.trailing.extend(elements);
    }
}

impl RenderOnce for GSearchField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = if self.dark {
            DARK.map(hsla)
        } else {
            cx.theme().colors
        };
        let k = |length: f32| px(length * self.scale);
        let radius = if self.dark {
            k(self.height / 2.)
        } else {
            control_radius(k(self.height / 2.))
        };
        let icon_size = match self.height {
            h if h >= 40. => 16.,
            h if h >= 32. => 14.,
            h if h >= 28. => 12.,
            _ => 10.,
        };
        let written = self.input.read(cx).text().to_owned();
        let focused = self.input.focus_handle(cx).contains_focused(window, cx);
        let field = match self.still {
            None => GFieldFrame::new(self.input.clone())
                .bare()
                .into_any_element(),
            Some(prompt) => {
                let empty = written.is_empty();
                div()
                    .w_full()
                    .text_color(if empty { colors.ink_3 } else { colors.ink })
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .child(if empty {
                        prompt
                    } else {
                        written.clone().into()
                    })
                    .into_any_element()
            }
        };
        let input = self.input.clone();
        div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .gap(k(if self.height >= 40. { 10. } else { 8. }))
            .w_full()
            .h(k(self.height))
            .px(k(if self.height >= 32. { 14. } else { 10. }))
            .rounded(radius)
            .map(|this| {
                if self.dark {
                    let edge = colors.text_discret;
                    this.bg(colors.surface)
                        .border_1()
                        .border_color(colors.hairline)
                        .text_color(colors.text_primary)
                        .bordered_field(&self.input, edge, cx)
                } else {
                    this.child(glass_layer(GMaterial::hollow(), radius))
                        .hovered_box(radius, cx)
                        .focuses(&self.input, cx)
                        .when(focused && self.ring, |this| {
                            this.border(px(1.5)).border_color(colors.accent)
                        })
                }
            })
            .children(
                self.icon
                    .map(|name| icon(&name, k(icon_size), self.tint.unwrap_or(colors.ink_3))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .map(|this| match self.style {
                        Some(style) if self.scale == 1. => this.g_text(style),
                        Some(style) => this.g_text_at(self.scale, style),
                        None if self.scale != 1. => this.g_text_at(self.scale, text::CALLOUT),
                        None => this,
                    })
                    .child(field),
            )
            .when_some(
                self.clear.filter(|_| !written.is_empty()),
                |this, (label, clear)| {
                    this.child(
                        div()
                            .id("g-search-clear")
                            .role(Role::Button)
                            .aria_label(label)
                            .reachable(cx)
                            .cursor_pointer()
                            .hover_dim()
                            .on_click(move |_, window, cx| {
                                input.update(cx, |input, cx| input.set_text("", cx));
                                clear(window, cx);
                            })
                            .child(icon("x-circle", k(icon_size + 1.), colors.ink_3)),
                    )
                },
            )
            .children(self.trailing)
    }
}

pub fn search_bar(
    id: impl Into<ElementId>,
    input: &Entity<GTextInput>,
    height: f32,
    active: bool,
    cx: &App,
) -> Stateful<Div> {
    let radius = height / 2.;
    panel(GMaterial::liquid(), radius, cx)
        .id(id)
        .h(px(height))
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(12.))
        .hovered_box(px(radius), cx)
        .focuses(input, cx)
        .when(active, |bar| {
            bar.border_1().border_color(cx.theme().colors.accent)
        })
}
