use std::rc::Rc;

use gpui::{
    AnyElement, App, Background, ClickEvent, Div, ElementId, FontWeight, Hsla, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StyleRefinement, Styled, Window, div,
    linear_color_stop, linear_gradient, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::corners;
use crate::glass::{self, GGlassDensity, GMaterial};
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GLitCard {
    radius: f32,
    color: Hsla,
    edge: f32,
    light: (f32, f32, f32),
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl GLitCard {
    pub fn new(radius: f32, color: impl Into<Hsla>) -> Self {
        GLitCard {
            radius,
            color: color.into(),
            edge: 0.5,
            light: (240., 0.14, 0.55),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn edge(mut self, edge: f32) -> Self {
        self.edge = edge;
        self
    }

    pub fn light(mut self, angle: f32, strength: f32, end: f32) -> Self {
        self.light = (angle, strength, end);
        self
    }
}

impl ParentElement for GLitCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for GLitCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GLitCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (angle, strength, end) = self.light;
        let mut card = glass::panel(GMaterial::content(GGlassDensity::Thick), self.radius, cx)
            .w_full()
            .flex()
            .items_center()
            .border_1()
            .border_color(alpha(self.color, self.edge));
        card.style().refine(&self.style);
        card.child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .rounded(px(corners::inside(self.radius, 1.)))
                .bg(linear_gradient(
                    angle,
                    linear_color_stop(alpha(self.color, strength), 0.),
                    linear_color_stop(alpha(self.color, 0.), end),
                )),
        )
        .children(self.children)
    }
}

pub fn plan_tag(words: impl Into<SharedString>, ground: impl Into<Background>, ink: Hsla) -> Div {
    div()
        .px(px(7.))
        .py(px(1.))
        .rounded_full()
        .bg(ground.into())
        .g_text(text::CAPTION_2)
        .font_weight(FontWeight::BOLD)
        .text_color(ink)
        .child(words.into())
}

#[derive(IntoElement)]
pub struct GPlanCard {
    id: ElementId,
    name: SharedString,
    price: SharedString,
    period: SharedString,
    chosen: bool,
    colors: Option<(Hsla, Hsla)>,
    tag: Option<AnyElement>,
    click: Option<ClickHandler>,
}

impl GPlanCard {
    pub fn new(
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        price: impl Into<SharedString>,
        period: impl Into<SharedString>,
        chosen: bool,
    ) -> Self {
        GPlanCard {
            id: id.into(),
            name: name.into(),
            price: price.into(),
            period: period.into(),
            chosen,
            colors: None,
            tag: None,
            click: None,
        }
    }

    pub fn colors(mut self, edge: impl Into<Hsla>, tick: impl Into<Hsla>) -> Self {
        self.colors = Some((edge.into(), tick.into()));
        self
    }

    pub fn tag(mut self, tag: Option<impl IntoElement>) -> Self {
        self.tag = tag.map(IntoElement::into_any_element);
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

impl RenderOnce for GPlanCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let chosen = self.chosen;
        let (edge, tick) = self.colors.unwrap_or((colors.accent, colors.accent));
        glass::panel(GMaterial::content(GGlassDensity::Regular), 16., cx)
            .id(self.id)
            .role(Role::RadioButton)
            .aria_label(SharedString::from(format!(
                "{}, {}, {}",
                self.name, self.price, self.period
            )))
            .aria_selected(chosen)
            .reachable(cx)
            .flex_1()
            .flex_basis(px(0.))
            .min_w_0()
            .min_h(px(118.))
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .border(px(if chosen { 1.5 } else { 1. }))
            .border_color(if chosen { edge } else { colors.hairline })
            .cursor_pointer()
            .hover_ring(cx)
            .when_some(self.click, |card, click| {
                card.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .g_text(text::HEADLINE)
                            .text_color(colors.text_primary)
                            .child(self.name),
                    )
                    .child(icon(
                        if chosen {
                            "check-circle-fill"
                        } else {
                            "circle"
                        },
                        px(18.),
                        if chosen { tick } else { colors.text_discret },
                    )),
            )
            .child(
                div()
                    .g_text(text::TITLE_2)
                    .font_weight(FontWeight::BOLD)
                    .text_color(colors.text_primary)
                    .child(self.price),
            )
            .child(
                div()
                    .g_text(text::FOOTNOTE)
                    .text_color(colors.text_secondary)
                    .child(self.period),
            )
            .children(self.tag.map(|tag| div().flex().child(tag)))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GPathState {
    Ahead,
    Reached,
    Here,
}

#[derive(IntoElement)]
pub struct GPathStep {
    title: SharedString,
    detail: SharedString,
    state: GPathState,
    rail: (Option<bool>, Option<bool>),
    fill: Background,
    color: Hsla,
    ground: Hsla,
    drawing: AnyElement,
    tag: Option<AnyElement>,
}

impl GPathStep {
    pub fn new(
        title: impl Into<SharedString>,
        detail: impl Into<SharedString>,
        state: GPathState,
        (fill, color, ground): (impl Into<Background>, Hsla, Hsla),
        drawing: impl IntoElement,
    ) -> Self {
        GPathStep {
            title: title.into(),
            detail: detail.into(),
            state,
            rail: (None, None),
            fill: fill.into(),
            color,
            ground,
            drawing: drawing.into_any_element(),
            tag: None,
        }
    }

    pub fn rail(mut self, above: Option<bool>, below: Option<bool>) -> Self {
        self.rail = (above, below);
        self
    }

    pub fn tag(mut self, tag: Option<impl IntoElement>) -> Self {
        self.tag = tag.map(IntoElement::into_any_element);
        self
    }
}

impl RenderOnce for GPathStep {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let here = self.state == GPathState::Here;
        let reached = self.state != GPathState::Ahead;
        let fill = self.fill;
        let rail = |reached: Option<bool>| {
            let rail = div().w(px(3.)).flex_1();
            match reached {
                None => rail,
                Some(true) => rail.bg(fill),
                Some(false) => rail.bg(colors.track),
            }
        };
        div()
            .flex()
            .items_center()
            .gap(px(14.))
            .w_full()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .w(px(44.))
                    .h(px(56.))
                    .flex_none()
                    .child(rail(self.rail.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(32.))
                            .rounded_full()
                            .border_2()
                            .border_color(match self.state {
                                GPathState::Here => self.color,
                                GPathState::Reached => alpha(self.color, 0.6),
                                GPathState::Ahead => colors.hairline,
                            })
                            .bg(if reached { self.ground } else { colors.surface })
                            .child(self.drawing),
                    )
                    .child(rail(self.rail.1)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .flex_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .g_text(text::BODY)
                                    .when(here, |title| title.font_weight(FontWeight::SEMIBOLD))
                                    .text_color(if reached {
                                        colors.text_primary
                                    } else {
                                        colors.text_secondary
                                    })
                                    .child(self.title),
                            )
                            .children(self.tag),
                    )
                    .child(
                        div()
                            .g_text(text::CAPTION)
                            .text_color(colors.text_secondary)
                            .child(self.detail),
                    ),
            )
            .when(reached, |step| {
                step.child(icon("seal-check-fill", px(16.), colors.success))
            })
    }
}
