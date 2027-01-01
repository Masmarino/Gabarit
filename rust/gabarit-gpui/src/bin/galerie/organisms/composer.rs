use crate::kit::*;

const HERE: Level = Level::Organisms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(
        HERE,
        "Composer",
        &[
            "GComposer",
            "GComposerField",
            "GComposerContext",
            "GComposerHint",
        ],
        composer_page,
    ),
    Entry::new(HERE, "Attachment", &["GAttachment"], attachment),
    Entry::new(
        HERE,
        "Closed composer",
        &["GComposerClosed", "GComposerGate"],
        closed,
    ),
    Entry::new(
        HERE,
        "Completion",
        &["GCompletion", "GCompletionList"],
        completion,
    ),
    Entry::new(
        HERE,
        "Emoji picker",
        &[
            "GPickerTabs",
            "GPickerChoices",
            "GPickerRailItem",
            "GPickerSection",
            "GPickerCell",
            "GPickerMore",
            "GPickerEmpty",
            "GPickerFoot",
        ],
        picker,
    ),
    Entry::new(
        HERE,
        "Reactions",
        &[
            "GReactionCluster",
            "GReaction",
            "GReactionRow",
            "GEmojiCell",
            "GEmojiSection",
        ],
        reactions,
    ),
    Entry::new(
        HERE,
        "Soundboard",
        &["GSoundboard", "GSoundTile", "GOffer"],
        soundboard_page,
    ),
];

const EMOJIS: [&str; 6] = ["👍", "❤️", "😂", "🎉", "😮", "🙏"];

fn emoji(text: &'static str, size: f32) -> Div {
    div().text_size(px(size)).child(text)
}

fn composer_page(window: &mut Window, cx: &mut App) -> Variants {
    let message = field("message", window, cx, |input| {
        input.multi_line(1, 5).placeholder("Write a message")
    });
    let answer = field("answer", window, cx, |input| {
        input.multi_line(1, 5).with_text("On my way")
    });
    let send = |id: &'static str| GIconButton::new(id, "paper-plane-tilt", "Send");
    one(
        "Plain",
        column(480.).child(
            GComposer::new()
                .child(
                    GIconButton::new("join", "plus", "Attach")
                        .size(40.)
                        .floating(),
                )
                .child(GComposerField::new(message, 40., tokens::radius::ROW))
                .child(send("send")),
        ),
    )
    .with(
        "Answering",
        column(480.)
            .child(
                GComposerContext::new(
                    "reply",
                    "arrow-bend-up-left",
                    "Answer to Marie",
                    words("The samples are ready.", cx),
                )
                .on_cancel("Cancel", |_, _, _| {}),
            )
            .child(
                GComposer::new()
                    .child(GComposerField::new(answer, 40., tokens::radius::ROW))
                    .child(send("send-answer")),
            ),
    )
    .with(
        "Hints",
        column(480.)
            .child(GComposerHint::new("info", "Marie is not notified at night"))
            .child(
                GComposerHint::new("warning", "This message is long")
                    .color(cx.theme().colors.warning)
                    .strong(true),
            ),
    )
}

fn attachment(_: &mut Window, _: &mut App) -> Variants {
    one(
        "To send",
        row()
            .child(
                GAttachment::new("pdf", "file-pdf", "Report.pdf", "1.2 MB")
                    .on_remove("Remove", |_, _, _| {}),
            )
            .child(GAttachment::new("text", "file-text", "Notes.txt", "4 KB")),
    )
}

fn closed(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Closed",
        column(480.).child(GComposerClosed::new("Only the team writes here").icon("lock")),
    )
    .with(
        "Behind a gate",
        column(480.).child(
            GComposerGate::new("shield-check", "Read the rules first", "It takes a minute")
                .child(GButton::new("rules", "Read").primary()),
        ),
    )
}

fn completion(_: &mut Window, _: &mut App) -> Variants {
    one(
        "People",
        column(320.).child(GCompletionList::new(
            "Members",
            vec![
                GCompletion::new("marie", face("Marie Curie", 24.), "Marie Curie")
                    .detail(Some("marie"))
                    .chosen(true),
                GCompletion::new("paul", face("Paul Langevin", 24.), "Paul Langevin")
                    .detail(Some("paul")),
            ],
        )),
    )
}

