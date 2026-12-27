use crate::kit::*;
use gabarit_gpui::tokens::{radius, text};

const HERE: Level = Level::Foundations;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Focus", &["GReachable", "keyboard"], focus),
    Entry::new(HERE, "Hover", &["GHover", "GHoverBox", "GPurpose"], hover),
    Entry::new(
        HERE,
        "Motion",
        &["GMotion", "GMotionExt", "GLeaving"],
        motions,
    ),
    Entry::new(
        HERE,
        "Text presentation",
        &["GPresentation", "GSegment", "GStyleSpan", "GMark"],
        presentation_page,
    ),
    Entry::new(
        HERE,
        "Zoom",
        &["GZoom", "GZoomClock", "GScaledText"],
        zoom_page,
    ),
];

fn focus(window: &mut Window, cx: &mut App) -> Variants {
    let handle = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
    let handle = handle.read(cx).clone();
    one(
        "Press Tab to move the ring",
        row()
            .child(GButton::new("focus-first", "First"))
            .child(GButton::new("focus-second", "Second"))
            .child(keyboard::focus_ring_around(
                &handle,
                radius::PILL,
                GBadge::new("Its own handle"),
                window,
                cx,
            )),
    )
}

fn hover(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    let tile = |id: &'static str, name: &'static str, cx: &App| {
        div()
            .id(id)
            .px(px(16.))
            .py(px(10.))
            .rounded(px(radius::ROW))
            .cursor_pointer()
            .child(words(name, cx))
    };
    one(
        "Point at them",
        row()
            .child(tile("veil", "Veil", cx).hover_veil(cx))
            .child(tile("dim", "Dim", cx).bg(colors.track).hover_dim()),
    )
    .with(
        "The purpose of an action",
        row()
            .child(GButton::new("confirm", "Confirm").confirms())
            .child(GButton::new("remove", "Remove").destructive()),
    )
}

fn motions(window: &mut Window, cx: &mut App) -> Variants {
    let turn = state("motion-turn", 0u64, window, cx);
    let count = *turn.read(cx);
    let ways: [(&'static str, GMotion); 5] = [
        ("fade", GMotion::fade()),
        ("rise", GMotion::rise(24.)),
        ("slide", GMotion::slide(40., 0.)),
        ("pop", GMotion::pop()),
        ("page", GMotion::page()),
    ];
    let discs = ways.map(|(name, motion)| {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.))
            .w(px(72.))
            .child(GDisc::new(48.).color(cx.theme().colors.accent))
            .child(words(name, cx).g_text(text::CAPTION))
            .g_enter(SharedString::from(format!("{name}-{count}")), motion, cx)
    });
    one(
        "Entrances",
        column(460.).child(row().h(px(90.)).children(discs)).child(
            GButton::new("again", "Play again").on_click(move |_, _, cx| put(&turn, count + 1, cx)),
        ),
    )
}

fn presentation_page(window: &mut Window, cx: &mut App) -> Variants {
    let styled = field("presentation", window, cx, |input| {
        input
            .multi_line(3, 6)
            .with_text(
                "Text shown in **bold** while the source keeps its marks.\nWrite another **word**.",
            )
            .presenter(|source, cx| {
                let mut shown = GPresentation::default();
                let marks: Vec<usize> = source.match_indices("**").map(|(at, _)| at).collect();
                for &[open, close] in marks.as_chunks::<2>().0 {
                    shown.segments.push(GSegment::hidden(open..open + 2));
                    shown.segments.push(GSegment::hidden(close..close + 2));
                    shown.styles.push(GStyleSpan {
                        source: open + 2..close,
                        bold: true,
                        color: Some(cx.theme().colors.accent),
                        ..Default::default()
                    });
                }
                shown
            })
    });
    one(
        "Marks hidden, words styled",
        column(460.).child(GFieldFrame::new(styled)),
    )
}

fn zoom_page(window: &mut Window, cx: &mut App) -> Variants {
    let scale = state("zoom", 1.0_f64, window, cx);
    let value = *scale.read(cx);
    one(
        "Text and spacing at a scale",
        column(360.)
            .child(
                GSlider::new("zoom-scale", value, 0.5, 1.5)
                    .label("Scale")
                    .on_change(set(&scale)),
            )
            .child(
                div()
                    .g_text_at(value as f32, text::TITLE_2)
                    .text_color(cx.theme().colors.text_primary)
                    .child("Gabarit"),
            ),
    )
}
