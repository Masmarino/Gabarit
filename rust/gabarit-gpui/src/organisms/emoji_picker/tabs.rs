use super::{CHOICES, RADIUS, RAIL_ICON, TABS};
use crate::assets::icon;
use crate::button::ClickHandler;
use crate::glass::GMaterial;
use crate::hover::GHover;
use crate::motion;
use crate::theme::{ActiveTheme, alpha, white};
use crate::tokens::text;
use crate::tooltip::GTooltip;
use crate::zoom::{GScaledText, scaled};
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, Styled, Window, canvas, div, prelude::*,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

type OnPick = Rc<dyn Fn(usize, &mut Window, &mut App)>;

type Slot = (f32, f32);

#[derive(Default)]
struct Lens {
    open: Option<usize>,
    from: Option<(Slot, Instant)>,
    left: Rc<Cell<f32>>,
    slots: Rc<RefCell<Vec<Slot>>>,
}

impl Lens {
    fn at(&self, open: usize, now: Instant) -> Option<(Slot, bool)> {
        let to = *self.slots.borrow().get(open)?;
        if to.1 <= 0. {
            return None;
        }
        let Some((from, start)) = self.from else {
            return Some((to, false));
        };
        let (duration, curve) = motion::spring_curve(motion::SPRING);
        let t =
            now.saturating_duration_since(start).as_secs_f32() / duration.as_secs_f32().max(0.001);
        if t >= 1. {
            return Some((to, false));
        }
        let e = curve(t);
        Some((
            (from.0 + (to.0 - from.0) * e, from.1 + (to.1 - from.1) * e),
            true,
        ))
    }
}

#[derive(IntoElement)]
pub struct GPickerTabs {
    id: SharedString,
    open: usize,
    scale: f32,
    tabs: Vec<(&'static str, SharedString)>,
    pick: OnPick,
}

impl GPickerTabs {
    pub fn new(
        id: impl Into<SharedString>,
        open: usize,
        pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        GPickerTabs {
            id: id.into(),
            open,
            scale: 1.,
            tabs: Vec::new(),
            pick: Rc::new(pick),
        }
    }

    pub fn tab(mut self, icon: &'static str, label: impl Into<SharedString>) -> Self {
        self.tabs.push((icon, label.into()));
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

impl RenderOnce for GPickerTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (scale, open) = (self.scale, self.open);
        let k = scaled(scale);
        let colors = cx.theme().colors;
        let glass = GMaterial::Selected.tint(cx);
        let now = cx.background_executor().now();
        let still = motion::reduced(cx);
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| Lens::default());
        let (lens, left, slots) = state.update(cx, |state, _| {
            if state.slots.borrow().len() != self.tabs.len() {
                *state.slots.borrow_mut() = vec![(0., 0.); self.tabs.len()];
            }
            if let Some(before) = state.open.filter(|before| *before != open) {
                state.from = state
                    .at(before, now)
                    .filter(|_| !still)
                    .map(|(slot, _)| (slot, now));
            }
            state.open = Some(open);
            let lens = state.at(open, now);
            if !matches!(lens, Some((_, true))) {
                state.from = None;
            }
            (lens, state.left.clone(), state.slots.clone())
        });
        if matches!(lens, Some((_, true))) {
            window.request_animation_frame();
        }
        let measured = left.clone();
        div()
            .relative()
            .flex()
            .gap(k(4.))
            .h(k(TABS))
            .child(
                canvas(
                    move |b, _, _| measured.set(f32::from(b.origin.x)),
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .children(lens.map(|((x, width), _)| {
                div()
                    .absolute()
                    .top_0()
                    .left(k(x))
                    .w(k(width))
                    .h(k(TABS))
                    .rounded(k(RADIUS))
                    .bg(glass)
            }))
            .children(
                self.tabs
                    .into_iter()
                    .enumerate()
                    .map(|(rank, (symbol, label))| {
                        let active = rank == open;
                        let (slots, left, pick) = (slots.clone(), left.clone(), self.pick.clone());
                        let ink = if active { colors.ink } else { colors.ink_2 };
                        div()
                            .id(SharedString::from(format!("{}-{label}", self.id)))
                            .role(Role::Tab)
                            .aria_label(label.clone())
                            .aria_selected(active)
                            .relative()
                            .flex_grow(1.)
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(k(7.))
                            .px(k(12.))
                            .rounded(k(RADIUS))
                            .g_text_at(scale, text::BODY)
                            .font_weight(FontWeight::SEMIBOLD)
                            .whitespace_nowrap()
                            .text_color(ink)
                            .when(active && lens.is_none(), |tab| tab.bg(glass))
                            .when(!active, |tab| {
                                tab.cursor_pointer()
                                    .hover(move |s| s.bg(colors.row_hover).text_color(colors.ink))
                                    .on_click(move |_, window, cx| pick(rank, window, cx))
                            })
                            .child(
                                canvas(
                                    move |b, _, _| {
                                        if let Some(slot) = slots.borrow_mut().get_mut(rank) {
                                            *slot = (
                                                (f32::from(b.origin.x) - left.get()) / scale,
                                                f32::from(b.size.width) / scale,
                                            );
                                        }
                                    },
                                    |_, _, _, _| {},
                                )
                                .absolute()
                                .inset_0(),
                            )
                            .child(icon(symbol, k(16.), ink))
                            .child(label)
                    }),
            )
    }
}

#[derive(IntoElement)]
pub struct GPickerChoices {
    id: SharedString,
    open: usize,
    scale: f32,
    choices: Vec<(&'static str, SharedString)>,
    pick: OnPick,
}

impl GPickerChoices {
    pub fn new(
        id: impl Into<SharedString>,
        open: usize,
        pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        GPickerChoices {
            id: id.into(),
            open,
            scale: 1.,
            choices: Vec::new(),
            pick: Rc::new(pick),
        }
    }

