use std::rc::Rc;

use gpui::{
    App, ClickEvent, CursorStyle, ElementId, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::atoms::page_title::GPageTitle;
use crate::button::{ClickHandler, GButton};
use crate::menu_row::GMenuRow;
use crate::molecules::form_rows::{GFormRowButton, Row};
use crate::relief::{card, nested_card, page_ground};
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

pub use crate::foundations::form_metrics as metrics;

#[derive(IntoElement)]
pub struct GFormSection {
    header: Option<SharedString>,
    header_icon: Option<&'static str>,
    footer: Option<SharedString>,
    rows: Vec<Row>,
    separated: bool,
    nested: bool,
}

impl GFormSection {
    pub fn new() -> Self {
        GFormSection {
            header: None,
            header_icon: None,
            footer: None,
            rows: Vec::new(),
            separated: false,
            nested: false,
        }
    }

    pub fn separated(mut self) -> Self {
        self.separated = true;
        self
    }

    pub fn nested(mut self) -> Self {
        self.nested = true;
        self
    }

    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    pub fn header_icon(mut self, name: &'static str) -> Self {
        self.header_icon = Some(name);
        self
    }

    pub fn footer(mut self, footer: impl Into<SharedString>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    pub fn row(mut self, row: impl IntoElement) -> Self {
        self.rows.push(Row::Card(row.into_any_element()));
        self
    }

    pub fn button(mut self, button: GFormRowButton) -> Self {
        self.rows.push(Row::Button(button.into_any_element()));
        self
    }

    pub fn menu(mut self, row: GMenuRow) -> Self {
        self.rows.push(Row::Button(row.into_any_element()));
        self
    }

    pub fn bare(mut self, row: impl IntoElement) -> Self {
        self.rows.push(Row::Bare(row.into_any_element()));
        self
    }
}

impl Default for GFormSection {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for GFormSection {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let all_bare =
            !self.rows.is_empty() && self.rows.iter().all(|row| matches!(row, Row::Bare(_)));
        let mut section = div().flex().flex_col().gap(px(8.)).w_full();
        if let Some(header) = self.header.clone() {
            section = section.child(
                div()
                    .id(SharedString::from(format!("g-section-{header}")))
                    .role(Role::Heading)
                    .aria_level(2)
                    .aria_label(header.clone())
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .pb(px(4.))
                    .g_text(text::HEADLINE)
                    .text_color(colors.text_primary)
                    .when_some(self.header_icon, |this, name| {
                        this.child(icon(name, px(12.), colors.text_discret))
                    })
                    .child(gpui::Text::new_inaccessible(header)),
            );
        }
        if all_bare {
            section = section.child(div().flex().flex_col().gap(px(12.)).children(
                self.rows.into_iter().map(|row| match row {
                    Row::Bare(element) | Row::Card(element) | Row::Button(element) => element,
                }),
            ));
        } else if !self.rows.is_empty() {
            let shape = px(radius::GLASS);
            let card = if self.nested {
                nested_card(shape, cx)
            } else {
                card(shape, cx)
            };
            let mut card = card.flex().flex_col().when(!self.separated, |this| {
                this.gap(px(2.))
                    .py(px(metrics::ROW_INSET - metrics::ROW_GAP))
            });
            for (index, row) in self.rows.into_iter().enumerate() {
                if index > 0 && self.separated {
                    card = card.child(div().pl(px(16.)).child(div().h(px(1.)).bg(colors.hairline)));
                }
                card = card.child(match row {
                    Row::Card(element) => div()
                        .flex()
                        .items_center()
                        .min_h(px(metrics::ROW_HEIGHT))
                        .px(px(16.))
                        .py(px(8.))
                        .child(element)
                        .into_any_element(),
                    Row::Button(element) => element,
                    Row::Bare(element) => div().p(px(12.)).child(element).into_any_element(),
                });
            }
            section = section.child(card);
        }
        section.when_some(self.footer, |this, footer| {
            this.child(
                div()
                    .px(px(2.))
                    .g_text(text::CALLOUT)
                    .text_color(colors.text_discret)
                    .child(footer),
            )
        })
    }
}

#[derive(IntoElement)]
pub struct GFormButtons {
    buttons: Vec<GButton>,
    leading: bool,
}

impl GFormButtons {
    pub fn new(buttons: impl IntoIterator<Item = GButton>) -> Self {
        GFormButtons {
            buttons: buttons.into_iter().collect(),
            leading: false,
        }
    }

    pub fn leading(mut self) -> Self {
        self.leading = true;
        self
    }
}

impl RenderOnce for GFormButtons {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .w_full()
            .when(!self.leading, |this| this.justify_end())
            .children(self.buttons.into_iter().map(GButton::bordered))
    }
}

pub fn sheet_button(id: impl Into<ElementId>, title: impl Into<SharedString>) -> GButton {
    GButton::new(id, title).primary().regular().full_width()
}

#[derive(IntoElement)]
pub struct GForm {
    id: ElementId,
    title: Option<GPageTitle>,
    back: Option<(SharedString, ClickHandler)>,
    sections: Vec<GFormSection>,
    scrolls: bool,
    ground: bool,
    nested: bool,
}

impl GForm {
    pub fn new(id: impl Into<ElementId>) -> Self {
        GForm {
            id: id.into(),
            title: None,
            back: None,
            sections: Vec::new(),
            scrolls: true,
            ground: true,
            nested: false,
        }
    }

    pub fn title(
        mut self,
        title: impl Into<SharedString>,
        summary: impl Into<SharedString>,
    ) -> Self {
        self.title = Some(GPageTitle::new(title, summary));
        self
    }

    pub fn back(
        mut self,
        name: impl Into<SharedString>,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.back = Some((name.into(), Rc::new(handler)));
        self
    }

    pub fn section(mut self, section: GFormSection) -> Self {
        self.sections.push(section);
        self
    }

    pub fn static_layout(mut self) -> Self {
        self.scrolls = false;
        self
    }

    pub fn on_glass(mut self) -> Self {
        self.ground = false;
        self.nested = true;
        self
    }

    pub fn without_ground(mut self) -> Self {
        self.ground = false;
        self
    }
}

impl RenderOnce for GForm {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let in_page = self.title.is_some();
        let nested = self.nested;
        let margin = if in_page {
            metrics::PAGE_MARGIN
        } else {
            metrics::SHEET_MARGIN
        };
        let back = self.back.map(|(name, handler)| {
            let accent = colors.accent_text;
            div()
                .id("g-form-back")
                .flex()
                .items_center()
                .gap(px(3.))
                .pb(px(10.))
                .g_text(text::CALLOUT)
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(accent)
                .cursor(CursorStyle::PointingHand)
                .role(Role::Link)
                .aria_label(format!("Back to {name}"))
                .active(|style| style.opacity(0.6))
                .on_click(move |event, window, cx| handler(event, window, cx))
                .child(icon("caret-left", px(11.), accent))
                .child(name)
        });
        let column = div()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(metrics::READABLE))
            .children(back)
            .when_some(self.title, |this, title| {
                this.child(div().pb(px(28.)).child(title))
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(metrics::SECTION_SPACING))
                    .children(
                        self.sections
                            .into_iter()
                            .map(|section| if nested { section.nested() } else { section }),
                    ),
            );
        let content = div()
            .w_full()
            .px(px(margin))
            .pt(px(if in_page { metrics::PAGE_TOP } else { 16. }))
            .pb(px(48.))
            .child(column);
        let page = div()
            .id(self.id)
            .size_full()
            .text_color(colors.text_primary);
        let page = if self.scrolls {
            page.overflow_y_scroll().child(content)
        } else {
            page.child(content)
        };
        if self.ground {
            page_ground(cx).size_full().child(page).into_any_element()
        } else {
            page.into_any_element()
        }
    }
}
