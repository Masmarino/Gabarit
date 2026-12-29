use crate::kit::*;

const HERE: Level = Level::Molecules;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Banner", &["GBanner"], banner_page),
    Entry::new(HERE, "Empty state", &["GEmptyState"], empty_state_page),
    Entry::new(
        HERE,
        "Floating pill",
        &["GFloatingPill"],
        floating_pill_page,
    ),
    Entry::new(HERE, "Gate", &["GContentGate", "GWelcomeCard"], gate_page),
    Entry::new(HERE, "Notice", &["GNotice"], notice_page),
    Entry::new(HERE, "Step row", &["GStepRow", "GStepState"], step_row_page),
    Entry::new(
        HERE,
        "Suggestion",
        &[
            "GSuggestion",
            "GSuggestionCard",
            "GSuggestionItem",
            "GApprovalCard",
        ],
        suggestion_page,
    ),
    Entry::new(HERE, "Idea", &["GIdea", "GIdeaStyle"], idea_page),
];

const TONES: [(&str, GTone); 4] = [
    ("Your key is saved", GTone::Success),
    ("Your key expires soon", GTone::Warning),
    ("The message was not sent", GTone::Error),
    ("A new version is ready", GTone::Info),
];

fn banner_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Tones",
        column(520.).children(TONES.map(|(title, tone)| GBanner::new(tone, title))),
    )
    .with(
        "With a message and an action",
        column(520.).child(
            GBanner::new(GTone::Warning, "Your key expires soon")
                .message("Renew it before the end of the month.")
                .action(GButton::new("renew", "Renew")),
        ),
    )
}

fn empty_state_page(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "With an action",
        column(420.).child(
            GEmptyState::new("chats-circle", "No message yet", "Write the first one.")
                .action(GButton::new("write", "Write").primary()),
        ),
    )
    .with(
        "Plain",
        column(420.).child(
            GEmptyState::new("magnifying-glass", "Nothing found", "Try another word.")
                .plain(cx.theme().colors.text_discret),
        ),
    )
}

fn floating_pill_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Over a list",
        GFloatingPill::new("new", "3 new messages").icon("arrow-down"),
    )
    .with(
        "Compact",
        GFloatingPill::new("latest", "3 new messages")
            .compact(true)
            .compact_label("Latest message"),
    )
}

fn gate_page(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Before some content",
        frame(420., 280., cx).child(
            GContentGate::new("18", "Reserved for adults", "Confirm your age to go on.")
                .child(GButton::new("go-on", "Go on").primary()),
        ),
    )
    .with(
        "Welcome",
        column(420.).child(
            GWelcomeCard::new("hand", "Welcome", "Say hello to the others.")
                .child(GButton::new("hello", "Say hello")),
        ),
    )
}

fn notice_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Tones",
        column(420.).children(TONES.map(|(text, tone)| GNotice::new(text).tone(tone))),
    )
    .with(
        "Bare and small",
        column(420.)
            .child(GNotice::new("Without a ground").bare())
            .child(GNotice::new("Small").small().icon("info")),
    )
}

fn step_row_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Numbered",
        column(420.)
            .child(GStepRow::numbered(1, "Open the app on your phone"))
            .child(GStepRow::numbered(2, "Scan the code").detail("It changes every minute.")),
    )
    .with(
        "States",
        column(420.)
            .child(GStepRow::state(GStepState::Done, "Files copied"))
            .child(GStepRow::state(GStepState::Running, "Preparing the app"))
            .child(GStepRow::state(GStepState::Waiting, "Opening it"))
            .child(GStepRow::state(
                GStepState::Skipped,
                "Shortcut on the desktop",
            )),
    )
}

fn suggestion_page(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "One thing to accept",
        column(420.)
            .child(
                GSuggestion::new("event", "Lunch with Marie", "Tomorrow at 12:30")
                    .icon("calendar")
                    .on_accept(|_, _, _| {})
                    .on_dismiss("Dismiss", |_, _, _| {}),
            )
            .child(
                GSuggestion::new("done", "Lunch with Marie", "Tomorrow at 12:30")
                    .icon("calendar")
                    .done(true)
                    .on_undo("Undo", |_, _, _| {}),
            ),
    )
    .with(
        "Several",
        column(420.).child(
            GSuggestionCard::new("several", "From this message")
                .icon("sparkle")
                .child(
                    GSuggestionItem::new("call", "Call Paul")
                        .icon(Some("phone"))
                        .detail(Some("Today"))
                        .on_click("Add", |_, _, _| {}),
                )
                .child(GSuggestionItem::new("buy", "Buy bread").accepted(true)),
        ),
    )
    .with(
        "Approval",
        column(420.).child(
            GApprovalCard::new("Send this message to Marie?")
                .child(
                    row()
                        .child(GButton::new("yes", "Send").primary())
                        .child(GButton::new("no", "Cancel")),
                )
                .child(words("Nothing leaves before you accept.", cx)),
        ),
    )
}

fn idea_page(_: &mut Window, _: &mut App) -> Variants {
    let styles = [
        ("Card", GIdeaStyle::Card),
        ("Row", GIdeaStyle::Row),
        ("Pill", GIdeaStyle::Pill),
    ];
    styles
        .into_iter()
        .fold(Variants::default(), |shown, (name, style)| {
            shown.with(
                name,
                div().max_w(px(260.)).child(
                    GIdea::new(name, "Summarise my day")
                        .icon("sparkle")
                        .style(style),
                ),
            )
        })
}
