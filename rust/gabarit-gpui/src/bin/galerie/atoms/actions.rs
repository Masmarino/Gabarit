use crate::kit::*;
use gabarit_gpui::tokens::radius;

const HERE: Level = Level::Atoms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Button", &["GButton", "GButtonVariant"], button),
    Entry::new(HERE, "Close button", &["GCloseButton"], close_button),
    Entry::new(HERE, "Glass button", &["GGlassButton"], glass_button),
    Entry::new(HERE, "Icon button", &["GIconButton"], icon_button),
    Entry::new(HERE, "Media button", &["GMediaButton"], media_button),
    Entry::new(HERE, "Pressed surfaces", &["press"], pressed),
    Entry::new(HERE, "Dark surfaces", &["dark"], dark_surfaces),
    Entry::new(HERE, "Text link", &["GTextLink"], text_link),
    Entry::new(HERE, "Tooltip", &["GTooltip"], tooltip),
];

const STATES: [(&str, Option<GPointer>); 3] = [
    ("rest", None),
    ("hover", Some(GPointer::Hover)),
    ("pressed", Some(GPointer::Pressed)),
];

fn button(_: &mut Window, _: &mut App) -> Variants {
    let kinds: [(&'static str, fn(GButton) -> GButton); 5] = [
        ("Secondary", |b| b),
        ("Primary", GButton::primary),
        ("Glass prominent", GButton::glass_prominent),
        ("Ghost", GButton::ghost),
        ("Danger", GButton::danger),
    ];
    let mut shown = one(
        "Variants",
        row().children(kinds.map(|(name, look)| look(GButton::new(name, name)))),
    );
    for (name, look) in kinds {
        let states = STATES.map(|(state, pointer)| {
            look(GButton::new(
                SharedString::from(format!("{name}-{state}")),
                state,
            ))
            .preview(pointer)
        });
        let off = look(GButton::new(
            SharedString::from(format!("{name}-off")),
            "disabled",
        ))
        .disabled(true);
        shown = shown.with(format!("{name}: states"), row().children(states).child(off));
    }
    shown
        .with(
            "With an icon",
            row().child(GButton::new("icon", "Add").icon("plus")).child(
                GButton::new("icon-primary", "Send")
                    .icon("paper-plane-tilt")
                    .primary(),
            ),
        )
        .with(
            "Regular size",
            row()
                .child(GButton::new("regular", "Continue").primary().regular())
                .child(GButton::new("regular-second", "Later").regular()),
        )
        .with(
            "Purpose shown under the pointer",
            row()
                .child(GButton::new("confirms", "Accept").confirms())
                .child(GButton::new("destructive", "Delete").destructive()),
        )
        .with(
            "Full width",
            column(360.).child(
                GButton::new("full", "Create an account")
                    .primary()
                    .full_width(),
            ),
        )
}

fn close_button(_: &mut Window, _: &mut App) -> Variants {
    one(
        "States",
        row().children(
            STATES.map(|(state, pointer)| GCloseButton::new(state).label("Close").preview(pointer)),
        ),
    )
}

fn glass_button(_: &mut Window, _: &mut App) -> Variants {
    one(
        "States",
        row().children(
            STATES.map(|(state, pointer)| GGlassButton::new(state, "plus", "Add").preview(pointer)),
        ),
    )
    .with(
        "Sizes",
        row().children([28., 36., 48.].map(|size| {
            GGlassButton::new(
                SharedString::from(format!("size-{size}")),
                "magnifying-glass",
                "Search",
            )
            .size(size)
        })),
    )
}

fn icon_button(window: &mut Window, cx: &mut App) -> Variants {
    let on = state("icon-button-on", true, window, cx);
    let lit = *on.read(cx);
    one(
        "States",
        row()
            .children(STATES.map(|(state, pointer)| {
                GIconButton::new(state, "pencil-simple", "Edit").preview(pointer)
            }))
            .child(GIconButton::new("off", "pencil-simple", "Edit").disabled(true)),
    )
    .with(
        "Kinds",
        row()
            .child(GIconButton::action("action", "copy", "Copy"))
            .child(GIconButton::new("glass", "sparkle", "Glass").glass())
            .child(GIconButton::new("remove", "trash", "Delete").destructive())
            .child(GIconButton::new("tip", "info", "Its name in a tooltip").tooltip()),
    )
    .with(
        "Toggled",
        GIconButton::new("toggle", "star", "Favourite")
            .toggled(lit)
            .on_click(move |_, _, cx| put(&on, !lit, cx)),
    )
}

fn media_button(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    one(
        "On the ground",
        row()
            .child(GMediaButton::new("plain", "play-fill", "Play"))
            .child(
                GMediaButton::new("large", "pause-fill", "Pause")
                    .size(44., 20.)
                    .colors(colors.accent, theme::white(1.)),
            )
            .child(GMediaButton::new("on", "shuffle", "Shuffle").toggled(true))
            .child(GMediaButton::new("off", "skip-forward-fill", "Next").disabled(true)),
    )
    .with(
        "On something dark",
        dark::card(radius::GLASS).p(px(16.)).child(
            GMediaButton::new("dark", "speaker-high", "Sound")
                .ink(theme::white(1.))
                .on_dark(),
        ),
    )
}

fn pressed(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    let inside = |text: &'static str, cx: &App| words(text, cx).px(px(14.)).py(px(8.));
    one(
        "Row",
        column(280.)
            .child(press::row("row", "Row", radius::ROW, false, cx).child(inside("Row", cx)))
            .child(
                press::row("chosen", "Chosen row", radius::ROW, true, cx)
                    .child(inside("Chosen row", cx)),
            ),
    )
    .with(
        "Button faces",
        row()
            .child(press::bare("bare", "Bare", cx).child(inside("Bare", cx)))
            .child(
                press::filled("filled", "Filled", radius::PILL, colors.track, cx)
                    .child(inside("Filled", cx)),
            )
            .child(press::quiet("quiet", "Quiet", true, cx).child(inside("Quiet", cx)))
            .child(
                press::trigger("trigger", "Trigger", radius::PILL, cx).child(inside("Trigger", cx)),
            )
            .child(press::glass("glass", "Glass", cx).child(inside("Glass", cx))),
    )
}

fn dark_surfaces(_: &mut Window, _: &mut App) -> Variants {
    let ink = dark::colors().text_primary;
    let label = move |text: &'static str| div().px(px(12.)).py(px(6.)).text_color(ink).child(text);
    one(
        "What stays dark on every ground",
        dark::surface(radius::GLASS)
            .p(px(20.))
            .flex()
            .gap(px(12.))
            .child(dark::card(radius::ROW).child(label("Card")))
            .child(dark::pill("pill", "Pill", 32.).child(label("Pill")))
            .child(dark::chip("chip", "Chip", radius::PILL).child(label("Chip")))
            .child(dark::own_bubble().child(label("Bubble"))),
    )
    .with(
        "Fields",
        dark::surface(radius::GLASS)
            .p(px(20.))
            .flex()
            .gap(px(12.))
            .child(dark::field(radius::ROW, false).child(label("At rest")))
            .child(dark::field(radius::ROW, true).child(label("Focused"))),
    )
}

fn text_link(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Links",
        row()
            .child(GTextLink::new("link", "Learn more"))
            .child(GTextLink::new("strong", "Retry").strong())
            .child(GTextLink::new("icon", "Open").icon("arrow-square-out"))
            .child(GTextLink::new("color", "Remove").color(cx.theme().colors.error)),
    )
    .with("Boxed", GTextLink::new("boxed", "Undo").strong().boxed())
}

fn tooltip(window: &mut Window, cx: &mut App) -> Variants {
    let shown = state("tooltip", GTooltip::new("Add someone"), window, cx);
    one("Shown", row().child(shown)).with(
        "On an icon button",
        GIconButton::new("hinted", "user-plus", "Add someone").tooltip(),
    )
}
