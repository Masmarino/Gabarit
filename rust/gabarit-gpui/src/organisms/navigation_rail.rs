use std::rc::Rc;

use gpui::{
    AnyElement, App, AppContext as _, Background, BoxShadow, ClickEvent, Div, ElementId,
    FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, Role, SharedString, Stateful, Styled,
    Window, div, prelude::FluentBuilder as _, prelude::*, px,
};

use crate::button::ClickHandler;
use crate::hover::GHover as _;
use crate::icon;
use crate::keyboard::{self, GReachable as _};
use crate::theme::{ActiveTheme, alpha};
use crate::tokens::radius;
use crate::tooltip::GTooltip;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Button,
    Tab(bool),
    Switch(bool),
}

#[derive(IntoElement)]
pub struct GRailButton {
    id: ElementId,
    icon: &'static str,
    label: SharedString,
    hint: Option<SharedString>,
    kind: Kind,
    pip: bool,
    large: bool,
    click: Option<ClickHandler>,
}

impl GRailButton {
    fn of(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
        kind: Kind,
    ) -> Self {
        GRailButton {
            id: id.into(),
            icon,
            label: label.into(),
            hint: None,
            kind,
            pip: false,
            large: false,
            click: None,
        }
    }

    pub fn new(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
    ) -> Self {
        let mut button = Self::of(id, icon, label, Kind::Button);
        button.large = true;
        button
    }

    pub fn tab(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
        selected: bool,
    ) -> Self {
        Self::of(id, icon, label, Kind::Tab(selected))
    }

    pub fn switch(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
        on: bool,
    ) -> Self {
        Self::of(id, icon, label, Kind::Switch(on))
    }

    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn pip(mut self, pip: bool) -> Self {
        self.pip = pip;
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

impl RenderOnce for GRailButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let bars = cx.theme().bars;
        let accent = cx.theme().colors.accent;
        let lit = matches!(self.kind, Kind::Tab(true) | Kind::Switch(true));
        let button = div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .aria_label(self.label)
            .reachable(cx)
            .active(move |style| style.bg(bars.selected))
            .when_some(self.hint, |button, hint| {
                button
                    .aria_description(hint.clone())
                    .tooltip(move |_, cx| cx.new(|_| GTooltip::new(hint.clone())).into())
            })
            .when_some(self.click, |button, click| {
                button.on_click(move |event, window, cx| click(event, window, cx))
            })
            .map(|button| match self.kind {
                Kind::Button => button.role(gpui::Role::Button),
                Kind::Tab(selected) => button.role(gpui::Role::Tab).aria_selected(selected),
                Kind::Switch(on) => button.role(gpui::Role::Switch).aria_toggled(if on {
                    gpui::Toggled::True
                } else {
                    gpui::Toggled::False
                }),
            });
        if self.large {
            return button
                .flex_none()
                .size(px(44.))
                .rounded(px(radius::MD))
                .hover_veil_of(bars.hover)
                .child(icon(self.icon, px(18.), bars.text_secondary));
        }
        button
            .flex_1()
            .h(px(32.))
            .rounded(px(radius::SM))
            .bg(if lit {
                bars.selected
            } else {
                alpha(bars.hover, 0.)
            })
            .when(!lit, |button| button.hover_veil_of(bars.hover))
            .child(icon(
                self.icon,
                px(15.),
                if lit { accent } else { bars.text_discret },
            ))
            .when(self.pip, |button| {
                button.child(
                    div()
                        .absolute()
                        .top(px(5.))
                        .right(px(7.))
                        .size(px(6.))
                        .rounded_full()
                        .bg(accent),
                )
            })
    }
}

#[derive(IntoElement)]
pub struct GRailSearch {
    id: ElementId,
    label: SharedString,
    shortcut: SharedString,
    keys: SharedString,
    hint: SharedString,
    click: Option<ClickHandler>,
}

