use super::keyboard::{Step, move_lit, next_starting_with};
use super::shortcut::{parse_shortcut, shortcut_label_for};

#[test]
fn the_keyboard_stops_at_the_ends() {
    let rows = [1, 2, 4];
    assert_eq!(move_lit(&rows, None, Step::Next), Some(1));
    assert_eq!(move_lit(&rows, None, Step::Previous), Some(4));
    assert_eq!(move_lit(&rows, Some(2), Step::Next), Some(4));
    assert_eq!(move_lit(&rows, Some(4), Step::Next), Some(4));
    assert_eq!(move_lit(&rows, Some(1), Step::Previous), Some(1));
    assert_eq!(move_lit(&rows, Some(4), Step::First), Some(1));
    assert_eq!(move_lit(&[], None, Step::Next), None);
}

#[test]
fn a_letter_goes_to_the_next_row_that_starts_with_it() {
    let titles = [(0, "Répondre"), (1, "Réagir"), (3, "Copier"), (4, "Écrire")];
    assert_eq!(next_starting_with(&titles, None, 'r'), Some(0));
    assert_eq!(next_starting_with(&titles, Some(0), 'r'), Some(1));
    assert_eq!(next_starting_with(&titles, Some(1), 'r'), Some(0));
    assert_eq!(next_starting_with(&titles, None, 'e'), Some(4));
    assert_eq!(next_starting_with(&titles, None, 'z'), None);
}

#[test]
fn shortcuts_are_written_as_each_system_does() {
    assert_eq!(shortcut_label_for("secondary-c", true), "⌘C");
    assert_eq!(shortcut_label_for("secondary-c", false), "Ctrl + C");
    assert_eq!(shortcut_label_for("cmd-shift-z", true), "⇧⌘Z");
    assert_eq!(shortcut_label_for("ctrl-shift-z", false), "Ctrl + Maj + Z");
    assert_eq!(shortcut_label_for("secondary-backspace", true), "⌘⌫");
    assert_eq!(
        shortcut_label_for("secondary-backspace", false),
        "Ctrl + Retour arrière"
    );
    assert_eq!(shortcut_label_for("enter", false), "Entrée");
}

#[test]
fn a_shortcut_is_read_as_gpui_writes_keys() {
    let (modifiers, key) = parse_shortcut("ctrl-alt-shift-k").unwrap();
    assert!(modifiers.control && modifiers.alt && modifiers.shift && !modifiers.platform);
    assert_eq!(key, "k");
    assert!(parse_shortcut("hyper-k").is_none());
}
