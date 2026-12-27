use gpui::{
    AnyElement, App, CursorStyle, Div, FontWeight, Hsla, IntoElement, ParentElement, Role,
    Stateful, Styled, Window, div, prelude::*, px,
};

use super::label::{GButton, GButtonVariant};
use super::metrics;
use crate::assets::icon;
use crate::glass::{
    GMaterial, accent_glass, control_glass, hover_edge, hover_light, ink_glass, legible_on_glass,
};
use crate::motion;
use crate::relief::{Live, pressable};
use crate::theme::{ActiveTheme, GTextExt, alpha, black, mix, white};
use crate::tokens::{opacity, radius, text};

const GROUP: &str = "g-button";
const ICON: f32 = 14.;

struct FlatColors {
    ink: Hsla,
    rest: Hsla,
    hover: Hsla,
    pressed: Hsla,
}

impl GButton {
    pub(super) fn draw(self, window: &mut Window, cx: &mut App) -> AnyElement {
        match self.variant {
            GButtonVariant::Primary => self.draw_glass(ink_glass(cx), window, cx),
            GButtonVariant::GlassProminent => self.draw_glass(accent_glass(cx), window, cx),
            GButtonVariant::Secondary => {
                let colors = &cx.theme().colors;
                let ink = if self.destructive {
                    legible_on_glass(colors.error_text, 1., None, cx)
                } else {
                    colors.ink
                };
                self.draw_glass((GMaterial::liquid(), ink), window, cx)
            }
            GButtonVariant::Ghost => {
                let colors = &cx.theme().colors;
                let look = FlatColors {
                    ink: if self.destructive {
                        colors.error_text
                    } else {
                        colors.text_secondary
                    },
                    rest: alpha(colors.hover, 0.0),
                    hover: colors.hover,
                    pressed: colors.press,
                };
                self.draw_flat(look, window, cx)
            }
            GButtonVariant::Danger => {
                let red = cx.theme().colors.error;
                let look = FlatColors {
                    ink: cx.theme().on_error_fill(),
                    rest: red,
                    hover: mix(red, white(1.0), 0.1),
                    pressed: mix(red, black(1.0), 0.18),
                };
                self.draw_flat(look, window, cx)
            }
        }
    }

    fn frame(&self, paddings: (f32, f32), ink: Hsla) -> Stateful<Div> {
        let (height, padding) = if self.compact {
            (metrics::BUTTON, paddings.0)
        } else {
            (metrics::REGULAR, paddings.1)
        };
        div()
            .id(self.id.clone())
            .group(GROUP)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .h(px(height))
            .px(px(padding))
            .rounded(px(radius::PILL))
            .g_text(text::BODY)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ink)
            .whitespace_nowrap()
            .role(Role::Button)
            .aria_label(self.label.clone())
            .when(self.full_width, |this| this.w_full())
            .when(self.disabled, |this| this.opacity(opacity::DISABLED))
    }

    fn clickable(&self, button: Stateful<Div>, cx: &App) -> Stateful<Div> {
        let focus = alpha(cx.theme().colors.accent, 0.8);
        button
            .cursor(CursorStyle::PointingHand)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |style| style.border_2().border_color(focus))
            .when_some(self.on_click.clone(), |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
    }

    fn draw_glass(
        self,
        (material, ink): (GMaterial, Hsla),
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let shape = px(radius::PILL);
        let live = Live::new(GROUP, self.preview, !self.disabled);
        let (held, press) = motion::use_press(self.id.clone(), window, cx);
        let pressed = live.pressed() || (live.follows() && held);
        let no_edge = alpha(cx.theme().colors.ink, 0.);
        let (veil, edge) = match material {
            GMaterial::Tinted { .. } if ink.l > 0.5 => (black(0.1), no_edge),
            GMaterial::Tinted { .. } => (white(0.14), no_edge),
            _ => (hover_light(cx), hover_edge(cx)),
        };
        let hover_veil = div()
            .id("g-button-veil")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .rounded(shape)
            .border_1()
            .border_color(no_edge)
            .when(live.hovered() && !pressed, |this| {
                this.bg(veil).border_color(edge)
            })
            .when(live.follows(), |this| {
                this.group_hover(GROUP, move |style| style.bg(veil).border_color(edge))
            });
        let button = self
            .frame((14., 18.), ink)
            .child(control_glass(
                "g-button-glass",
                material,
                shape,
                pressed,
                cx,
            ))
            .child(hover_veil);
        let button = if live.follows() {
            motion::on_press(self.clickable(button, cx), &press)
        } else {
            button
        };
        button
            .when_some(self.icon, |this, name| {
                this.child(icon(name, px(ICON), ink).relative())
            })
            .child(div().relative().child(self.label))
            .into_any_element()
    }

    fn draw_flat(self, look: FlatColors, window: &mut Window, cx: &mut App) -> AnyElement {
        let live = Live::new(GROUP, self.preview, !self.disabled);
        let (hovered, on_hover) = motion::use_hover(self.id.clone(), window, cx);
        let FlatColors {
            ink,
            rest,
            hover,
            pressed,
        } = look;
        let ground = if live.pressed() {
            pressed
        } else if live.hovered() {
            hover
        } else {
            rest
        };
        let sinks = !cx.theme().reduce_motion;
        let button = self.frame((12., 16.), ink).bg(ground);
        let button = if live.follows() {
            self.clickable(button, cx)
                .on_hover(on_hover)
                .active(move |style| {
                    let style = style.bg(pressed);
                    if sinks { style.top(px(0.5)) } else { style }
                })
        } else {
            button
        };
        let button = if self.variant == GButtonVariant::Danger {
            pressable(button, px(radius::PILL), true, live, cx)
        } else {
            button
        };
        let button = button
            .when(sinks && live.pressed(), |this| this.top(px(0.5)))
            .when_some(self.icon, |this, name| {
                this.child(icon(name, px(ICON), ink))
            })
            .child(div().relative().child(self.label));
        if live.follows() {
            motion::fade_color(
                button,
                "g-button-ground",
                hovered,
                rest,
                hover,
                |button, color| button.bg(color),
            )
            .into_any_element()
        } else {
            button.into_any_element()
        }
    }
}
