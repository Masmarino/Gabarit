use std::rc::Rc;

use gpui::{
    AccessibleAction, App, CursorStyle, ElementId, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::atoms::switch::ChangeHandler;
use crate::button::metrics;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{opacity, radius, text};

#[derive(IntoElement)]
pub struct GStepper {
    id: ElementId,
    title: SharedString,
    value: i64,
    min: i64,
    max: i64,
    on_change: Option<ChangeHandler<i64>>,
}

impl GStepper {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        value: i64,
        min: i64,
        max: i64,
    ) -> Self {
        GStepper {
            id: id.into(),
            title: title.into(),
            value,
            min,
            max,
            on_change: None,
        }
    }

    pub fn on_change(mut self, handler: impl Fn(&i64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |value, window, cx| {
            handler(&value, window, cx)
        }));
        self
    }
}

impl RenderOnce for GStepper {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let (value, min, max) = (self.value, self.min, self.max);
        let shape = px(radius::PILL);
        let step = |id: &'static str,
                    symbol: &'static str,
                    delta: i64,
                    enabled: bool,
                    handler: Option<ChangeHandler<i64>>| {
            let press = colors.press;
            let hover = colors.hover;
            div()
                .id(id)
                .flex()
                .items_center()
                .justify_center()
                .relative()
                .w(px(metrics::COMPACT + 8.))
                .h_full()
                .rounded(shape)
                .aria_label(if delta > 0 { "Increase" } else { "Decrease" })
                .role(Role::Button)
                .when(!enabled, |this| this.opacity(opacity::DISABLED))
                .when(enabled, |this| {
                    this.cursor(CursorStyle::PointingHand)
                        .hover(move |style| style.bg(hover))
                        .active(move |style| style.bg(press))
                        .when_some(handler, |this, handler| {
                            this.on_click(move |_, window, cx| {
                                handler((value + delta).clamp(min, max), window, cx)
                            })
                        })
                })
                .child(icon(symbol, px(12.), colors.ink))
        };
        let hairline = || {
            div()
                .relative()
                .w(px(1.))
                .h(px(14.))
                .bg(alpha(colors.ink, 0.14))
        };
        let increment = self.on_change.clone();
        let decrement = self.on_change.clone();
        let field = crate::glass::glass_on(div(), crate::glass::GMaterial::liquid(), shape, cx)
            .id("g-stepper-field")
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .h(px(metrics::COMPACT))
            .text_color(colors.ink)
            .child(step(
                "minus",
                "minus",
                -1,
                value > min,
                self.on_change.clone(),
            ))
            .child(hairline())
            .child(
                div()
                    .relative()
                    .min_w(px(40.))
                    .text_center()
                    .g_text(text::BODY)
                    .text_color(colors.ink)
                    .child(value.to_string()),
            )
            .child(hairline())
            .child(step("plus", "plus", 1, value < max, self.on_change.clone()));
        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(12.))
            .w_full()
            .role(Role::SpinButton)
            .aria_label(self.title.clone())
            .aria_numeric_value(value as f64)
            .aria_min_numeric_value(min as f64)
            .aria_max_numeric_value(max as f64)
            .when_some(increment, |this, handler| {
                this.on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                    handler((value + 1).min(max), window, cx)
                })
            })
            .when_some(decrement, |this, handler| {
                this.on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                    handler((value - 1).max(min), window, cx)
                })
            })
            .child(
                div()
                    .flex_1()
                    .g_text(text::BODY)
                    .text_color(colors.text_primary)
                    .child(self.title),
            )
            .child(field)
    }
}
