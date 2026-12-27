use super::item::{GMenuItem, RowLook, light, row_element};
use super::keyboard::on_key;
use super::metrics;
use super::pointing::{interactive_row, open_submenu};
use super::shortcut::parse_shortcut;
use super::spotlight::Spotlit;
use super::state::{Entry, Hosted, MenuState, RowKeys, without_stray_lines};
use crate::relief::GPointer;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{shadows, text};
use gpui::{
    AnyElement, App, Bounds, ElementId, Entity, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Pixels, RenderOnce, Role, ScrollHandle, SharedString, Styled, Window, canvas,
    div, prelude::*, px,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GMenu {
    pub(super) id: ElementId,
    pub(super) entries: Vec<Entry>,
    pub(super) above: Option<AnyElement>,
    pub(super) min_width: Pixels,
    pub(super) max_height: Pixels,
    pub(super) initial: Option<usize>,
    pub(super) hosted: Option<Hosted>,
    pub(super) spotlit: Option<Spotlit>,
}

impl GMenu {
    pub fn new() -> Self {
        GMenu {
            id: "g-menu".into(),
            entries: Vec::new(),
            above: None,
            min_width: px(metrics::MIN_WIDTH),
            max_height: px(metrics::MAX_HEIGHT),
            initial: None,
            hosted: None,
            spotlit: None,
        }
    }

    pub fn item(mut self, item: GMenuItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = GMenuItem>) -> Self {
        self.entries.extend(items.into_iter().map(Entry::Item));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    pub fn section(mut self, title: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Section(title.into()));
        self
    }

    pub fn element(mut self, element: impl IntoElement) -> Self {
        self.entries
            .push(Entry::Element(element.into_any_element()));
        self
    }

    pub fn above(mut self, element: impl IntoElement) -> Self {
        self.above = Some(element.into_any_element());
        self
    }

    pub fn min_width(mut self, width: Pixels) -> Self {
        self.min_width = width;
        self
    }

    pub fn max_height(mut self, height: Pixels) -> Self {
        self.max_height = height;
        self
    }

    pub fn highlight(mut self, index: Option<usize>) -> Self {
        self.initial = index;
        self
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub(super) fn hosted(mut self, hosted: Hosted) -> Self {
        self.hosted = Some(hosted);
        self
    }

    pub(super) fn reachable(&self) -> Vec<usize> {
        self.entries
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| match entry {
                Entry::Item(item) if item.enabled() => Some(index),
                _ => None,
            })
            .collect()
    }
}

impl Default for GMenu {
    fn default() -> Self {
        Self::new()
    }
}

fn section(title: SharedString, first: bool, cx: &App) -> gpui::Div {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .when(!first, |this| this.child(separator(cx)))
        .child(
            div()
                .h(px(metrics::SECTION))
                .flex()
                .items_end()
                .pb(px(4.))
                .px(px(metrics::ROW_PADDING))
                .g_text(text::SUBHEADLINE)
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(cx.theme().colors.text_discret)
                .whitespace_nowrap()
                .child(title),
        )
}

fn separator(cx: &App) -> gpui::Div {
    let colors = cx.theme().colors;
    let line = if cx.theme().is_dark() {
        colors.hairline
    } else {
        alpha(colors.hairline, 0.8)
    };
    div()
        .flex_none()
        .py(px(metrics::SEPARATOR_AIR))
        .px(px(metrics::SEPARATOR_INSET))
        .child(div().h(px(1.)).bg(line))
}

pub(crate) fn card_material(base: gpui::Div, radius: Pixels, cx: &App) -> gpui::Div {
    crate::glass::glass_on(base, crate::glass::GMaterial::liquid(), radius, cx)
}

pub(crate) fn menu_shadow(dark: bool) -> Vec<gpui::BoxShadow> {
    let (contact, floating) = (shadows::RAISED, shadows::FLOATING);
    let shade = |spec: crate::tokens::GShadowSpec, on_dark: f32| {
        let color = crate::theme::hsla(spec.color);
        if dark { alpha(color, on_dark) } else { color }
    };
    vec![
        gpui::BoxShadow::new(px(contact.x), px(contact.y), shade(contact, 0.45))
            .blur_radius(px(contact.radius * 2.)),
        gpui::BoxShadow::new(px(floating.x), px(floating.y), shade(floating, 0.45))
            .blur_radius(px(floating.radius * 2.)),
    ]
}

impl RenderOnce for GMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reachable = self.reachable();
        let initial = self.initial.filter(|i| reachable.contains(i));
        let hosted = self.hosted.clone();
        let wants_focus = hosted.as_ref().map(|h| h.focus.clone());
        let state: Entity<MenuState> = window.use_keyed_state(self.id.clone(), cx, |window, cx| {
            let focus = wants_focus.flatten().unwrap_or_else(|| cx.focus_handle());
            if hosted.is_some() {
                let focus = focus.clone();
                window.defer(cx, move |window, cx| window.focus(&focus, cx));
            }
            let scroll = ScrollHandle::new();
            if let Some(index) = initial {
                scroll.scroll_to_item(index);
            }
            MenuState::new(focus, cx.focus_handle(), scroll, initial)
        });
        let hosted = self.hosted.clone();
        let (lit, submenu, focus, scroll, rows_bounds, light_count, faded) =
            state.update(cx, |s, _| {
                s.move_light();
                (
                    s.lit,
                    s.submenu,
                    s.focus.clone(),
                    s.scroll.clone(),
                    s.rows.clone(),
                    s.light_count,
                    s.faded,
                )
            });
        let tick_column = self
            .entries
            .iter()
            .any(|e| matches!(e, Entry::Item(item) if item.checked == Some(true)));
        let icon_column = self
            .entries
            .iter()
            .any(|e| matches!(e, Entry::Item(item) if item.icon.is_some()));
        let entries = without_stray_lines(self.entries);
        let count = entries.len();
        let keys: Rc<Vec<Option<RowKeys>>> = Rc::new(
            entries
                .iter()
                .map(|entry| match entry {
                    Entry::Item(item) if item.enabled() => Some(RowKeys {
                        title: item.title.clone(),
                        handler: item.on_click.clone(),
                        submenu: item.submenu.is_some(),
                        shortcut: item.shortcut.and_then(parse_shortcut),
                    }),
                    _ => None,
                })
                .collect(),
        );
        rows_bounds.borrow_mut().resize(count, Bounds::default());
        let lit = lit.filter(|i| *i < count);
        let submenu = submenu.filter(|i| *i < count);

        let mut children: Vec<AnyElement> = Vec::with_capacity(count);
        for (index, entry) in entries.into_iter().enumerate() {
            match entry {
                Entry::Separator => children.push(separator(cx).into_any_element()),
                Entry::Section(title) => {
                    children.push(section(title, index == 0, cx).into_any_element());
                }
                Entry::Element(element) => {
                    children.push(div().flex_none().child(element).into_any_element());
                }
                Entry::Item(item) => {
                    let this_lit = lit == Some(index) || submenu == Some(index);
                    let look = RowLook {
                        lit: this_lit || item.preview.is_some(),
                        pressed: item.preview == Some(GPointer::Pressed),
                        tick_column,
                        icon_column,
                    };
                    let ground = if item.preview.is_some() || item.disabled {
                        None
                    } else if this_lit {
                        Some(light(&item, true, light_count, cx))
                    } else if let Some((_, count)) = faded.filter(|(i, _)| *i == index) {
                        Some(light(&item, false, count, cx))
                    } else {
                        None
                    };
                    let mut row = row_element(&item, look, ground, cx);
                    let bounds = rows_bounds.clone();
                    row = row.child(
                        canvas(
                            move |b, _, _| {
                                if let Some(slot) = bounds.borrow_mut().get_mut(index) {
                                    *slot = b;
                                }
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .top(px(0.))
                        .left(px(0.))
                        .size_full(),
                    );
                    if item.enabled() && item.preview.is_none() {
                        row = interactive_row(row, index, &item, state.clone(), hosted.clone());
                    }
                    if let (Some(builder), true, Some(host)) =
                        (item.submenu.clone(), submenu == Some(index), hosted.clone())
                    {
                        row = row.child(open_submenu(
                            builder,
                            index,
                            &state,
                            host,
                            rows_bounds.borrow().get(index).copied().unwrap_or_default(),
                            window,
                            cx,
                        ));
                    }
                    children.push(row.into_any_element());
                }
            }
        }

        let card = card_material(div(), px(metrics::RADIUS), cx)
            .min_w(self.min_width)
            .max_w(px(metrics::MAX_WIDTH))
            .child(
                div()
                    .id("g-menu-rows")
                    .relative()
                    .flex()
                    .flex_col()
                    .p(px(metrics::INSET))
                    .max_h(self.max_height)
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .children(children),
            );
        let cards = hosted.as_ref().map(|h| (h.cards.clone(), h.depth));
        let card = card.child(
            canvas(
                move |b, _, _| {
                    if let Some((cards, depth)) = &cards {
                        let mut cards = cards.borrow_mut();
                        cards.retain(|(d, _)| d != depth);
                        cards.push((*depth, b));
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full(),
        );

        let above = self.above.map(|element| {
            card_material(div(), px(crate::tokens::radius::FULL), cx)
                .flex()
                .items_center()
                .px(px(6.))
                .py(px(4.))
                .child(element)
        });

        let mut menu = match self.spotlit {
            Some(spotlit) => spotlit.lay(self.id, above, card),
            None => div()
                .id(self.id)
                .role(Role::Menu)
                .occlude()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .children(above)
                .child(card),
        };
        if let Some(host) = hosted {
            let keys_state = state.clone();
            let leave_state = state.clone();
            let host_keys = host.clone();
            menu = menu
                .track_focus(&focus)
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    on_key(event, &keys, &keys_state, &host_keys, window, cx)
                })
                .on_hover(move |hovered, _, cx| {
                    if !*hovered {
                        leave_state.update(cx, |state, cx| {
                            if state.submenu.is_none() && state.pointer {
                                state.lit = None;
                                cx.notify();
                            }
                        });
                    }
                });
            if host.depth == 0 {
                let cards = host.cards.clone();
                let close = host.close.clone();
                menu = menu.on_mouse_down_out(move |event, window, cx| {
                    let inside = cards
                        .borrow()
                        .iter()
                        .any(|(_, b)| b.contains(&event.position));
                    if !inside {
                        close(window, cx)
                    }
                });
            }
            if let Some(entered) = host.entered.clone() {
                menu = menu.on_mouse_move(move |_, window, cx| entered(window, cx));
            }
        }
        menu
    }
}
