use crate::kit::*;
use gabarit_gpui::option_tile::{option_cell, option_icon, preview_tile};

const HERE: Level = Level::Molecules;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Chip", &["GChip", "GChipStyle"], chip_page),
    Entry::new(HERE, "Glass tabs", &["GGlassTabs"], glass_tabs_page),
    Entry::new(HERE, "Navigation tabs", &["GNavTabs"], nav_tabs_page),
    Entry::new(
        HERE,
        "Option tile",
        &["GOptionTile", "GOptionDisc", "GOptionPill", "GOptionRow"],
        option_page,
    ),
    Entry::new(HERE, "Picker", &["GPicker"], picker_page),
    Entry::new(
        HERE,
        "Stage controls",
        &[
            "GStageButton",
            "GStageTabs",
            "GStagePill",
            "GStageSwitch",
            "GStageTone",
        ],
        stage_controls_page,
    ),
];

fn chip_page(window: &mut Window, cx: &mut App) -> Variants {
    let on = state("chip", true, window, cx);
    let selected = *on.read(cx);
    let styles = [
        ("Plain", GChipStyle::Plain),
        ("Tinted", GChipStyle::Tinted),
        ("Filled", GChipStyle::Filled),
        ("Outlined", GChipStyle::Outlined),
    ];
    one(
        "Styles",
        row().children(styles.map(|(name, style)| GChip::new(name, name).style(style))),
    )
    .with(
        "Live",
        GChip::new("live", "Unread only")
            .selected(selected)
            .on_click(move |_, _, cx| put(&on, !selected, cx)),
    )
    .with(
        "With an icon, a dot, a cross",
        row()
            .child(GChip::new("icon", "Photos").icon("image"))
            .child(GChip::new("dot", "Work").dot(cx.theme().colors.success))
            .child(GChip::new("cross", "Marie").on_remove("Remove Marie", |_, _, _| {}))
            .child(GChip::new("small", "Small").small()),
    )
}

fn glass_tabs_page(window: &mut Window, cx: &mut App) -> Variants {
    let tab = state("glass-tabs", 0usize, window, cx);
    let shown = *tab.read(cx);
    one(
        "Live",
        GGlassTabs::new("live", ["Day", "Week", "Month"], shown).on_change(set(&tab)),
    )
    .with(
        "Dense",
        GGlassTabs::new("dense", ["Day", "Week", "Month"], 1).dense(),
    )
    .with(
        "With icons",
        column(200.).child(
            GGlassTabs::new("icons", ["List", "Grid"], 0).icons(["list-bullets", "squares-four"]),
        ),
    )
}

fn nav_tabs_page(window: &mut Window, cx: &mut App) -> Variants {
    let tab = state("nav-tabs", 0usize, window, cx);
    let shown = *tab.read(cx);
    let names = ["Overview", "Members", "Roles"];
    one(
        "Live",
        GNavTabs::new("live", names, shown).on_change(set(&tab)),
    )
    .with(
        "Separated",
        GNavTabs::new("separated", names, 1).separated(),
    )
}

fn option_page(window: &mut Window, cx: &mut App) -> Variants {
    let chosen = state("option", 0usize, window, cx);
    let at = *chosen.read(cx);
    let colors = cx.theme().colors;
    let pick = |index: usize| {
        let chosen = chosen.clone();
        move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| put(&chosen, index, cx)
    };
    let drawing = |color: Hsla| {
        div()
            .w_full()
            .h(px(48.))
            .rounded(px(tokens::radius::MD))
            .bg(color)
    };
    let tints = [colors.accent, colors.success, colors.warning];
    let tiles = tints.into_iter().enumerate().map(|(index, tint)| {
        GOptionTile::new(
            ("tile", index),
            format!("Style {index}"),
            at == index,
            drawing(tint),
        )
        .locked((index == 2).then_some("Later"))
        .on_click(pick(index))
    });
    let discs = tints.into_iter().enumerate().map(|(index, tint)| {
        GOptionDisc::new(
            ("disc", index),
            format!("Color {index}"),
            at == index,
            GDisc::new(32.).color(tint),
        )
        .on_click(pick(index))
    });
    one(
        "Tiles",
        div().flex().gap(px(12.)).w(px(420.)).children(tiles),
    )
    .with("Discs", row().children(discs))
    .with(
        "Pills",
        row().children(
            ["Small", "Medium", "Large"]
                .into_iter()
                .enumerate()
                .map(|(index, name)| {
                    GOptionPill::new(name, name, at == index).on_click(pick(index))
                }),
        ),
    )
    .with(
        "Rows",
        column(320.).children(
            ["First", "Second"]
                .into_iter()
                .enumerate()
                .map(|(index, name)| {
                    GOptionRow::new(name, name, at == index).on_click(pick(index))
                }),
        ),
    )
    .with(
        "Cells",
        row()
            .child(option_icon(
                "option-icon",
                "Star",
                "star",
                colors.accent,
                true,
                cx,
            ))
            .child(option_cell("option-cell", "Cell", false, cx).child(words("A", cx)))
            .child(preview_tile(
                "option-preview",
                "Preview",
                colors.accent,
                true,
                true,
                cx,
            )),
    )
}

fn picker_page(window: &mut Window, cx: &mut App) -> Variants {
    let choice = state("picker", 1usize, window, cx);
    let shown = *choice.read(cx);
    let names = ["Small", "Medium", "Large"];
    let picker =
        |id: &'static str| GPicker::new(id, "Text size", names, shown).on_change(set(&choice));
    one(
        "Menu",
        column(360.).child(picker("menu").detail("In every window.")),
    )
    .with("Chips", column(360.).child(picker("chips").chips()))
    .with("Disabled", column(360.).child(picker("off").disabled(true)))
}

fn stage_controls_page(window: &mut Window, cx: &mut App) -> Variants {
    let tab = state("stage-tab", 0usize, window, cx);
    let shown = *tab.read(cx);
    let stage = || {
        div()
            .p(px(20.))
            .rounded(px(tokens::radius::GLASS))
            .bg(stage::ground())
            .flex()
            .flex_wrap()
            .gap(px(12.))
    };
    one(
        "Buttons",
        stage()
            .child(GStageButton::new("neutral", "microphone", "Mute"))
            .child(GStageButton::new("go", "phone", "Join").tone(GStageTone::Go))
            .child(GStageButton::new("stop", "phone-disconnect", "Leave").tone(GStageTone::Stop)),
    )
    .with(
        "Tabs",
        stage().child(GStageTabs::new(
            vec![
                ("monitor", "Screens".into()),
                ("app-window", "Windows".into()),
            ],
            shown,
            move |index, _, cx| put(&tab, index, cx),
        )),
    )
    .with(
        "Pills and switch",
        stage()
            .child(GStagePill::new("sharp", "monitor", "Sharp", true))
            .child(GStagePill::new("smooth", "video-camera", "Smooth", false))
            .child(GStageSwitch::new(
                "sound",
                "speaker-high",
                "Share the sound",
                "What the computer plays",
                true,
            )),
    )
}
