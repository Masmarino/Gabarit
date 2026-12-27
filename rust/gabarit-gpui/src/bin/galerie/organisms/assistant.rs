use crate::kit::*;

const HERE: Level = Level::Organisms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(
        HERE,
        "Assistant",
        &[
            "GAssistantHeader",
            "GAssistantComposer",
            "GAssistantOffer",
            "GAssistantWelcome",
            "GInstallCard",
        ],
        assistant_page,
    ),
    Entry::new(
        HERE,
        "Floating assistant",
        &["floating_bubble", "GDropDisc", "GPointedPanel"],
        floating,
    ),
];

fn assistant_page(window: &mut Window, cx: &mut App) -> Variants {
    let question = field("question", window, cx, |input| input);
    one(
        "Header",
        column(360.)
            .child(GAssistantHeader::new("Nova", "On this computer").portrait(face("Nova", 32.))),
    )
    .with(
        "Composer",
        column(360.).child(GAssistantComposer::new(question, "Ask something")),
    )
    .with(
        "Welcome",
        column(360.).child(
            GAssistantWelcome::new("Hello", "What can I do for you?")
                .note("Everything stays here."),
        ),
    )
    .with(
        "Offer",
        column(360.).child(GAssistantOffer::new(
            "Turn the assistant on",
            "It takes 2 GB on this computer.",
        )),
    )
    .with(
        "Installing",
        column(360.).child(
            GInstallCard::new("Getting ready", "The assistant is being copied.")
                .progress(Some(GProgressBar::new("install", 0.4)))
                .note(Some("About one minute")),
        ),
    )
}

fn floating(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Bubble",
        frame(320., 90., cx)
            .child(floating_bubble("bubble", 56., None, cx).child(face("Nova", 48.))),
    )
    .with(
        "Where to drop it",
        frame(320., 120., cx)
            .child(GDropDisc::new("far", 90., 60.).icon("x"))
            .child(GDropDisc::new("near", 230., 60.).icon("x").near(true)),
    )
    .with(
        "Pointed panel",
        div().relative().w(px(320.)).h(px(180.)).child(
            GPointedPanel::new("panel", 280., 140.)
                .point(GSide::Bottom, 60.)
                .child(words("Something to say", cx).p(px(20.))),
        ),
    )
}