impl GRailSearch {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        shortcut: impl Into<SharedString>,
        keys: impl Into<SharedString>,
    ) -> Self {
        let (label, shortcut) = (label.into(), shortcut.into());
        GRailSearch {
            id: id.into(),
            hint: format!("{label} ({shortcut})").into(),
            label,
            shortcut,
            keys: keys.into(),
            click: None,
        }
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GRailSearch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let bars = cx.theme().bars;
        let hint = self.hint;
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(3.))
            .h(px(48.))
            .rounded(px(radius::SM))
            .text_color(bars.text_secondary)
            .cursor_pointer()
            .hover(move |style| style.bg(bars.hover).text_color(bars.text))
            .active(move |style| style.bg(bars.selected))
            .role(gpui::Role::Button)
            .aria_label(self.label)
            .aria_keyshortcuts(self.keys)
            .reachable(cx)
            .tooltip(move |_, cx| cx.new(|_| GTooltip::new(hint.clone())).into())
            .when_some(self.click, |button, click| {
                button.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(icon("magnifying-glass", px(15.), bars.text_secondary))
            .child(
                div()
                    .text_size(px(10.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.shortcut),
            )
    }
}

#[derive(IntoElement)]
pub struct GNavigationRail {
    width: f32,
    top: f32,
    scrolls: bool,
    brand: Option<AnyElement>,
    children: Vec<AnyElement>,
    bottom: Vec<AnyElement>,
}

impl GNavigationRail {
    pub fn new(width: f32, top: f32) -> Self {
        GNavigationRail {
            width,
            top,
            scrolls: false,
            brand: None,
            children: Vec::new(),
            bottom: Vec::new(),
        }
    }

    pub fn scrolls(mut self, scrolls: bool) -> Self {
        self.scrolls = scrolls;
        self
    }

    pub fn brand(mut self, brand: impl IntoElement) -> Self {
        self.brand = Some(brand.into_any_element());
        self
    }

    pub fn bottom(mut self, element: impl IntoElement) -> Self {
        self.bottom.push(element.into_any_element());
        self
    }
}

impl ParentElement for GNavigationRail {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GNavigationRail {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id("g-rail")
            .flex()
            .flex_col()
            .flex_none()
            .justify_between()
            .w(px(self.width))
            .h_full()
            .px(px(8.))
            .child(
                div()
                    .id("g-rail-pages")
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .pt(px(self.top))
                    .when(self.scrolls, |pages| {
                        pages
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .restrict_scroll_to_axis()
                    })
                    .children(
                        self.brand
                            .map(|brand| div().flex().justify_center().pb(px(12.)).child(brand)),
                    )
                    .children(self.children),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .gap(px(4.))
                    .pb(px(12.))
                    .children(self.bottom),
            )
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GPillColors {
    pub ground: Background,
    pub edge: Hsla,
    pub shade: Hsla,
    pub ink: Hsla,
}

pub fn rail_pill(
    id: impl Into<ElementId>,
    symbol: &'static str,
    label: impl Into<SharedString>,
    colors: GPillColors,
    cx: &App,
) -> Stateful<Div> {
    let label = label.into();
    let ring = keyboard::focus_ring(cx);
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label.clone())
        .flex()
        .items_center()
        .justify_center()
        .gap(px(4.))
        .h(px(26.))
        .px(px(11.))
        .rounded_full()
        .bg(colors.ground)
        .border_1()
        .border_color(colors.edge)
        .shadow(vec![
            BoxShadow::new(px(0.), px(2.), colors.shade).blur_radius(px(6.)),
        ])
        .reachable_with(ring)
        .cursor_pointer()
        .hover_dim()
        .active(|style| style.opacity(0.8))
        .child(icon(symbol, px(11.), colors.ink))
        .child(
            div()
                .text_size(px(11.))
                .font_weight(FontWeight::BOLD)
                .text_color(colors.ink)
                .child(label),
        )
}
