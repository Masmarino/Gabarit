use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement, Pixels, RenderOnce,
    Role, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::glass::{GGlassDensity, GMaterial, panel};
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::motion::{SHARED, spring_to};
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

const HEIGHT: f32 = 32.;
const ICON: f32 = 14.;
const GAP: f32 = 6.;

/// A pill of glass over a list. Compact, it is a disc with only its icon ("back to the last message"); it stretches into
/// the pill and its words when there is something to say ("New messages").
#[derive(IntoElement)]
pub struct GFloatingPill {
    id: SharedString,
    label: SharedString,
    icon: SharedString,
    compact: bool,
    compact_label: Option<SharedString>,
    compact_icon: SharedString,
    click: Option<ClickHandler>,
}

impl GFloatingPill {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        GFloatingPill {
            id: id.into(),
            label: label.into(),
            icon: "arrow-down".into(),
            compact: false,
            compact_label: None,
            compact_icon: "caret-double-down".into(),
            click: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// What the disc does, for assistive technologies: it shows no words.
    pub fn compact_label(mut self, label: impl Into<SharedString>) -> Self {
        self.compact_label = Some(label.into());
        self
    }

    pub fn compact_icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.compact_icon = icon.into();
        self
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GFloatingPill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let compact = self.compact;
        let on_accent = cx.theme().on_accent().unwrap_or(gpui::white());
        let spoken = match &self.compact_label {
            Some(label) if compact => label.clone(),
            _ => self.label.clone(),
        };
        let words_width = window.use_keyed_state(
            ElementId::NamedChild(Arc::new(self.id.clone().into()), "g-pill-words".into()),
            cx,
            |_, _| None::<Pixels>,
        );
        let measured = *words_width.read(cx);
        let words = div()
            .flex()
            .flex_none()
            .overflow_hidden()
            .on_children_prepainted(move |bounds, _, cx| {
                let width = bounds.first().map(|bounds| bounds.size.width);
                if width.is_some() && *words_width.read(cx) != width {
                    words_width.update(cx, |kept, cx| {
                        *kept = width;
                        cx.notify();
                    });
                }
            })
            .child(
                div()
                    .flex_none()
                    .pl(px(GAP))
                    .whitespace_nowrap()
                    .g_text(text::CALLOUT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(on_accent)
                    .child(gpui::Text::new_inaccessible(self.label)),
            );
        let words = match measured {
            Some(width) => spring_to(
                words,
                "g-pill-width",
                SHARED,
                if compact { px(0.) } else { width },
                cx,
                |words, width| words.w(width.max(px(0.))),
            )
            .into_any_element(),
            None => words
                .when(compact, |words| words.w(px(0.)))
                .into_any_element(),
        };
        let face = |name: &str, id: &'static str, ink: Hsla, shown: bool, cx: &mut App| {
            spring_to(
                div().absolute().inset_0().child(icon(name, px(ICON), ink)),
                id,
                SHARED,
                if shown { 1_f32 } else { 0. },
                cx,
                |face, shown| face.opacity(shown.clamp(0., 1.)),
            )
        };
        panel(GMaterial::content(GGlassDensity::Thick), radius::FULL, cx)
            .id(self.id)
            .role(Role::Button)
            .aria_label(spoken)
            .reachable(cx)
            .relative()
            .occlude()
            .flex()
            .items_center()
            .h(px(HEIGHT))
            // The same margin in both faces: the disc is as wide as it is high.
            .px(px((HEIGHT - ICON) / 2.))
            .cursor_pointer()
            .hover_veil(cx)
            .when_some(self.click, |pill, click| {
                pill.on_click(move |event, window, cx| click(event, window, cx))
            })
            // The accent comes over the glass with the words.
            .child(spring_to(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(radius::FULL))
                    .bg(colors.accent),
                "g-pill-ground",
                SHARED,
                if compact { 0_f32 } else { 1. },
                cx,
                |ground, shown| ground.opacity(shown.clamp(0., 1.)),
            ))
            .child(
                div()
                    .relative()
                    .flex_none()
                    .size(px(ICON))
                    .child(face(&self.icon, "g-pill-icon", on_accent, !compact, cx))
                    .child(face(
                        &self.compact_icon,
                        "g-pill-disc",
                        colors.accent_text,
                        compact,
                        cx,
                    )),
            )
            .child(words)
    }
}
