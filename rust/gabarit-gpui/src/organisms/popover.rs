use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, IntoElement, MouseDownEvent, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, prelude::FluentBuilder as _, prelude::*, px,
};

use crate::divider::GDivider;
use crate::glass::{self, GGlassDensity, GMaterial};
use crate::relief;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

type OnOutside = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct GPopover {
    id: ElementId,
    width: f32,
    max_height: Option<f32>,
    title: Option<SharedString>,
    detail: Option<SharedString>,
    header: Option<AnyElement>,
    padding: f32,
    gap: f32,
    opaque: bool,
    outside: Option<OnOutside>,
    children: Vec<AnyElement>,
}

impl GPopover {
    pub fn new(id: impl Into<ElementId>, width: f32) -> Self {
        GPopover {
            id: id.into(),
            width,
            max_height: None,
            title: None,
            detail: None,
            header: None,
            padding: 0.,
            gap: 0.,
            opaque: false,
            outside: None,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height);
        self
    }

    pub fn padding(mut self, padding: f32, gap: f32) -> Self {
        self.padding = padding;
        self.gap = gap;
        self
    }

    pub fn opaque(mut self) -> Self {
        self.opaque = true;
        self
    }

    pub fn on_close(
        mut self,
        close: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.outside = Some(Rc::new(close));
        self
    }
}

impl ParentElement for GPopover {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GPopover {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let panel = if self.opaque {
            relief::card(px(radius::GLASS), cx)
                .bg(colors.background)
                .shadow(relief::floating_shadow())
        } else {
            glass::panel(GMaterial::content(GGlassDensity::Thick), radius::GLASS, cx)
        };
        let titled = self.title.is_some();
        panel
            .id(self.id)
            .occlude()
            .w(px(self.width))
            .flex()
            .flex_col()
            .overflow_hidden()
            .when_some(self.outside, |panel, close| {
                panel.on_mouse_down_out(move |event, window, cx| close(event, window, cx))
            })
            .when(titled, |panel| {
                panel
                    .child(
                        div()
                            .px(px(14.))
                            .pt(px(12.))
                            .pb(px(10.))
                            .flex()
                            .flex_none()
                            .flex_col()
                            .gap(px(if self.header.is_some() { 8. } else { 2. }))
                            .children(self.title.map(|title| {
                                div()
                                    .g_text(text::HEADLINE)
                                    .text_color(colors.text_primary)
                                    .child(title)
                            }))
                            .children(self.detail.map(|detail| {
                                div()
                                    .g_text(text::CAPTION)
                                    .text_color(colors.text_secondary)
                                    .child(detail)
                            }))
                            .children(self.header),
                    )
                    .child(GDivider::horizontal())
            })
            // The glass is a child of its panel, and would leave with what scrolls.
            .child(
                div()
                    .id("g-popover-body")
                    .when_some(self.max_height, |body, height| {
                        body.max_h(px(height))
                            .overflow_y_scroll()
                            .restrict_scroll_to_axis()
                    })
                    .flex()
                    .flex_col()
                    .p(px(self.padding))
                    .gap(px(self.gap))
                    .children(self.children),
            )
    }
}

#[derive(IntoElement)]
pub struct GPopoverRow {
    id: ElementId,
    title: SharedString,
    detail: SharedString,
    label: Option<SharedString>,
    first: bool,
    last: bool,
    trailing: Option<AnyElement>,
    click: Option<Rc<dyn Fn(&gpui::ClickEvent, &mut Window, &mut App)>>,
}

impl GPopoverRow {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        detail: impl Into<SharedString>,
    ) -> Self {
        GPopoverRow {
            id: id.into(),
            title: title.into(),
            detail: detail.into(),
            label: None,
            first: false,
            last: false,
            trailing: None,
            click: None,
        }
    }

    pub fn place(mut self, rank: usize, count: usize) -> Self {
        self.first = rank == 0;
        self.last = rank + 1 == count;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GPopoverRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        use crate::corners::{self, GCorners as _};
        use crate::hover::GHover as _;
        use crate::keyboard::GReachable as _;
        let colors = cx.theme().colors;
        div()
            .id(self.id)
            .role(gpui::Role::ListItem)
            .aria_label(self.label.unwrap_or(self.title.clone()))
            .reachable(cx)
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(14.))
            .py(px(8.))
            .when(!self.first, |row| {
                row.border_t_1().border_color(colors.hairline)
            })
            .when(self.last, |row| {
                row.corners(corners::bottom(corners::inside(radius::GLASS, 1.)))
            })
            .cursor_pointer()
            .hover_veil_of(colors.hover)
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(
                        div()
                            .g_text(text::BODY)
                            .text_color(colors.text_primary)
                            .truncate()
                            .child(self.title),
                    )
                    .child(
                        div()
                            .g_text(text::CAPTION)
                            .text_color(colors.text_discret)
                            .child(self.detail),
                    ),
            )
            .children(self.trailing)
    }
}