    pub fn choice(mut self, icon: &'static str, label: impl Into<SharedString>) -> Self {
        self.choices.push((icon, label.into()));
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

impl RenderOnce for GPickerChoices {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = scaled(self.scale);
        let colors = cx.theme().colors;
        let (open, scale) = (self.open, self.scale);
        div()
            .flex()
            .gap(k(6.))
            .children(
                self.choices
                    .into_iter()
                    .enumerate()
                    .map(|(rank, (symbol, label))| {
                        let active = rank == open;
                        let pick = self.pick.clone();
                        div()
                            .id(SharedString::from(format!("{}-{label}", self.id)))
                            .role(Role::Tab)
                            .aria_label(label.clone())
                            .aria_selected(active)
                            .flex()
                            .items_center()
                            .gap(k(5.))
                            .h(k(CHOICES))
                            .px(k(11.))
                            .rounded_full()
                            .g_text_at(scale, text::CALLOUT)
                            .font_weight(FontWeight::SEMIBOLD)
                            .when(active, |pill| {
                                pill.bg(colors.accent).text_color(colors.on_primary)
                            })
                            .when(!active, |pill| {
                                pill.bg(colors.track)
                                    .text_color(colors.ink_2)
                                    .cursor_pointer()
                                    .hover(move |s| s.text_color(colors.ink))
                                    .on_click(move |_, window, cx| pick(rank, window, cx))
                            })
                            .child(icon(
                                symbol,
                                k(12.),
                                if active { white(1.) } else { colors.ink_2 },
                            ))
                            .child(label)
                    }),
            )
    }
}

#[derive(IntoElement)]
pub struct GPickerRailItem {
    id: ElementId,
    label: SharedString,
    seen: bool,
    scale: f32,
    image: AnyElement,
    click: Option<ClickHandler>,
}

impl GPickerRailItem {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        seen: bool,
        image: impl IntoElement,
    ) -> Self {
        GPickerRailItem {
            id: id.into(),
            label: label.into(),
            seen,
            scale: 1.,
            image: image.into_any_element(),
            click: None,
        }
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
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

impl RenderOnce for GPickerRailItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = scaled(self.scale);
        let colors = cx.theme().colors;
        let label = self.label.clone();
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label)
            .aria_selected(self.seen)
            .flex_none()
            .size(k(RAIL_ICON + 8.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(k(RADIUS))
            .cursor_pointer()
            .map(|item| {
                if self.seen {
                    item.bg(alpha(colors.accent, 0.16))
                } else {
                    item.hover_veil_of(colors.row_hover)
                }
            })
            .tooltip(move |_, cx| cx.new(|_| GTooltip::new(label.clone())).into())
            .when_some(self.click, |item, click| {
                item.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(self.image)
    }
}
