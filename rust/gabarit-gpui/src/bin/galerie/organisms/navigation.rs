use crate::kit::*;
use gabarit_gpui::dock::{self, GDropHint};
use gabarit_gpui::navigation_rail::{GPillColors, rail_pill};
use gabarit_gpui::window_header::window_button;

const HERE: Level = Level::Organisms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Dock", &["dock", "GDropHint"], dock_page),
    Entry::new(
        HERE,
        "Navigation rail",
        &[
            "GNavigationRail",
            "GRailButton",
            "GRailSearch",
            "GPillColors",
            "rail_pill",
        ],
        rail,
    ),
    Entry::new(HERE, "Page band", &["GPageBand"], band),
    Entry::new(
        HERE,
        "Window header",
        &["GWindowHeader", "window_button"],
        header,
    ),
];

fn dock_page(_: &mut Window, cx: &mut App) -> Variants {
    let tiles = ["chats-circle", "envelope", "calendar"]
        .into_iter()
        .enumerate()
        .map(|(index, symbol)| {
            dock::tile(("tile", index), index == 0, cx).child(icon(
                symbol,
                px(22.),
                cx.theme().colors.text_primary,
            ))
        });
    let hint = |hint: GDropHint, cx: &App| {
        div()
            .relative()
            .size(px(56.))
            .child(face("Marie Curie", 48.))
            .child(dock::drop_hint(hint, cx))
    };
    one(
        "Tiles",
        dock::dock("dock", "Dock", cx)
            .child(dock::tiles("tiles").children(tiles))
            .child(dock::separator(cx))
            .child(dock::icon_tile("add", "plus", 22., cx)),
    )
    .with(
        "Where a tile would drop",
        row()
            .child(hint(GDropHint::Before, cx))
            .child(hint(GDropHint::After, cx))
            .child(hint(GDropHint::Into, cx)),
    )
}

fn rail(window: &mut Window, cx: &mut App) -> Variants {
    let tab = state("rail", 0usize, window, cx);
    let at = *tab.read(cx);
    let tabs = [
        ("sun", "Today"),
        ("chats-circle", "Messages"),
        ("envelope", "Mail"),
    ];
    let colors = cx.theme().colors;
    one(
        "Live",
        frame(84., 380., cx).child(
            GNavigationRail::new(84., 12.)
                .brand(GDisc::new(40.).color(colors.accent))
                .children(tabs.into_iter().enumerate().map(|(index, (symbol, name))| {
                    let tab = tab.clone();
                    GRailButton::tab(name, symbol, name, at == index)
                        .on_click(move |_, _, cx| put(&tab, index, cx))
                }))
                .bottom(GRailButton::new("settings", "gear-six", "Settings").pip(true)),
        ),
    )
    .with(
        "Search",
        column(220.).child(GRailSearch::new("search", "Search", "⌘K", "Command K")),
    )
    .with(
        "Pill",
        rail_pill(
            "pill",
            "phone",
            "In a call",
            GPillColors {
                ground: colors.success.into(),
                edge: colors.success,
                shade: colors.success,
                ink: theme::white(1.),
            },
            cx,
        ),
    )
}

fn band(_: &mut Window, _: &mut App) -> Variants {
    one(
        "At the top of a page",
        column(560.).child(
            GPageBand::new("bell", "Notifications", "What reaches you, and when.")
                .rounded(tokens::radius::GLASS),
        ),
    )
}

fn header(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Without the window's buttons",
        column(560.).child(
            GWindowHeader::new("Settings")
                .subtitle("Gabarit")
                .icon("gear-six")
                .without_window_buttons()
                .rounded(tokens::radius::GLASS)
                .trailing(GBadge::new("Trailing")),
        ),
    )
    .with(
        "The buttons Windows and Linux draw",
        row()
            .child(
                window_button(
                    "minimize",
                    "Minimize",
                    "window-minimize",
                    gpui::WindowControlArea::Min,
                    cx,
                )
                .h(px(36.)),
            )
            .child(
                window_button(
                    "maximize",
                    "Maximize",
                    "window-maximize",
                    gpui::WindowControlArea::Max,
                    cx,
                )
                .h(px(36.)),
            ),
    )
}
