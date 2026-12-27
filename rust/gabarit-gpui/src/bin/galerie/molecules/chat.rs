use crate::kit::*;
use gabarit_gpui::hover_actions::{hover_actions, raised_actions};

const HERE: Level = Level::Molecules;

pub const ENTRIES: &[Entry] = &[
    Entry::new(
        HERE,
        "Chat bubble",
        &[
            "GChatBubble",
            "GBubbleItem",
            "GBubbleInk",
            "GBubbleSide",
            "GVoiceNote",
            "GLinkPreview",
            "chat_bubble",
        ],
        bubble,
    ),
    Entry::new(HERE, "Chat line", &["GChatLine"], chat_line_page),
    Entry::new(
        HERE,
        "Hover actions",
        &["hover_actions"],
        hover_actions_page,
    ),
    Entry::new(HERE, "Message row", &["GMessageRow"], message_row_page),
    Entry::new(HERE, "Quote", &["GQuote"], quote_page),
    Entry::new(HERE, "Thread line", &["GThreadLine"], thread_line_page),
    Entry::new(HERE, "Transcript", &["GTranscriptEntry"], transcript_page),
    Entry::new(
        HERE,
        "Typing bubble",
        &["GTypingBubble"],
        typing_bubble_page,
    ),
    Entry::new(
        HERE,
        "Voice overlay",
        &["GVoiceOverlayRow"],
        voice_overlay_page,
    ),
];

fn sides(cx: &App) -> [(&'static str, GBubbleSide); 2] {
    [
        ("Mine", GBubbleSide::Mine(cx.theme().colors.accent)),
        ("Someone else's", GBubbleSide::Other),
    ]
}

fn bubble(_: &mut Window, cx: &mut App) -> Variants {
    let mut shown = Variants::default();
    for (name, side) in sides(cx) {
        let ink = GBubbleInk::of(side, cx);
        let said = |text: &'static str| div().text_color(ink.text).child(text);
        shown =
            shown
                .with(
                    format!("{name}: words"),
                    column(300.)
                        .items_start()
                        .child(GChatBubble::new(side).child(said("Did it arrive?")))
                        .child(
                            GChatBubble::new(side)
                                .last(true)
                                .child(said("Nothing is lost.")),
                        ),
                )
                .with(
                    format!("{name}: voice, link, file"),
                    column(300.)
                        .items_start()
                        .child(GChatBubble::new(side).child(
                            GVoiceNote::new(side, levels(32), "0:14").playing(true, Some(0.4)),
                        ))
                        .child(GChatBubble::new(side).child(GLinkPreview::new(
                            "Gabarit",
                            "A design system for four platforms.",
                            "example.org",
                            ink,
                        )))
                        .child(GChatBubble::new(side).child(
                            GBubbleItem::new("Report.pdf", "1.2 MB", ink).leading(icon(
                                "file-pdf",
                                px(22.),
                                ink.text,
                            )),
                        )),
                );
    }
    shown
}

fn chat_line_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "A talk with an assistant",
        column(420.)
            .child(GChatLine::asked("What is on today?"))
            .child(
                GChatLine::answered("Two meetings, then the afternoon is free.")
                    .avatar(face("Nova", 24.)),
            )
            .child(GChatLine::notice("The answer was cut short.")),
    )
}

fn hover_actions_page(_: &mut Window, cx: &mut App) -> Variants {
    let actions = |bar: Div, key: &'static str| {
        bar.child(GIconButton::new(
            SharedString::from(format!("{key}-reply")),
            "arrow-bend-up-left",
            "Reply",
        ))
        .child(GIconButton::new(
            SharedString::from(format!("{key}-more")),
            "dots-three",
            "More",
        ))
    };
    let line = |key: &'static str, bar: Div, cx: &App| {
        div()
            .id(key)
            .group(key)
            .relative()
            .w(px(420.))
            .p(px(16.))
            .child(words("Point here", cx))
            .child(actions(bar, key))
    };
    one("On a line", line("plain", hover_actions("plain", cx), cx)).with(
        "Raised above it",
        line("raised", raised_actions("raised", cx), cx),
    )
}

fn message_row_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Two authors, the second message grouped",
        column(460.)
            .child(GMessageRow::new(
                0,
                "Marie Curie",
                "10:24",
                "The samples are ready.",
            ))
            .child(
                GMessageRow::new(1, "Marie Curie", "10:25", "I leave them on the bench.")
                    .grouped(true),
            )
            .child(GMessageRow::new(2, "Paul Langevin", "10:31", "On my way.")),
    )
}

fn quote_page(_: &mut Window, cx: &mut App) -> Variants {
    let mut shown = Variants::default();
    for (name, side) in sides(cx) {
        let ink = GBubbleInk::of(side, cx);
        shown = shown.with(
            name,
            GChatBubble::new(side)
                .child(GQuote::new(name, "Marie Curie", ink).text("The samples are ready."))
                .child(div().text_color(ink.text).child("Thank you")),
        );
    }
    shown
}

fn thread_line_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "States",
        column(460.)
            .child(GThreadLine::new("phone", "Call ended", "12 minutes"))
            .child(
                GThreadLine::new("warning-circle", "Not sent", "No network")
                    .failed(true)
                    .action("retry", "Retry", |_, _, _| {}),
            ),
    )
}

fn transcript_page(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Two speakers",
        column(420.)
            .child(GTranscriptEntry::new("You", true).child(words("Shall we start?", cx)))
            .child(
                GTranscriptEntry::new("Marie", false).child(words("Yes, everyone is here.", cx)),
            ),
    )
}

fn typing_bubble_page(_: &mut Window, _: &mut App) -> Variants {
    one("Someone writes", GTypingBubble::new("Marie"))
}

fn voice_overlay_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Over a game",
        column(220.)
            .child(
                GVoiceOverlayRow::new("Marie Curie", face("Marie Curie", 28.), 36.).speaking(true),
            )
            .child(
                GVoiceOverlayRow::new("Paul Langevin", face("Paul Langevin", 28.), 36.).muted(true),
            ),
    )
}