fn picker(window: &mut Window, cx: &mut App) -> Variants {
    let tab = state("picker-tab", 0usize, window, cx);
    let shown = *tab.read(cx);
    let pick = tab.clone();
    let cells = EMOJIS.into_iter().enumerate().map(|(index, text)| {
        GPickerCell::new(("emoji", index), text, 1.)
            .size(px(40.))
            .chosen(index == 1)
            .child(emoji(text, 22.))
    });
    one(
        "Tabs",
        column(360.)
            .child(
                GPickerTabs::new("tabs", shown, move |index, _, cx| put(&pick, index, cx))
                    .tab("smiley", "Emojis")
                    .tab("sticker", "Stickers")
                    .tab("image", "GIFs"),
            )
            .child(
                GPickerChoices::new("choices", shown.min(1), move |index, _, cx| {
                    put(&tab, index, cx)
                })
                .choice("clock", "Recent")
                .choice("star", "Favourites"),
            ),
    )
    .with(
        "Section and cells",
        column(360.)
            .child(GPickerSection::new("Smileys", 1.).count(Some(6)))
            .child(div().flex().gap(px(4.)).children(cells))
            .child(GPickerMore::new("more", "Show more", 1., |_, _, _| {})),
    )
    .with(
        "Rail",
        row()
            .child(GPickerRailItem::new(
                "rail-seen",
                "Seen",
                true,
                emoji("😀", 20.),
            ))
            .child(GPickerRailItem::new(
                "rail",
                "Not seen",
                false,
                emoji("🐱", 20.),
            )),
    )
    .with(
        "Nothing",
        column(360.).child(GPickerEmpty::new(
            "magnifying-glass",
            "Nothing found",
            "Try another word.",
            1.,
        )),
    )
    .with(
        "Foot",
        column(360.)
            .child(GPickerFoot::shown(
                Some(emoji("👍", 20.).into_any_element()),
                "Thumbs up",
                "Unicode",
                1.,
            ))
            .child(GPickerFoot::hint("Point at an emoji to see its name", 1.)),
    )
}

fn reactions(_: &mut Window, cx: &mut App) -> Variants {
    let reaction = |text: &'static str, mine: bool| GReaction {
        key: text.into(),
        picture: emoji(text, 13.).into_any_element(),
        mine,
        fresh: false,
    };
    let cells = EMOJIS
        .map(|text| GEmojiCell::new(text, text, emoji(text, 22.)))
        .into_iter()
        .collect();
    one(
        "Under a message",
        row()
            .gap(px(110.))
            .child(reacted(
                GReactionCluster::new(
                    "others",
                    "Two reactions",
                    false,
                    vec![reaction("👍", false), reaction("❤️", false)],
                ),
                cx,
            ))
            .child(reacted(
                GReactionCluster::new("mine", "Your reaction", true, vec![reaction("🎉", true)]),
                cx,
            )),
    )
    .with(
        "Choices",
        column(360.).child(GEmojiSection::new("Recent", cells)),
    )
    .with(
        "Who reacted",
        column(360.).child(
            GReactionRow::new(face("Marie Curie", 32.), "Marie Curie", emoji("👍", 18.))
                .detail(Some("10:24")),
        ),
    )
}

/// A message, with its reactions hung from its corner.
fn reacted(cluster: GReactionCluster, cx: &App) -> Div {
    div()
        .relative()
        .mt(px(20.))
        .child(GChatBubble::new(GBubbleSide::Other).child(words("The samples are ready.", cx)))
        .child(cluster)
}

fn soundboard_page(_: &mut Window, _: &mut App) -> Variants {
    let tile = |name: &'static str, picture: &'static str| {
        GSoundTile::new(name, name, emoji(picture, 20.))
    };
    one(
        "Sounds",
        column(420.).child(
            GSoundboard::new("sounds", "No sound yet")
                .section("Laboratory")
                .tile(tile("Applause", "👏"))
                .tile(tile("Bell", "🔔"))
                .tile(tile("Drum", "🥁")),
        ),
    )
    .with(
        "Empty",
        column(420.).child(GSoundboard::new("silent", "No sound yet")),
    )
    .with("Offer", GOffer::new("offer", "plus", "Add a sound"))
}
