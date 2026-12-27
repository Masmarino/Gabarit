use gabarit_gpui::text_field::{
    self, Backspace, Copy, Delete, End, Home, Left, Paste, Right, SelectAll, SelectLeft,
};
use gabarit_gpui::{GPresentation, GSegment};
use gabarit_gpui::{GTextInput, theme};
use gpui::{Action, EntityInputHandler, Focusable, TestAppContext, WindowHandle};

fn field(cx: &mut TestAppContext, text: &str) -> WindowHandle<GTextInput> {
    cx.update(|cx| {
        theme::init(cx);
        text_field::bind_keys(cx);
    });
    let text = text.to_string();
    let window = cx.add_window(move |_, cx| GTextInput::new(cx).with_text(text));
    window
        .update(cx, |input, window, cx| {
            let focus = input.focus_handle(cx);
            window.focus(&focus, cx);
        })
        .unwrap();
    cx.run_until_parked();
    window
}

fn press(cx: &mut TestAppContext, window: WindowHandle<GTextInput>, action: impl Action) {
    cx.dispatch_action(window.into(), action);
    cx.run_until_parked();
}

#[gpui::test]
fn composition_replaces_its_marked_text(cx: &mut TestAppContext) {
    let window = field(cx, "Bonjour ");
    window
        .update(cx, |input, window, cx| {
            input.replace_and_mark_text_in_range(None, "に", Some(1..1), window, cx);
            input.replace_and_mark_text_in_range(None, "にほ", Some(2..2), window, cx);
            input.replace_and_mark_text_in_range(None, "にほん", Some(3..3), window, cx);
            assert_eq!(input.marked_text_range(window, cx), Some(8..11));
            input.replace_text_in_range(None, "日本", window, cx);
            assert_eq!(input.text(), "Bonjour 日本");
            assert_eq!(input.marked_text_range(window, cx), None);
            // A dead key: ´ marked, then e.
            input.replace_and_mark_text_in_range(None, "´", None, window, cx);
            input.replace_text_in_range(None, "é", window, cx);
            assert_eq!(input.text(), "Bonjour 日本é");
        })
        .unwrap();
}

#[gpui::test]
fn offsets_are_utf16_for_the_platform(cx: &mut TestAppContext) {
    let window = field(cx, "a👨‍👩‍👧‍👦b");
    window
        .update(cx, |input, window, cx| {
            // The family: 7 characters, 11 UTF-16 units, 25 bytes.
            assert_eq!(input.text_length_utf16(window, cx), Some(13));
            input.set_selected_text_range(1..12, window, cx);
            assert_eq!(input.selection(), 1..26);
            let mut actual = None;
            assert_eq!(
                input
                    .text_for_range(1..12, &mut actual, window, cx)
                    .as_deref(),
                Some("👨‍👩‍👧‍👦")
            );
        })
        .unwrap();
}

#[gpui::test]
fn a_composed_emoji_is_one_character(cx: &mut TestAppContext) {
    let window = field(cx, "x👨‍👩‍👧‍👦🇫🇷👍🏽e\u{301}");
    for expected in ["x👨‍👩‍👧‍👦🇫🇷👍🏽", "x👨‍👩‍👧‍👦🇫🇷", "x👨‍👩‍👧‍👦", "x"]
    {
        press(cx, window, Backspace);
        window
            .update(cx, |input, _, _| assert_eq!(input.text(), expected))
            .unwrap();
    }
}

#[gpui::test]
fn moves_and_selection_by_grapheme(cx: &mut TestAppContext) {
    let window = field(cx, "مرحبا 🇫🇷");
    press(cx, window, Left);
    window
        .update(cx, |input, _, _| {
            assert_eq!(input.selection(), "مرحبا ".len().."مرحبا ".len())
        })
        .unwrap();
    press(cx, window, SelectLeft);
    window
        .update(cx, |input, _, _| {
            assert_eq!(input.selection(), "مرحبا".len().."مرحبا ".len())
        })
        .unwrap();
}

#[gpui::test]
fn copy_and_paste(cx: &mut TestAppContext) {
    let window = field(cx, "שלום");
    press(cx, window, SelectAll);
    press(cx, window, Copy);
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("שלום")
    );
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("one\ntwo".into()));
    press(cx, window, Paste);
    window
        .update(cx, |input, _, _| assert_eq!(input.text(), "one two"))
        .unwrap();
}

