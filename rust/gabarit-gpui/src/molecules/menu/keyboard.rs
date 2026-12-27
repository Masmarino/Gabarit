use super::state::{Hosted, MenuState, RowKeys};
use gpui::{App, ClickEvent, Entity, KeyDownEvent, Keystroke, Window};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) struct Modifiers {
    pub(super) control: bool,
    pub(super) alt: bool,
    pub(super) shift: bool,
    pub(super) platform: bool,
}

pub(super) fn on_key(
    event: &KeyDownEvent,
    keys: &Rc<Vec<Option<RowKeys>>>,
    state: &Entity<MenuState>,
    host: &Hosted,
    window: &mut Window,
    cx: &mut App,
) {
    let keystroke = &event.keystroke;
    let reachable: Vec<usize> = keys
        .iter()
        .enumerate()
        .filter_map(|(i, k)| k.as_ref().map(|_| i))
        .collect();
    let (lit, submenu) = {
        let s = state.read(cx);
        (s.lit, s.submenu)
    };
    let choose = |index: usize, window: &mut Window, cx: &mut App| {
        let Some(Some(row)) = keys.get(index) else {
            return;
        };
        if row.submenu {
            state.update(cx, |state, cx| {
                state.timer = None;
                state.lit = Some(index);
                state.pointer = false;
                state.submenu = Some(index);
                state.submenu_by_keyboard = true;
                state.submenu_generation += 1;
                cx.notify();
            });
            return;
        }
        if let Some(handler) = row.handler.as_ref() {
            handler(&ClickEvent::default(), window, cx);
        }
        (host.close)(window, cx);
    };
    let plain =
        !keystroke.modifiers.control && !keystroke.modifiers.alt && !keystroke.modifiers.platform;
    let step = |delta: Step, cx: &mut App| {
        let next = move_lit(&reachable, lit, delta);
        state.update(cx, |state, cx| {
            state.lit = next;
            state.pointer = false;
            state.timer = None;
            if let Some(index) = next {
                state.scroll.scroll_to_item(index);
            }
            cx.notify();
        });
    };
    match keystroke.key.as_str() {
        "down" if plain => step(Step::Next, cx),
        "up" if plain => step(Step::Previous, cx),
        "home" | "pageup" if plain => step(Step::First, cx),
        "end" | "pagedown" if plain => step(Step::Last, cx),
        "enter" | "space" if plain => {
            if let Some(index) = lit {
                choose(index, window, cx);
            }
        }
        "right" if plain => {
            if let Some(index) = lit.filter(|i| {
                keys.get(*i)
                    .is_some_and(|k| k.as_ref().is_some_and(|k| k.submenu))
            }) {
                if submenu == Some(index) {
                    let focus = state.read(cx).submenu_focus.clone();
                    state.update(cx, |state, cx| {
                        state.submenu_by_keyboard = true;
                        state.submenu_generation += 1;
                        cx.notify();
                    });
                    window.focus(&focus, cx);
                } else {
                    choose(index, window, cx);
                }
            }
        }
        "left" if plain => {
            if let Some(back) = host.back.as_ref() {
                back(window, cx);
            }
        }
        "escape" => match host.back.as_ref() {
            Some(back) => back(window, cx),
            None => (host.close)(window, cx),
        },
        "tab" => {}
        key => {
            let pressed = Modifiers {
                control: keystroke.modifiers.control,
                alt: keystroke.modifiers.alt,
                shift: keystroke.modifiers.shift,
                platform: keystroke.modifiers.platform,
            };
            let by_shortcut = keys.iter().position(|k| {
                k.as_ref()
                    .and_then(|k| k.shortcut.as_ref())
                    .is_some_and(|(m, k)| *m == pressed && k == key)
            });
            if let Some(index) = by_shortcut {
                choose(index, window, cx);
            } else if plain && let Some(letter) = typed_letter(keystroke) {
                let titles: Vec<(usize, &str)> = reachable
                    .iter()
                    .filter_map(|i| keys[*i].as_ref().map(|k| (*i, k.title.as_ref())))
                    .collect();
                if let Some(index) = next_starting_with(&titles, lit, letter) {
                    state.update(cx, |state, cx| {
                        state.lit = Some(index);
                        state.pointer = false;
                        state.scroll.scroll_to_item(index);
                        cx.notify();
                    });
                }
            } else {
                return;
            }
        }
    }
    cx.stop_propagation();
}

fn typed_letter(keystroke: &Keystroke) -> Option<char> {
    let text = keystroke
        .key_char
        .as_deref()
        .unwrap_or(keystroke.key.as_str());
    let mut chars = text.chars();
    let letter = chars.next()?;
    (chars.next().is_none() && letter.is_alphanumeric()).then_some(letter)
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Step {
    Next,
    Previous,
    First,
    Last,
}

pub(super) fn move_lit(reachable: &[usize], lit: Option<usize>, step: Step) -> Option<usize> {
    let (first, last) = (reachable.first().copied()?, reachable.last().copied()?);
    Some(match (step, lit) {
        (Step::First, _) => first,
        (Step::Last, _) => last,
        (Step::Next, None) => first,
        (Step::Previous, None) => last,
        (Step::Next, Some(i)) => reachable.iter().copied().find(|r| *r > i).unwrap_or(last),
        (Step::Previous, Some(i)) => reachable
            .iter()
            .rev()
            .copied()
            .find(|r| *r < i)
            .unwrap_or(first),
    })
}

fn fold(letter: char) -> char {
    let lower = letter.to_lowercase().next().unwrap_or(letter);
    match lower {
        'à' | 'â' | 'ä' | 'á' | 'ã' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' | 'í' | 'ì' => 'i',
        'ô' | 'ö' | 'ó' | 'ò' | 'õ' => 'o',
        'ù' | 'û' | 'ü' | 'ú' => 'u',
        'ç' => 'c',
        'ÿ' => 'y',
        'œ' => 'o',
        'æ' => 'a',
        other => other,
    }
}

pub(super) fn next_starting_with(
    titles: &[(usize, &str)],
    lit: Option<usize>,
    letter: char,
) -> Option<usize> {
    let wanted = fold(letter);
    let starts =
        |title: &str| title.chars().find(|c| c.is_alphanumeric()).map(fold) == Some(wanted);
    let after = titles
        .iter()
        .filter(|(i, _)| lit.is_none_or(|l| *i > l))
        .find(|(_, t)| starts(t));
    after
        .or_else(|| titles.iter().find(|(_, t)| starts(t)))
        .map(|(i, _)| *i)
}
