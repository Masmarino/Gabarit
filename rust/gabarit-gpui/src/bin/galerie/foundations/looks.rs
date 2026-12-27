use crate::kit::*;
use gabarit_gpui::glass::{accent_glass, ink_glass, panel};
use gabarit_gpui::tokens::{radius, spacing, text};

const HERE: Level = Level::Foundations;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Colors", &["GTheme", "GColors", "theme"], colors),
    Entry::new(HERE, "Corners", &["GCorners", "corners"], corners),
    Entry::new(
        HERE,
        "Glass",
        &["GMaterial", "GGlassDensity", "glass"],
        glass,
    ),
    Entry::new(
        HERE,
        "Ground",
        &["GGround", "GGroundPaint", "GBackdrop"],
        ground,
    ),
    Entry::new(HERE, "Icons", &["GAssets", "icon"], icons),
    Entry::new(HERE, "Radius and spacing", &["tokens"], measures),
    Entry::new(HERE, "Relief", &["GPointer", "relief"], relief_page),
    Entry::new(HERE, "Stage", &["stage"], stage_page),
    Entry::new(HERE, "Typography", &["GTextExt"], typography),
];

fn swatch(name: &'static str, color: Hsla, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .w(px(104.))
        .child(
            div()
                .h(px(48.))
                .rounded(px(radius::MD))
                .border_1()
                .border_color(cx.theme().colors.border)
                .bg(color),
        )
        .child(words(name, cx).g_text(text::CAPTION))
}

fn colors(_: &mut Window, cx: &mut App) -> Variants {
    let c = cx.theme().colors;
    let group = |colors: Vec<(&'static str, Hsla)>, cx: &App| {
        row().children(
            colors
                .into_iter()
                .map(|(name, color)| swatch(name, color, cx)),
        )
    };
    one(
        "Surfaces",
        group(
            vec![
                ("background", c.background),
                ("surface", c.surface),
                ("track", c.track),
                ("border", c.border),
            ],
            cx,
        ),
    )
    .with(
        "Text",
        group(
            vec![
                ("text_primary", c.text_primary),
                ("text_secondary", c.text_secondary),
                ("text_discret", c.text_discret),
                ("ink", c.ink),
            ],
            cx,
        ),
    )
    .with(
        "Meaning",
        group(
            vec![
                ("accent", c.accent),
                ("success", c.success),
                ("warning", c.warning),
                ("error", c.error),
            ],
            cx,
        ),
    )
}

fn corners(_: &mut Window, cx: &mut App) -> Variants {
    let accent = cx.theme().colors.accent;
    let joined = (0..3).map(|index| {
        div()
            .size(px(56.))
            .bg(accent)
            .corners(gabarit_gpui::corners::in_row(index, 3, radius::ROW))
    });
    one("In a row", div().flex().gap(px(2.)).children(joined)).with(
        "On one side",
        row()
            .child(
                div()
                    .size(px(56.))
                    .bg(accent)
                    .corners(gabarit_gpui::corners::top(radius::ROW)),
            )
            .child(
                div()
                    .size(px(56.))
                    .bg(accent)
                    .corners(gabarit_gpui::corners::bottom(radius::ROW)),
            ),
    )
}

fn glass(_: &mut Window, cx: &mut App) -> Variants {
    let sample = |material: GMaterial, name: &'static str, cx: &App| {
        panel(material, radius::GLASS, cx)
            .w(px(150.))
            .h(px(90.))
            .flex()
            .items_center()
            .justify_center()
            .child(words(name, cx))
    };
    one(
        "Content, in three densities",
        row()
            .child(sample(GMaterial::content(GGlassDensity::Thin), "thin", cx))
            .child(sample(
                GMaterial::content(GGlassDensity::Regular),
                "regular",
                cx,
            ))
            .child(sample(
                GMaterial::content(GGlassDensity::Thick),
                "thick",
                cx,
            )),
    )
    .with(
        "Liquid, for what commands",
        row()
            .child(sample(GMaterial::liquid(), "liquid", cx))
            .child(sample(GMaterial::liquid_thin(), "liquid thin", cx))
            .child(sample(GMaterial::hollow(), "hollow", cx)),
    )
    .with(
        "Tinted",
        row()
            .child(sample(accent_glass(cx).0, "", cx))
            .child(sample(ink_glass(cx).0, "", cx)),
    )
}

