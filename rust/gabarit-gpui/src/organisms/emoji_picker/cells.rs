use super::{RADIUS, SECTION};
use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::theme::{ActiveTheme, alpha, black, white};
use crate::tokens::text;
use crate::tooltip::GTooltip;
use crate::zoom::{GScaledText, scaled};
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, StyleRefinement, Styled, Window, div, prelude::*,
};
use std::rc::Rc;

type OnHover = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct GPickerSection {
    title: SharedString,
    count: Option<usize>,
    lead: Option<AnyElement>,
    icon: Option<&'static str>,
    scale: f32,
    style: StyleRefinement,
}

impl GPickerSection {
    pub fn new(title: impl Into<SharedString>, scale: f32) -> Self {
        GPickerSection {
            title: title.into(),
            count: None,
            lead: None,
            icon: None,
            scale,
            style: StyleRefinement::default(),
        }
    }

    pub fn count(mut self, count: Option<usize>) -> Self {
        self.count = count;
        self
    }

    pub fn icon(mut self, icon: Option<&'static str>) -> Self {
        self.icon = icon;
        self
    }

    pub fn lead(mut self, lead: Option<AnyElement>) -> Self {
        self.lead = lead;
        self
    }
}

impl Styled for GPickerSection {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GPickerSection {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = scaled(self.scale);
        let colors = cx.theme().colors;
        let symbol = self.icon.filter(|_| self.lead.is_none());
        let mut line = div()
            .h(k(SECTION))
            .flex()
            .items_center()
            .gap(k(8.))
            .children(self.lead)
            .children(symbol.map(|name| icon(name, k(14.), colors.ink_3)))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .g_text_at(self.scale, text::CALLOUT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.ink_2)
                    .child(self.title),
            )
            .children(self.count.map(|count| {
                div()
                    .g_text_at(self.scale, text::CAPTION)
                    .text_color(colors.ink_3)
                    .child(count.to_string())
            }));
        line.style().refine(&self.style);
        line
    }
}

#[derive(IntoElement)]
pub struct GPickerCell {
    id: ElementId,
    label: SharedString,
    scale: f32,
    radius: f32,
    chosen: bool,
    star: Option<(ElementId, bool, SharedString, ClickHandler)>,
    picture: bool,
    hover: Option<OnHover>,
    click: Option<ClickHandler>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl GPickerCell {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, scale: f32) -> Self {
        GPickerCell {
            id: id.into(),
            label: label.into(),
            scale,
            radius: RADIUS,
            chosen: false,
            star: None,
            picture: false,
            hover: None,
            click: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    pub fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = chosen;
        self
    }

    pub fn starred(
        mut self,
        id: impl Into<ElementId>,
        kept: bool,
        label: impl Into<SharedString>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.picture = true;
        self.star = Some((id.into(), kept, label.into(), Rc::new(click)));
        self
    }

    pub fn on_hover(mut self, hover: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.hover = Some(Rc::new(hover));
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

impl ParentElement for GPickerCell {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for GPickerCell {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GPickerCell {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = scaled(self.scale);
        let colors = cx.theme().colors;
        let (chosen, picture, radius) = (self.chosen, self.picture, self.radius);
        let group = SharedString::from(format!("{}-cell", self.id));
        let mut cell = div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label)
            .aria_selected(chosen)
            .when(chosen, |cell| cell.aria_active_descendant())
            .rounded(k(radius))
            .cursor_pointer()
            .map(|cell| {
                if picture {
                    cell.group(group.clone())
                        .overflow_hidden()
                        .bg(alpha(colors.ink_3, 0.10))
                } else {
                    cell.flex()
                        .items_center()
                        .justify_center()
                        .when(chosen, |cell| cell.bg(colors.selected_fill))
                        .hover_veil_of(colors.row_hover)
                }
            })
            .when_some(self.hover, |cell, hover| {
                cell.on_hover(move |over, window, cx| hover(over, window, cx))
            })
            .when_some(self.click, |cell, click| {
                cell.on_click(move |event, window, cx| click(event, window, cx))
            })
            .children(self.children)
            .children(self.star.map(|(id, kept, label, click)| {
                let said = label.clone();
                div()
                    .id(id)
                    .role(Role::Button)
                    .aria_label(label)
                    .absolute()
                    .top(k(6.))
                    .right(k(6.))
                    .size(k(24.))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(black(0.4))
                    .when(!kept, |star| {
                        star.opacity(0.).group_hover(group, |s| s.opacity(1.))
                    })
                    .tooltip(move |_, cx| cx.new(|_| GTooltip::new(said.clone())).into())
                    .cursor_pointer()
                    .on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        click(event, window, cx);
                    })
                    .child(icon(
                        if kept { "star-fill" } else { "star" },
                        k(13.),
                        if kept {
                            gpui::rgb(0xFFCC00).into()
                        } else {
                            white(1.)
                        },
                    ))
            }))
            .when(picture && chosen, |cell| {
                cell.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(k(radius))
                        .border(k(2.))
                        .border_color(colors.accent),
                )
            });
        cell.style().refine(&self.style);
        cell
    }
}
