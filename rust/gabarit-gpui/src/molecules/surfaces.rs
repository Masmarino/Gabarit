use gpui::{
    AnyElement, App, Div, IntoElement, ParentElement, Pixels, RenderOnce, StyleRefinement, Styled,
    Window, div, prelude::*, px,
};

use crate::glass::{GGlassDensity, GMaterial, glass_on};
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, alpha};
use crate::tokens::radius;

#[derive(IntoElement)]
pub struct GCard {
    base: Div,
    children: Vec<AnyElement>,
}

impl GCard {
    pub fn new(cx: &App) -> Self {
        GCard {
            base: crate::relief::card(px(radius::GLASS), cx),
            children: Vec::new(),
        }
    }

    pub fn edged(mut self, color: impl Into<gpui::Hsla>) -> Self {
        self.base = self.base.border_1().border_color(color.into());
        self
    }
}

impl Styled for GCard {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        self.base.style()
    }
}

impl ParentElement for GCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

impl RenderOnce for GCard {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.base.children(self.children)
    }
}

pub fn card_button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<gpui::SharedString>,
    cx: &App,
) -> gpui::Stateful<Div> {
    crate::relief::card(px(radius::GLASS), cx)
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(label)
        .reachable(cx)
        .cursor_pointer()
        .hover_veil_of(cx.theme().colors.row_hover)
}

pub fn card_row(
    id: impl Into<gpui::ElementId>,
    label: impl Into<gpui::SharedString>,
    chosen: bool,
    cx: &App,
) -> gpui::Stateful<Div> {
    crate::relief::card(px(radius::GLASS), cx)
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(label)
        .reachable(cx)
        .cursor_pointer()
        .hover_ring(cx)
        .when(chosen, |card| {
            card.bg(alpha(cx.theme().colors.accent, 0.16))
        })
}

#[derive(IntoElement)]
pub struct GPane {
    base: Div,
    children: Vec<AnyElement>,
}

impl GPane {
    pub fn new(cx: &App) -> Self {
        GPane {
            base: gpui::div()
                .rounded(px(radius::GLASS))
                .bg(alpha(cx.theme().colors.text_primary, 0.06)),
            children: Vec::new(),
        }
    }
}

impl Styled for GPane {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        self.base.style()
    }
}

impl ParentElement for GPane {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

impl RenderOnce for GPane {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.base.children(self.children)
    }
}

#[derive(IntoElement)]
pub struct GGlass {
    base: Div,
    children: Vec<AnyElement>,
    material: GMaterial,
    radius: Pixels,
}

impl GGlass {
    pub fn new(density: GGlassDensity) -> Self {
        GGlass {
            base: div(),
            children: Vec::new(),
            material: GMaterial::content(density),
            radius: px(radius::GLASS),
        }
    }

    pub fn thin() -> Self {
        Self::new(GGlassDensity::Thin)
    }

    pub fn regular() -> Self {
        Self::new(GGlassDensity::Regular)
    }

    pub fn thick() -> Self {
        Self::new(GGlassDensity::Thick)
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = px(radius);
        self
    }

    pub fn nested(mut self) -> Self {
        self.material = self.material.nested();
        self
    }
}

impl Styled for GGlass {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl ParentElement for GGlass {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

impl RenderOnce for GGlass {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        glass_on(self.base, self.material, self.radius, cx)
            .text_color(cx.theme().colors.ink)
            .children(self.children)
    }
}

#[derive(IntoElement)]
pub struct GLiquidGlass {
    base: Div,
    children: Vec<AnyElement>,
    material: GMaterial,
    radius: Pixels,
}

impl GLiquidGlass {
    pub fn new() -> Self {
        GLiquidGlass {
            base: div(),
            children: Vec::new(),
            material: GMaterial::liquid(),
            radius: px(radius::PILL),
        }
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = px(radius);
        self
    }

    pub fn nested(mut self) -> Self {
        self.material = self.material.nested();
        self
    }
}

impl Default for GLiquidGlass {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for GLiquidGlass {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl ParentElement for GLiquidGlass {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

impl RenderOnce for GLiquidGlass {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        glass_on(self.base, self.material, self.radius, cx)
            .text_color(cx.theme().colors.ink)
            .children(self.children)
    }
}
