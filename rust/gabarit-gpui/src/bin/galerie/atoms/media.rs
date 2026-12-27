use crate::kit::*;

const HERE: Level = Level::Atoms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Artwork", &["GArtwork"], artwork_page),
    Entry::new(HERE, "Avatar", &["GAvatar", "GPresence"], avatar_page),
    Entry::new(HERE, "Equalizer", &["GEqualizer"], equalizer_page),
    Entry::new(HERE, "QR code", &["GQrCode"], qr_code_page),
    Entry::new(HERE, "Waveform", &["GWaveform"], waveform_page),
];

fn artwork_page(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Shapes",
        row()
            .child(GArtwork::new(72., "music-note"))
            .child(artwork(72.))
            .child(artwork(72.).round(true))
            .child(artwork(72.).radius(20.).rim(Some(cx.theme().colors.accent))),
    )
}

fn avatar_page(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    let presences = [
        ("Marie Curie", GPresence::Online),
        ("Paul Langevin", GPresence::Away),
        ("Irène Joliot", GPresence::Busy),
        ("Pierre Curie", GPresence::Offline),
    ];
    one(
        "Sizes",
        row().children([24., 36., 48., 72.].map(|size| face("Marie Curie", size))),
    )
    .with(
        "Presence",
        row().children(presences.map(|(name, presence)| face(name, 48.).presence(Some(presence)))),
    )
    .with(
        "Unread and ring",
        row()
            .child(face("Marie Curie", 48.).unread(4))
            .child(face("Paul Langevin", 48.).ring(colors.accent)),
    )
    .with(
        "Two people",
        avatar::pair(
            face("Marie Curie", avatar::pair_size(56.)),
            face("Paul Langevin", avatar::pair_size(56.)),
            56.,
        ),
    )
}

fn equalizer_page(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Two moments",
        row()
            .child(GEqualizer::new(0.4))
            .child(GEqualizer::new(1.3).color(cx.theme().colors.accent)),
    )
}

fn qr_code_page(_: &mut Window, _: &mut App) -> Variants {
    let width = 21;
    let modules = (0..width * width)
        .map(|at| {
            let (x, y) = (at % width, at / width);
            (x * 7 + y * 3 + x * y) % 5 < 2
        })
        .collect();
    one(
        "Sample modules, not a code to scan",
        GQrCode::new(modules, width).size(160.),
    )
}

fn waveform_page(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    one("At rest", column(280.).child(GWaveform::new(levels(48)))).with(
        "Half played",
        column(280.).child(
            GWaveform::new(levels(48))
                .progress(Some(0.5))
                .colors(colors.accent, colors.track),
        ),
    )
}
