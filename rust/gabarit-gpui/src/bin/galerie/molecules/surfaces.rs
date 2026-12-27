use crate::kit::*;

const HERE: Level = Level::Molecules;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Card", &["GCard", "GPane"], card),
    Entry::new(HERE, "Glass panel", &["GGlass", "GLiquidGlass"], glass),
];

fn card(_: &mut Window, cx: &mut App) -> Variants {
    let sized = |cx: &App| GCard::new(cx).w(px(220.)).p(px(16.));
    one(
        "Plain and edged",
        row().child(sized(cx).child(words("A card", cx))).child(
            sized(cx)
                .edged(cx.theme().colors.accent)
                .child(words("With its edge", cx)),
        ),
    )
    .with(
        "Pane",
        GPane::new(cx)
            .w(px(320.))
            .h(px(100.))
            .p(px(16.))
            .child(words("Half of a page", cx)),
    )
}

fn glass(_: &mut Window, cx: &mut App) -> Variants {
    let filled = |name: &'static str, cx: &App| words(name, cx).p(px(24.));
    one(
        "Content",
        row()
            .child(GGlass::thin().child(filled("Thin", cx)))
            .child(GGlass::regular().child(filled("Regular", cx)))
            .child(GGlass::thick().child(filled("Thick", cx))),
    )
    .with(
        "Liquid",
        GLiquidGlass::new().child(filled("What commands", cx)),
    )
}
