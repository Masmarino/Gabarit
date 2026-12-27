use crate::kit::*;

const HERE: Level = Level::Atoms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(
        HERE,
        "Badge",
        &["GBadge", "GTone", "GUnreadBadge", "badge::tag"],
        badge,
    ),
    Entry::new(HERE, "Date tile", &["GDateTile"], date_tile),
    Entry::new(HERE, "Dot", &["GDot"], dot),
    Entry::new(HERE, "Group label", &["GGroupLabel"], group_label),
    Entry::new(HERE, "Icon tile", &["GIconTile"], icon_tile),
    Entry::new(HERE, "Key cap", &["GKeyCap"], key_cap),
    Entry::new(HERE, "Logo tile", &["GLogoTile"], logo_tile),
    Entry::new(HERE, "Mention count", &["GMentionCount"], mention_count),
    Entry::new(HERE, "Overlay pill", &["GOverlayPill"], overlay_pill),
    Entry::new(HERE, "Page title", &["GPageTitle"], page_title),
    Entry::new(
        HERE,
        "Progress",
        &["GProgressBar", "GProgressRing"],
        progress_page,
    ),
    Entry::new(HERE, "Pulse", &["GPulseRings", "GSpeakingRing"], pulse_page),
    Entry::new(HERE, "Skeleton", &["GSkeleton"], skeleton_page),
    Entry::new(HERE, "Typing dots", &["GTypingDots"], typing_dots_page),
];

const TONES: [(&str, GTone); 4] = [
    ("Success", GTone::Success),
    ("Warning", GTone::Warning),
    ("Error", GTone::Error),
    ("Info", GTone::Info),
];

fn badge(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    one(
        "Plain",
        row()
            .child(GBadge::new("Article"))
            .child(GBadge::new("Document").icon("file-text")),
    )
    .with(
        "Tones",
        row().children(TONES.map(|(name, tone)| GBadge::new(name).tone(tone))),
    )
    .with(
        "Unread",
        row().children([1, 12, 140].map(GUnreadBadge::new)),
    )
    .with(
        "Tag",
        row().child(badge::tag("Admin", colors.accent, theme::white(1.))),
    )
}

fn date_tile(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Day and number",
        row()
            .child(GDateTile::new("Mon", "12"))
            .child(GDateTile::new("Tue", "13").tint(cx.theme().colors.success)),
    )
}

fn dot(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    one(
        "Color, size and rim",
        row()
            .child(GDot::new())
            .child(GDot::new().size(12.).color(colors.success))
            .child(
                GDot::new()
                    .size(16.)
                    .color(colors.error)
                    .rim(2., colors.surface),
            ),
    )
}

fn group_label(_: &mut Window, _: &mut App) -> Variants {
    one("Plain", GGroupLabel::new("Today")).with("Quiet", GGroupLabel::new("Earlier").quiet())
}

fn icon_tile(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    one(
        "Icons",
        row()
            .child(GIconTile::new("folder"))
            .child(GIconTile::new("calendar").tint(colors.success))
            .child(
                GIconTile::new("bell")
                    .tint(colors.warning)
                    .size(48.)
                    .icon_size(24.),
            ),
    )
    .with("Letters", GIconTile::text("AB").tint(colors.accent))
}

fn key_cap(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Shortcuts",
        row().children(["⌘K", "Esc", "↩"].map(GKeyCap::new)),
    )
}

fn logo_tile(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    one(
        "Initials",
        row()
            .child(GLogoTile::new("GA", colors.accent))
            .child(GLogoTile::new("SW", colors.success).size(56., 14.)),
    )
}

fn mention_count(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Counts",
        row()
            .child(GMentionCount::new("plain", 3))
            .child(GMentionCount::new("accent", 12).accent()),
    )
}

fn overlay_pill(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Over a picture",
        div()
            .p(px(20.))
            .rounded(px(tokens::radius::GLASS))
            .bg(GChartColor::Violet.on(cx))
            .flex()
            .gap(px(12.))
            .child(GOverlayPill::new("Live").icon("circle-fill", cx.theme().colors.error))
            .child(GOverlayPill::new("1:24").compact(true))
            .child(GOverlayPill::new("HD").trailing("caret-down")),
    )
}

fn page_title(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Title and summary",
        GPageTitle::new("Notifications", "What reaches you, and when."),
    )
}

fn progress_page(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    one(
        "Bar",
        column(320.)
            .child(GProgressBar::new("a", 0.25).label("Copy"))
            .child(GProgressBar::new("b", 0.7).height(8.).color(colors.success)),
    )
    .with(
        "Ring",
        row()
            .child(GProgressRing::new("c", 0.35).size(40.))
            .child(
                GProgressRing::new("d", 0.8)
                    .size(56.)
                    .thickness(6.)
                    .color(colors.success),
            )
            .child(GProgressRing::new("e", 0.6).size(56.).glowing()),
    )
}

fn around(ring: impl IntoElement, name: &'static str) -> Div {
    div()
        .relative()
        .size(px(56.))
        .child(ring)
        .child(face(name, 56.))
}

fn pulse_page(_: &mut Window, _: &mut App) -> Variants {
    let place = || {
        div()
            .relative()
            .size(px(96.))
            .flex()
            .items_center()
            .justify_center()
    };
    one(
        "Speaking",
        place().child(around(GSpeakingRing::new("speaking", 56.), "Marie Curie")),
    )
    .with(
        "Calling",
        place().child(around(GPulseRings::new("calling", 56.), "Paul Langevin")),
    )
}

fn skeleton_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "While it loads",
        column(320.)
            .child(GSkeleton::new("title", 20.))
            .child(GSkeleton::new("body", 60.).radius(12.)),
    )
}

fn typing_dots_page(_: &mut Window, _: &mut App) -> Variants {
    one("Plain", GTypingDots::new("Marie is typing")).with(
        "In a bubble",
        GTypingDots::new("Marie is typing").in_bubble(1.),
    )
}
