use super::FOOT;
use crate::assets::icon;
use crate::theme::ActiveTheme;
use crate::tokens::text;
use crate::zoom::{GScaledText, scaled};
use gpui::{
    AnyElement, App, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div,
};

enum Foot {
    Shown(Option<AnyElement>, SharedString, SharedString),
    Hint(SharedString),
    Refusal(SharedString),
}

#[derive(IntoElement)]
pub struct GPickerFoot {
    foot: Foot,
    aside: Option<SharedString>,
    scale: f32,
}

impl GPickerFoot {
    fn of(foot: Foot, scale: f32) -> Self {
        GPickerFoot {
            foot,
            aside: None,
            scale,
        }
    }

    pub fn shown(
        picture: Option<AnyElement>,
        name: impl Into<SharedString>,
        from: impl Into<SharedString>,
        scale: f32,
    ) -> Self {
        GPickerFoot::of(Foot::Shown(picture, name.into(), from.into()), scale)
    }

    pub fn hint(hint: impl Into<SharedString>, scale: f32) -> Self {
        GPickerFoot::of(Foot::Hint(hint.into()), scale)
    }

    pub fn refusal(refusal: impl Into<SharedString>, scale: f32) -> Self {
        GPickerFoot::of(Foot::Refusal(refusal.into()), scale)
    }

    pub fn aside(mut self, aside: Option<impl Into<SharedString>>) -> Self {
        self.aside = aside.map(Into::into);
        self
    }
}

impl RenderOnce for GPickerFoot {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = scaled(self.scale);
        let colors = cx.theme().colors;
        let line = |style, ink: Hsla| {
            div()
                .truncate()
                .g_text_at(self.scale, style)
                .text_color(ink)
        };
        let foot = div()
            .flex_none()
            .h(k(FOOT))
            .flex()
            .items_center()
            .gap(k(10.))
            .px(k(14.));
        match self.foot {
            Foot::Shown(picture, name, from) => foot.children(picture).child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        line(text::BODY, colors.ink)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(name),
                    )
                    .child(line(text::CALLOUT, colors.ink_3).child(from)),
            ),
            Foot::Hint(hint) => foot.child(icon("keyboard", k(16.), colors.ink_3)).child(
                line(text::CALLOUT, colors.ink_3)
                    .flex_1()
                    .min_w_0()
                    .child(hint),
            ),
            Foot::Refusal(refusal) => foot.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .line_clamp(2)
                    .g_text_at(self.scale, text::CALLOUT)
                    .text_color(colors.error_text)
                    .child(refusal),
            ),
        }
        .children(self.aside.map(|aside| {
            div()
                .flex_none()
                .g_text_at(self.scale, text::CAPTION)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors.ink_2)
                .child(aside)
        }))
    }
}
