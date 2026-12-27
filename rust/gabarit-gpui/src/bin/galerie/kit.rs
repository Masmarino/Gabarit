pub use gabarit_gpui::*;
pub use gpui::{
    AnyElement, App, Bounds, Div, Entity, Hsla, IntoElement, ParentElement, ScrollHandle,
    SharedString, Styled, Window, div, point, prelude::*, px, size,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Foundations,
    Atoms,
    Molecules,
    Organisms,
    Layouts,
    Pages,
}

impl Level {
    pub const ALL: [Level; 6] = [
        Level::Foundations,
        Level::Atoms,
        Level::Molecules,
        Level::Organisms,
        Level::Layouts,
        Level::Pages,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Level::Foundations => "Foundations",
            Level::Atoms => "Atoms",
            Level::Molecules => "Molecules",
            Level::Organisms => "Organisms",
            Level::Layouts => "Layouts",
            Level::Pages => "Pages",
        }
    }
}

type Draw = fn(&mut Window, &mut App) -> Variants;

pub struct Entry {
    pub level: Level,
    pub name: &'static str,
    /// The public items the entry shows: the search finds them, and `tests/gallery.rs` checks that none is missing.
    pub shows: &'static [&'static str],
    pub draw: Draw,
}

impl Entry {
    pub const fn new(
        level: Level,
        name: &'static str,
        shows: &'static [&'static str],
        draw: Draw,
    ) -> Self {
        Entry {
            level,
            name,
            shows,
            draw,
        }
    }

    pub fn slug(&self) -> String {
        self.name.to_lowercase().replace(' ', "-")
    }

    pub fn matches(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        self.name.to_lowercase().contains(&query)
            || self
                .shows
                .iter()
                .any(|name| name.to_lowercase().contains(&query))
    }
}

#[derive(Default)]
pub struct Variants(pub Vec<(SharedString, AnyElement)>);

impl Variants {
    pub fn with(mut self, title: impl Into<SharedString>, example: impl IntoElement) -> Self {
        self.0.push((title.into(), example.into_any_element()));
        self
    }
}

pub fn one(title: impl Into<SharedString>, example: impl IntoElement) -> Variants {
    Variants::default().with(title, example)
}

pub fn state<T: 'static>(
    key: &'static str,
    initial: T,
    window: &mut Window,
    cx: &mut App,
) -> Entity<T> {
    window.use_keyed_state(key, cx, |_, _| initial)
}

pub fn set<T: Clone + 'static>(state: &Entity<T>) -> impl Fn(&T, &mut Window, &mut App) + 'static {
    let state = state.clone();
    move |value, _, cx| put(&state, value.clone(), cx)
}

pub fn put<T: 'static>(state: &Entity<T>, value: T, cx: &mut App) {
    state.update(cx, |state, cx| {
        *state = value;
        cx.notify();
    });
}

pub fn field(
    key: &'static str,
    window: &mut Window,
    cx: &mut App,
    build: impl FnOnce(GTextInput) -> GTextInput,
) -> Entity<GTextInput> {
    window.use_keyed_state(key, cx, |_, cx| build(GTextInput::new(cx)))
}

pub fn row() -> Div {
    div().flex().flex_wrap().items_center().gap(px(12.))
}

pub fn column(width: f32) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .w(px(width))
        .max_w_full()
}

/// A place of its own for what an app lays over its window.
pub fn frame(width: f32, height: f32, cx: &App) -> Div {
    div()
        .relative()
        .w(px(width))
        .h(px(height))
        .rounded(px(tokens::radius::GLASS))
        .border_1()
        .border_color(cx.theme().colors.border)
        .overflow_hidden()
}

/// The dark ground of a call or a player, whatever the appearance.
pub fn on_stage() -> Div {
    div()
        .p(px(20.))
        .rounded(px(tokens::radius::GLASS))
        .bg(stage::ground())
        .text_color(stage::ink())
}

pub fn words(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .g_text(tokens::text::BODY)
        .text_color(cx.theme().colors.text_secondary)
        .child(text.into())
}

pub fn artwork(size: f32) -> GArtwork {
    GArtwork::new(size, "music-note").tint(Some(GChartColor::Violet.on_ground(true)))
}

pub fn face(name: &'static str, size: f32) -> GAvatar {
    GAvatar::new(name).size(size)
}

pub fn levels(count: usize) -> Vec<f32> {
    (0..count)
        .map(|i| 0.25 + 0.7 * ((i as f32 * 0.9).sin() * (i as f32 * 0.37).cos()).abs())
        .collect()
}