#[gpui::test]
fn the_wheel_scrolls_a_long_text(cx: &mut TestAppContext) {
    use gpui::{ScrollDelta, ScrollEvent, point, px};
    cx.update(|cx| {
        theme::init(cx);
        text_field::bind_keys(cx);
    });
    let texte = (1..=30)
        .map(|n| format!("Ligne {n}"))
        .collect::<Vec<_>>()
        .join("\n");
    let (champ, cx) =
        cx.add_window_view(move |_, cx| GTextInput::new(cx).multi_line(1, 4).with_text(texte));
    cx.run_until_parked();
    let roule = |cx: &mut gpui::VisualTestContext, dy: f32| {
        cx.simulate_event(ScrollEvent {
            position: point(px(20.), px(10.)),
            delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
            ..Default::default()
        });
        cx.run_until_parked();
    };
    let bas = champ.read_with(cx, |champ, _| champ.scrolled());
    assert!(bas > px(0.), "la fin du texte se voit ({bas:?})");
    roule(cx, 60.);
    let apres = champ.read_with(cx, |champ, _| champ.scrolled());
    assert!(
        apres < bas,
        "la molette fait remonter le texte ({apres:?} < {bas:?})"
    );
    cx.run_until_parked();
    assert_eq!(champ.read_with(cx, |champ, _| champ.scrolled()), apres);
    roule(cx, 100_000.);
    assert_eq!(champ.read_with(cx, |champ, _| champ.scrolled()), px(0.));
    roule(cx, -100_000.);
    assert_eq!(champ.read_with(cx, |champ, _| champ.scrolled()), bas);
}

fn presented(cx: &mut TestAppContext, text: &str) -> WindowHandle<GTextInput> {
    cx.update(|cx| {
        theme::init(cx);
        text_field::bind_keys(cx);
    });
    let text = text.to_string();
    let window = cx.add_window(move |_, cx| {
        GTextInput::new(cx)
            .multi_line(3, 10)
            .with_text(text)
            .presenter(|source, _| {
                let mut segments = Vec::new();
                let mut start = 0;
                for line in source.split('\n') {
                    if line.starts_with("## ") {
                        segments.push(GSegment::hidden(start..start + 3).lead());
                    }
                    let mut from = 0;
                    while let Some(i) = line[from..].find("**") {
                        segments.push(GSegment::hidden(start + from + i..start + from + i + 2));
                        from += i + 2;
                    }
                    start += line.len() + 1;
                }
                GPresentation {
                    segments,
                    ..Default::default()
                }
            })
    });
    window
        .update(cx, |input, window, cx| {
            let focus = input.focus_handle(cx);
            window.focus(&focus, cx);
        })
        .unwrap();
    cx.run_until_parked();
    window
}

#[gpui::test]
fn hidden_marks_are_stepped_over(cx: &mut TestAppContext) {
    let window = presented(cx, "a **b** c");
    press(cx, window, Left);
    press(cx, window, Left);
    window
        .update(cx, |input, _, _| assert_eq!(input.selection(), 5..5))
        .unwrap();
    press(cx, window, Left);
    window
        .update(cx, |input, _, _| assert_eq!(input.selection(), 2..2))
        .unwrap();
    press(cx, window, Right);
    window
        .update(cx, |input, _, _| assert_eq!(input.selection(), 5..5))
        .unwrap();
    press(cx, window, Backspace);
    window
        .update(cx, |input, _, _| assert_eq!(input.text(), "a **** c"))
        .unwrap();
}

#[gpui::test]
fn a_line_mark_is_never_stepped_before(cx: &mut TestAppContext) {
    let window = presented(cx, "x\n## Titre");
    press(cx, window, Home);
    window
        .update(cx, |input, _, _| assert_eq!(input.selection(), 5..5))
        .unwrap();
    press(cx, window, Left);
    window
        .update(cx, |input, _, _| assert_eq!(input.selection(), 1..1))
        .unwrap();
    press(cx, window, Right);
    window
        .update(cx, |input, _, _| assert_eq!(input.selection(), 5..5))
        .unwrap();
    press(cx, window, Backspace);
    window
        .update(cx, |input, _, _| {
            assert_eq!(input.text(), "x\nTitre");
            assert_eq!(input.selection(), 2..2);
        })
        .unwrap();
}

#[gpui::test]
fn delete_and_end_on_a_presented_text(cx: &mut TestAppContext) {
    let window = presented(cx, "**gras** fin");
    press(cx, window, Home);
    press(cx, window, Delete);
    window
        .update(cx, |input, _, _| assert_eq!(input.text(), "**ras** fin"))
        .unwrap();
    press(cx, window, End);
    window
        .update(cx, |input, _, _| assert_eq!(input.selection(), 11..11))
        .unwrap();
}
