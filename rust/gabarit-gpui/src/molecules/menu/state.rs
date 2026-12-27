use super::GMenuClose;
use super::item::GMenuItem;
use super::keyboard::Modifiers;
use crate::button::ClickHandler;
use gpui::{AnyElement, Bounds, FocusHandle, Pixels, ScrollHandle, SharedString, Task};
use std::cell::RefCell;
use std::rc::Rc;

pub(super) enum Entry {
    Item(GMenuItem),
    Separator,
    Section(SharedString),
    Element(AnyElement),
}

pub(super) type CardBounds = Rc<RefCell<Vec<(usize, Bounds<Pixels>)>>>;

#[derive(Clone)]
pub(super) struct Hosted {
    pub(super) close: GMenuClose,
    pub(super) back: Option<GMenuClose>,
    pub(super) entered: Option<GMenuClose>,
    pub(super) cards: CardBounds,
    pub(super) depth: usize,
    pub(super) focus: Option<FocusHandle>,
}

pub(super) struct MenuState {
    pub(super) focus: FocusHandle,
    pub(super) lit: Option<usize>,
    pub(super) pointer: bool,
    pub(super) submenu: Option<usize>,
    pub(super) submenu_by_keyboard: bool,
    pub(super) submenu_generation: usize,
    pub(super) rows: Rc<RefCell<Vec<Bounds<Pixels>>>>,
    pub(super) scroll: ScrollHandle,
    pub(super) timer: Option<Task<()>>,
    pub(super) submenu_focus: FocusHandle,
    drawn_lit: Option<usize>,
    pub(super) light_count: usize,
    pub(super) faded: Option<(usize, usize)>,
}

impl MenuState {
    pub(super) fn new(
        focus: FocusHandle,
        submenu_focus: FocusHandle,
        scroll: ScrollHandle,
        lit: Option<usize>,
    ) -> Self {
        MenuState {
            focus,
            lit,
            pointer: false,
            submenu: None,
            submenu_by_keyboard: false,
            submenu_generation: 0,
            rows: Rc::default(),
            scroll,
            timer: None,
            submenu_focus,
            drawn_lit: lit,
            light_count: 0,
            faded: None,
        }
    }

    pub(super) fn move_light(&mut self) {
        if self.drawn_lit != self.lit {
            self.faded = self.drawn_lit.map(|index| (index, self.light_count));
            self.light_count += 1;
            self.drawn_lit = self.lit;
        }
    }
}

pub(super) fn without_stray_lines(entries: Vec<Entry>) -> Vec<Entry> {
    let mut kept: Vec<Entry> = Vec::with_capacity(entries.len());
    for entry in entries {
        match (kept.last(), &entry) {
            (None | Some(Entry::Separator), Entry::Separator) => continue,
            (Some(Entry::Separator), Entry::Section(_)) => {
                kept.pop();
            }
            _ => {}
        }
        kept.push(entry);
    }
    while matches!(kept.last(), Some(Entry::Separator)) {
        kept.pop();
    }
    kept
}

pub(super) struct RowKeys {
    pub(super) title: SharedString,
    pub(super) handler: Option<ClickHandler>,
    pub(super) submenu: bool,
    pub(super) shortcut: Option<(Modifiers, String)>,
}
