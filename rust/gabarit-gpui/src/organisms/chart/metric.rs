use super::color::{GChartColor, Inks};
use super::plot::GChart;
use crate::assets::icon;
use crate::hover::GHover as _;
use crate::keyboard::GReachable as _;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};
use gpui::{
    App, ClickEvent, CursorStyle, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::*, px,
};
use std::rc::Rc;

type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct GMetricTile {
    id: ElementId,
    icon: &'static str,
    title: SharedString,
    value: SharedString,
    detail: Option<SharedString>,
    color: GChartColor,
    chart: Option<GChart>,
    selected: bool,
    dark: bool,
    click: Option<Click>,
}

impl GMetricTile {
    pub fn new(
        id: impl Into<ElementId>,
        icon: &'static str,
        title: impl Into<SharedString>,
        value: impl Into<SharedString>,
        color: GChartColor,
    ) -> Self {
        GMetricTile {
            id: id.into(),
            icon,
            title: title.into(),
            value: value.into(),
            detail: None,
            color,
            chart: None,
            selected: false,
            dark: false,
            click: None,
        }
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn chart(mut self, chart: GChart) -> Self {
        self.chart = Some(chart);
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_dark(mut self) -> Self {
        self.dark = true;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for GMetricTile {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let inks = Inks::of(self.dark, cx);
        let colors = cx.theme().colors;
        let color = self.color.on_ground(self.dark || cx.theme().is_dark());
        let name = SharedString::from(format!("{} : {}", self.title, self.value));
        let dark = self.dark;
        div()
            .id(self.id)
            .aria_label(name)
            .w_full()
            .min_w_0()
            .px(px(if dark { 10. } else { 12. }))
            .py(px(if dark { 7. } else { 10. }))
            .flex()
            .flex_col()
            .gap(px(if dark { 3. } else { 6. }))
            .rounded(px(radius::GLASS))
            .when(dark, |this| this.bg(crate::theme::white(0.06)))
            .when(self.selected, |this| this.bg(colors.selected_fill))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(icon(self.icon, px(14.), color))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .g_text(if dark { text::CAPTION_2 } else { text::CALLOUT })
                            .text_color(if dark { inks.quiet } else { inks.text })
                            .child(self.title),
                    )
                    .child(
                        div()
                            .flex_none()
                            .g_text(if dark { text::CAPTION } else { text::CALLOUT })
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(inks.text)
                            .child(self.value),
                    ),
            )
            .children(self.chart)
            .children(self.detail.map(|d| {
                div()
                    .truncate()
                    .g_text(text::CAPTION_2)
                    .text_color(inks.quiet)
                    .child(d)
            }))
            .when_some(self.click, |this, click| {
                let this = this
                    .role(Role::Button)
                    .aria_selected(self.selected)
                    .reachable(cx)
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |event, window, cx| click(event, window, cx));
                match (self.selected, dark) {
                    (true, _) => this,
                    (_, true) => this.hover_veil_of(crate::theme::white(0.12)),
                    _ => this.hover_veil(cx),
                }
            })
    }
}
