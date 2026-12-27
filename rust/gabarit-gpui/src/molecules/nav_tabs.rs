use super::tab_places::{keep_places, use_tab_places};
use std::rc::Rc;

use gpui::{
    App, CursorStyle, ElementId, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    Styled, Window, div, prelude::*, px,
};

use crate::motion::{self};
use crate::relief::GPointer;
use crate::switch::ChangeHandler;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GNavTabs {
    id: ElementId,
    tabs: Vec<SharedString>,
    selected: usize,
    preview: Option<(usize, GPointer)>,
    on_change: Option<ChangeHandler<usize>>,
    separated: bool,
}

impl GNavTabs {
    pub fn new(
        id: impl Into<ElementId>,
        tabs: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
    ) -> Self {
        GNavTabs {
            id: id.into(),
            tabs: tabs.into_iter().map(Into::into).collect(),
            selected,
            preview: None,
            on_change: None,
            separated: false,
        }
    }

    pub fn separated(mut self) -> Self {
        self.separated = true;
        self
    }

    pub fn preview(mut self, tab: usize, pointer: GPointer) -> Self {
        self.preview = Some((tab, pointer));
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |value, window, cx| {
            handler(&value, window, cx)
        }));
        self
    }
}

impl RenderOnce for GNavTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let places = use_tab_places(&self.id, "g-tab-places", window, cx);
        let count = self.tabs.len();
        let sliding = places.read(cx).get(self.selected).copied();
        let measure = places.clone();
        let sliding_line = sliding.map(|(left, width)| {
            let line = motion::spring_to(
                div().h(px(2.)).bg(colors.accent),
                "g-tab-line-width",
                motion::SNAPPY,
                px(width),
                cx,
                |line, width| line.w(width),
            );
            motion::spring_to(
                div().absolute().bottom(px(-1.)).child(line),
                "g-tab-line-left",
                motion::SNAPPY,
                px(left),
                cx,
                |line, left| line.left(left),
            )
        });
        div()
            .on_children_prepainted(move |bounds, _, cx| {
                keep_places(&measure, &bounds, 0, count, cx)
            })
            .id(self.id)
            .role(Role::TabList)
            .relative()
            .flex()
            .items_end()
            .gap(px(20.))
            .w_full()
            .when(self.separated, |this| {
                this.border_b_1().border_color(colors.hairline)
            })
            .children(self.tabs.into_iter().enumerate().map(|(index, title)| {
                let current = index == self.selected;
                let own_line = current && sliding.is_none();
                let pointer = self
                    .preview
                    .filter(|(tab, _)| *tab == index)
                    .map(|(_, pointer)| pointer);
                let foreground = match pointer {
                    Some(GPointer::Pressed) => colors.text_discret,
                    Some(GPointer::Hover) => colors.text_primary,
                    None if current => colors.text_primary,
                    None => colors.text_secondary,
                };
                let line = if own_line {
                    Some(colors.accent)
                } else if pointer.is_some() {
                    Some(alpha(colors.border, 0.5))
                } else {
                    None
                };
                let (primary, discret, hover_line) = (
                    colors.text_primary,
                    colors.text_discret,
                    alpha(colors.border, 0.5),
                );
                let follows = self.preview.is_none();
                let handler = self.on_change.clone();
                div()
                    .id(("g-tab", index))
                    .group("g-tab")
                    .relative()
                    .py(px(8.))
                    .mb(px(-1.))
                    .g_text(text::BODY)
                    .font_weight(if current {
                        gpui::FontWeight::SEMIBOLD
                    } else {
                        gpui::FontWeight::MEDIUM
                    })
                    .text_color(foreground)
                    .role(Role::Tab)
                    .aria_label(title.clone())
                    .aria_selected(current)
                    .when(follows, |this| {
                        this.cursor(CursorStyle::PointingHand)
                            .focusable()
                            .tab_stop(true)
                            .hover(move |style| style.text_color(primary))
                            .active(move |style| style.text_color(discret))
                            .when_some(handler, |this, handler| {
                                this.on_click(move |_, window, cx| handler(index, window, cx))
                            })
                    })
                    .child(gpui::Text::new_inaccessible(title))
                    .child(
                        div()
                            .id("g-tab-line")
                            .absolute()
                            .bottom_0()
                            .left_0()
                            .right_0()
                            .h(px(2.))
                            .when_some(line, |this, color| this.bg(color))
                            .when(follows && !current, |this| {
                                this.group_hover("g-tab", move |style| style.bg(hover_line))
                            }),
                    )
            }))
            .children(sliding_line)
    }
}
