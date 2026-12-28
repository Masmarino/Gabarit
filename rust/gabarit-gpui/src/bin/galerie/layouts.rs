use super::kit::*;
use gabarit_gpui::scroll::{page_column, scroll_area, side_column};
use gabarit_gpui::shell::{centered, over_page, shell};

const HERE: Level = Level::Layouts;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Page overlay", &["page_overlay"], overlay_page),
    Entry::new(
        HERE,
        "Scroll",
        &[
            "scroll_area",
            "scroll_page",
            "under_band",
            "held_page",
            "side_column",
            "page_column",
        ],
        scroll_page,
    ),
    Entry::new(
        HERE,
        "Shell",
        &["shell", "over_page", "centered"],
        shell_page,
    ),
    Entry::new(
        HERE,
        "Window",
        &["GWindow", "window_frame", "open_window"],
        window_page,
    ),
];

/// A stand-in for what an app puts in a place of the layout.
fn place(name: &'static str, cx: &App) -> Div {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(theme::alpha(cx.theme().colors.accent, 0.12))
        .child(words(name, cx))
}

fn overlay_page(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "A veil and what it carries",
        frame(520., 240., cx).child(place("The page", cx)).child(
            page_overlay("overlay", 0.4, cx)
                .child(GCard::new(cx).p(px(20.)).child(words("Over the page", cx))),
        ),
    )
}

fn scroll_page(_: &mut Window, cx: &mut App) -> Variants {
    let lines = |cx: &App| {
        (1..=20)
            .map(|line| words(format!("Line {line}"), cx))
            .collect::<Vec<_>>()
    };
    one(
        "An area that scrolls",
        frame(320., 160., cx).child(
            scroll_area("area")
                .size_full()
                .p(px(12.))
                .children(lines(cx)),
        ),
    )
    .with(
        "A column beside a page",
        frame(520., 200., cx)
            .flex()
            .child(side_column("side", 160.).children(lines(cx)))
            .child(page_column(
                280.,
                20.,
                20.,
                words("The page keeps its width.", cx),
            )),
    )
}

fn shell_page(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Rail, band, page",
        frame(560., 300., cx).child(shell(
            div(),
            div().w(px(80.)).h_full().child(place("Rail", cx)),
            (div().h(px(56.)).child(place("Band", cx)), 56.),
            div().p(px(12.)).child(words("Page", cx)),
            [over_page(centered(GBadge::new("Over the page"))).into_any_element()],
            gpui::Corners::all(px(tokens::radius::GLASS)),
        )),
    )
}

/// Opens a panel on the screen, only when the button is pressed.
fn window_page(_: &mut Window, _: &mut App) -> Variants {
    struct Example;
    impl Render for Example {
        fn render(
            &mut self,
            window: &mut Window,
            cx: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            window_frame(
                relief::page_ground(cx).size_full().child(
                    div()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(words("A window", cx)),
                ),
                window,
                cx,
            )
        }
    }
    one(
        "A titled window",
        GButton::new("open-window", "Open").on_click(|_, _, cx| {
            let bounds = Bounds::centered(None, size(px(420.), px(260.)), cx);
            open_window(
                GWindow::titled("Example", bounds).options(),
                |_, cx| cx.new(|_| Example),
                |_, _| {},
                cx,
            );
        }),
    )
}
