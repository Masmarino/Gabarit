use super::GTextInput;
use crate::button::metrics;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{opacity, radius, text};
use gpui::{
    App, CursorStyle, Entity, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, prelude::*, px,
};

#[derive(IntoElement)]
pub struct GFieldFrame {
    input: Entity<GTextInput>,
    bare: bool,
}

impl GFieldFrame {
    pub fn new(input: Entity<GTextInput>) -> Self {
        GFieldFrame { input, bare: false }
    }

    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }
}

impl RenderOnce for GFieldFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let input = self.input.read(cx);
        let focused = input.focus_handle.contains_focused(window, cx);
        let disabled = input.disabled;
        let multi_line = input.multi_line;
        let focus = input.focus_handle.clone();
        if self.bare {
            return div()
                .id("g-field")
                .w_full()
                .min_h(px(metrics::BUTTON - 16.))
                .when(disabled, |this| this.opacity(opacity::DISABLED))
                .child(self.input)
                .into_any_element();
        }
        let shape = px(if multi_line {
            radius::ROW
        } else {
            radius::PILL
        });
        let veil = alpha(colors.ink, 0.04);
        let edge = alpha(colors.ink, 0.34);
        div()
            .id("g-field")
            .group("g-field")
            .relative()
            .flex()
            .items_center()
            .w_full()
            .min_h(px(metrics::BUTTON))
            .px(px(if multi_line { 12. } else { 14. }))
            .py(px(if multi_line { 6. } else { 0. }))
            .rounded(shape)
            .child(crate::glass::glass_layer(
                crate::glass::GMaterial::hollow(),
                shape,
            ))
            // GPUI paints a box's ground under its children: the hover is a layer over the glass.
            .when(!focused && !disabled, |this| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .rounded(shape)
                        .border_1()
                        .border_color(alpha(colors.ink, 0.))
                        .group_hover("g-field", move |style| style.bg(veil).border_color(edge)),
                )
            })
            .when(focused, |this| {
                this.border(px(1.5)).border_color(colors.accent)
            })
            .when(!disabled, |this| this.cursor(CursorStyle::IBeam))
            .on_click(move |_, window, cx| window.focus(&focus, cx))
            .when(disabled, |this| this.opacity(opacity::DISABLED))
            .child(div().relative().flex_1().min_w_0().child(self.input))
            .into_any_element()
    }
}

#[derive(IntoElement)]
pub struct GTextField {
    title: SharedString,
    input: Entity<GTextInput>,
}

impl GTextField {
    pub fn new(title: impl Into<SharedString>, input: Entity<GTextInput>) -> Self {
        GTextField {
            title: title.into(),
            input,
        }
    }
}

impl RenderOnce for GTextField {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        if self.input.read(cx).label.is_empty() {
            let title = self.title.clone();
            self.input.update(cx, |input, _| input.label = title);
        }
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .py(px(2.))
            .w_full()
            .child(
                div()
                    .g_text(text::CAPTION)
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(colors.text_secondary)
                    .child(self.title),
            )
            .child(GFieldFrame::new(self.input))
    }
}
