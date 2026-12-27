use super::kit::*;
use gabarit_gpui::reading_page::reading_page;
use gabarit_gpui::settings_page::settings_page;
use gabarit_gpui::sided_page::sided_page;

const HERE: Level = Level::Pages;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Reading page", &["reading_page"], reading),
    Entry::new(HERE, "Settings page", &["settings_page"], settings),
    Entry::new(HERE, "Sided page", &["sided_page"], sided),
    Entry::new(HERE, "Window page", &["window_page"], window_page_example),
];

fn text(cx: &App) -> Div {
    div().flex().flex_col().gap(px(12.)).children((0..6).map(|_| {
        words(
            "A page keeps its text in a column narrow enough to read, whatever the width of the window.",
            cx,
        )
    }))
}

fn header(title: &'static str) -> GWindowHeader {
    GWindowHeader::new(title).without_window_buttons()
}

fn column_of_rows() -> Div {
    div()
        .w(px(180.))
        .p(px(8.))
        .child(GSidebarRow::new("general", "General", "gear-six", true))
        .child(GSidebarRow::new("sounds", "Sounds", "speaker-high", false))
}

fn reading(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "One column",
        frame(640., 320., cx)
            .child(reading_page("reading", 420., 24., 24., text(cx), cx).size_full()),
    )
}

fn settings(_: &mut Window, cx: &mut App) -> Variants {
    let form = GForm::new("settings-form").section(
        GFormSection::new()
            .header("Window")
            .row(GToggle::new("start", "Open at login", true))
            .row(GToggle::new("dock", "Keep in the dock", false)),
    );
    one(
        "Header, sections, page",
        settings_page(
            frame(640., 360., cx),
            header("Settings"),
            column_of_rows(),
            "general",
            form,
            [],
            gpui::Corners::all(px(tokens::radius::GLASS)),
            cx,
        ),
    )
}

fn sided(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "A column and its page",
        frame(640., 320., cx).child(sided_page(
            column_of_rows(),
            div().flex_1().min_w_0().p(px(24.)).child(text(cx)),
            [],
        )),
    )
}

fn window_page_example(window: &mut Window, cx: &mut App) -> Variants {
    let page = window_page::window_page(
        header("Window"),
        div().p(px(24.)).child(text(cx)),
        window,
        cx,
    );
    one("A whole window", frame(640., 360., cx).child(page))
}