fn ground(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "The window's ground",
        frame(420., 220., cx).child(GGround::new().absolute().top_0().left_0().size_full()),
    )
    .with(
        "Every ground",
        row().children(tokens::grounds::ALL.iter().map(|spec| {
            let color = |at: usize| theme::hsla(spec.stops[at]);
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(GDisc::new(56.).gradient(spec.angle, color(0), color(spec.stops.len() - 1)))
                .child(words(spec.name, cx).g_text(text::CAPTION))
        })),
    )
}

fn icons(_: &mut Window, cx: &mut App) -> Variants {
    let ink = cx.theme().colors.text_primary;
    let sized = |size: f32| icon("sparkle", px(size), ink);
    let names = [
        "bell",
        "calendar",
        "camera",
        "chat-circle",
        "check",
        "clock",
        "copy",
        "envelope",
        "eye",
        "file-text",
        "folder",
        "gear-six",
        "globe",
        "heart",
        "image",
        "key",
        "link",
        "lock",
        "magnifying-glass",
        "microphone",
        "moon",
        "note-pencil",
        "palette",
        "paperclip",
        "phone",
        "play",
        "plus",
        "share-fat",
        "star",
        "sun",
        "trash",
        "user",
        "users",
        "video-camera",
        "x",
    ];
    one("Sizes", row().children([14., 18., 24., 32.].map(sized))).with(
        "A few of them",
        row()
            .gap(px(18.))
            .children(names.into_iter().map(|name| icon(name, px(20.), ink))),
    )
}

fn measures(_: &mut Window, cx: &mut App) -> Variants {
    let accent = cx.theme().colors.accent;
    let radii = [
        ("MD", radius::MD),
        ("ROW", radius::ROW),
        ("GLASS", radius::GLASS),
        ("PILL", radius::PILL),
    ];
    let spaces = [
        ("XS", spacing::XS),
        ("SM", spacing::SM),
        ("MD", spacing::MD),
        ("LG", spacing::LG),
        ("XL", spacing::XL),
    ];
    one(
        "Radius",
        row().children(radii.map(|(name, value)| {
            div()
                .w(px(96.))
                .h(px(56.))
                .rounded(px(value))
                .border_2()
                .border_color(accent)
                .flex()
                .items_center()
                .justify_center()
                .child(words(name, cx))
        })),
    )
    .with(
        "Spacing",
        column(320.).children(spaces.map(|(name, value)| {
            row()
                .child(words(format!("{name} {value}"), cx).w(px(90.)))
                .child(div().h(px(12.)).w(px(value)).bg(accent))
        })),
    )
}

fn relief_page(_: &mut Window, cx: &mut App) -> Variants {
    let card = |cx: &App| {
        relief::card(px(radius::GLASS), cx)
            .w(px(180.))
            .h(px(90.))
            .p(px(16.))
    };
    one("A card", card(cx).child(words("On the ground", cx))).with(
        "Lit by its colour",
        relief::lit_by(
            div()
                .size(px(72.))
                .rounded(px(radius::ROW))
                .bg(cx.theme().colors.accent),
            cx.theme().colors.accent,
        ),
    )
}

fn stage_page(_: &mut Window, cx: &mut App) -> Variants {
    let colors = [
        ("ground", stage::ground()),
        ("bar", stage::bar()),
        ("raised", stage::raised()),
        ("edge", stage::edge()),
        ("ink", stage::ink()),
        ("live", stage::live()),
        ("cut", stage::cut()),
        ("stop_fill", stage::stop_fill()),
    ];
    one(
        "A call's own colours, dark on every ground",
        row().children(colors.map(|(name, color)| swatch(name, color, cx))),
    )
}

fn typography(_: &mut Window, cx: &mut App) -> Variants {
    let styles = [
        ("Large title", text::LARGE_TITLE),
        ("Title", text::TITLE),
        ("Title 2", text::TITLE_2),
        ("Title 3", text::TITLE_3),
        ("Headline", text::HEADLINE),
        ("Body", text::BODY),
        ("Callout", text::CALLOUT),
        ("Subheadline", text::SUBHEADLINE),
        ("Footnote", text::FOOTNOTE),
        ("Caption", text::CAPTION),
    ];
    let ink = cx.theme().colors.text_primary;
    one(
        "Styles",
        column(460.)
            .children(styles.map(|(name, style)| div().g_text(style).text_color(ink).child(name))),
    )
}
