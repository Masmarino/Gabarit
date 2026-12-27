use gpui::{
    AnyElement, App, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, prelude::*, px,
};

use crate::assets::icon;
use crate::stage;
use crate::theme::black;
use crate::tokens::text;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Size {
    Compact,
    Regular,
    Bar,
}

#[derive(IntoElement)]
pub struct GOverlayPill {
    label: Option<SharedString>,
    icons: Vec<(&'static str, Hsla)>,
    trailing: Option<&'static str>,
    children: Vec<AnyElement>,
    size: Size,
}

impl GOverlayPill {
    pub fn new(label: impl Into<SharedString>) -> Self {
        GOverlayPill {
            label: Some(label.into()),
            icons: Vec::new(),
            trailing: None,
            children: Vec::new(),
            size: Size::Regular,
        }
    }

    pub fn bare() -> Self {
        GOverlayPill {
            label: None,
            ..GOverlayPill::new("")
        }
    }

    pub fn icon(mut self, icon: &'static str, color: impl Into<Hsla>) -> Self {
        self.icons.push((icon, color.into()));
        self
    }

    pub fn trailing(mut self, icon: &'static str) -> Self {
        self.trailing = Some(icon);
        self
    }

    pub fn compact(mut self, compact: bool) -> Self {
        if compact {
            self.size = Size::Compact;
        }
        self
    }

    pub fn bar(mut self) -> Self {
        self.size = Size::Bar;
        self
    }
}

impl ParentElement for GOverlayPill {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GOverlayPill {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let bar = self.size == Size::Bar;
        let symbol = if bar { 15. } else { 12. };
        let ink = if bar { gpui::white() } else { stage::ink() };
        div()
            .flex()
            .items_center()
            .rounded_full()
            .map(|pill| match self.size {
                Size::Compact => pill.gap(px(5.)).px(px(6.)).py(px(2.)).bg(stage::veil(0.75)),
                Size::Regular => pill.gap(px(5.)).px(px(8.)).py(px(4.)).bg(stage::veil(0.75)),
                Size::Bar => pill
                    .gap(px(6.))
                    .h(px(40.))
                    .px(px(if self.label.is_some() { 12. } else { 4. }))
                    .bg(black(0.55)),
            })
            .children(
                self.icons
                    .into_iter()
                    .map(|(name, color)| icon(name, px(symbol), color)),
            )
            .children(self.label.map(|label| {
                stage::one_line(
                    label,
                    match self.size {
                        Size::Compact => text::CAPTION_2,
                        Size::Regular => text::CAPTION,
                        Size::Bar => text::CALLOUT,
                    },
                    ink,
                    true,
                )
            }))
            .children(self.trailing.map(|name| icon(name, px(11.), ink)))
            .children(self.children)
    }
}
