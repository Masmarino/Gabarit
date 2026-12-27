use super::tab_places::{keep_places, use_tab_places};
use std::rc::Rc;

use gpui::{
    App, CursorStyle, ElementId, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    Styled, Window, div, prelude::*, px,
};

use crate::foundations::glass::{GMaterial, glass_layer, glass_on};
use crate::switch::ChangeHandler;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{radius, text};

#[derive(IntoElement)]
pub struct GGlassTabs {
    id: ElementId,
    tabs: Vec<SharedString>,
    icons: Vec<&'static str>,
    dense: bool,
    selected: usize,
    on_change: Option<ChangeHandler<usize>>,
}

impl GGlassTabs {
    pub fn new(
        id: impl Into<ElementId>,
        tabs: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
    ) -> Self {
        GGlassTabs {
            id: id.into(),
            tabs: tabs.into_iter().map(Into::into).collect(),
            icons: Vec::new(),
            dense: false,
            selected,
            on_change: None,
        }
    }

    pub fn dense(mut self) -> Self {
        self.dense = true;
        self
    }

    pub fn icons(mut self, icons: impl IntoIterator<Item = &'static str>) -> Self {
        self.icons = icons.into_iter().collect();
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |value, window, cx| {
            handler(&value, window, cx)
        }));
        self
    }
}

impl RenderOnce for GGlassTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        const INSET: f32 = 3.;
        let tab_radius = px(radius::PILL - INSET);
        let hover = alpha(colors.ink, 0.06);
        let places = use_tab_places(&self.id, "g-lens-places", window, cx);
        let count = self.tabs.len();
        let sliding = places.read(cx).get(self.selected).copied();
        let measure = places.clone();
        let lens = sliding.map(|(left, width)| {
            let glass = crate::motion::spring_to(
                div()
                    .relative()
                    .h_full()
                    .child(glass_layer(GMaterial::liquid(), tab_radius)),
                "g-lens-width",
                crate::motion::SHARED,
                px(width),
                cx,
                |lens, width| lens.w(width),
            );
            crate::motion::spring_to(
                div()
                    .absolute()
                    .top(px(INSET))
                    .bottom(px(INSET))
                    .rounded(tab_radius)
                    .child(glass),
                "g-lens-left",
                crate::motion::SHARED,
                px(left),
                cx,
                |lens, left| lens.left(left),
            )
        });
        let skip = 1 + lens.is_some() as usize;
        glass_on(div(), GMaterial::liquid_thin(), px(radius::PILL), cx)
            .children(lens)
            .on_children_prepainted(move |bounds, _, cx| {
                keep_places(&measure, &bounds, skip, count, cx)
            })
            .id(self.id)
            .role(Role::TabList)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.))
            .p(px(INSET))
            .when(!self.icons.is_empty(), |this| this.w_full())
            .children(self.tabs.into_iter().enumerate().map(|(index, title)| {
                let current = index == self.selected;
                let handler = self.on_change.clone();
                let ink = if current { colors.ink } else { colors.ink_2 };
                let content = match self.icons.get(index) {
                    Some(name) => crate::assets::icon(name, px(16.), ink).into_any_element(),
                    None => gpui::Text::new_inaccessible(title.clone()).into_any_element(),
                };
                let wide = !self.icons.is_empty();
                let dense = self.dense;
                div()
                    .id(("g-glass-tab", index))
                    .relative()
                    .when(wide, |this| this.flex_1().flex().justify_center())
                    .when(!wide, |this| this.px(px(if dense { 7. } else { 14. })))
                    .py(px(if dense { 2. } else { 5. }))
                    .rounded(tab_radius)
                    .g_text(if dense { text::CAPTION } else { text::CALLOUT })
                    .font_weight(if current {
                        gpui::FontWeight::SEMIBOLD
                    } else {
                        gpui::FontWeight::MEDIUM
                    })
                    .text_color(ink)
                    .role(Role::Tab)
                    .aria_label(title)
                    .aria_selected(current)
                    .when(current && sliding.is_none(), |this| {
                        this.child(glass_layer(GMaterial::liquid(), tab_radius))
                    })
                    .when(!current, |this| {
                        this.cursor(CursorStyle::PointingHand)
                            .hover(move |style| style.bg(hover))
                            .when_some(handler, |this, handler| {
                                this.on_click(move |_, window, cx| handler(index, window, cx))
                            })
                    })
                    .child(div().relative().child(content))
            }))
    }
}
