use crate::kit::*;
use gabarit_gpui::search_result::found;
use gabarit_gpui::{address_token, strip};

const HERE: Level = Level::Molecules;

pub const ENTRIES: &[Entry] = &[
    Entry::new(
        HERE,
        "Address token",
        &["GAddressToken", "address_list", "address_row"],
        address_page,
    ),
    Entry::new(HERE, "Back button", &["GBackButton"], back_button_page),
    Entry::new(HERE, "Bar pill", &["GBarPill"], bar_pill_page),
    Entry::new(HERE, "Bar title", &["GBarTitle"], bar_title_page),
    Entry::new(HERE, "Card row", &["GCardRow"], card_row_page),
    Entry::new(HERE, "Code grid", &["GCodeGrid"], code_grid_page),
    Entry::new(
        HERE,
        "Disclosure header",
        &["GDisclosureHeader", "GSidebarLabel"],
        disclosure_page,
    ),
    Entry::new(
        HERE,
        "Form rows",
        &["GFormRowButton", "GLabeledContent"],
        form_rows_page,
    ),
    Entry::new(HERE, "Menu row", &["GMenuRow"], menu_row_page),
    Entry::new(HERE, "Rail item", &["GRailItem"], rail_item_page),
    Entry::new(
        HERE,
        "Row action",
        &["GRowAction", "GSettingRow"],
        row_action_page,
    ),
    Entry::new(
        HERE,
        "Search field",
        &["GSearchField", "search_bar"],
        search_field_page,
    ),
    Entry::new(
        HERE,
        "Search result",
        &["GSearchResult", "GSuggestionRow"],
        search_result_page,
    ),
    Entry::new(
        HERE,
        "Section header",
        &["GSectionHeader", "GSelectionBar"],
        section_header_page,
    ),
    Entry::new(HERE, "Sidebar row", &["GSidebarRow"], sidebar_row_page),
    Entry::new(HERE, "Strip", &["strip"], strip_page),
    Entry::new(HERE, "Tag preview", &["GTagPreview"], tag_preview_page),
];

fn address_page(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Tokens",
        row()
            .child(GAddressToken::new("marie", "Marie Curie").address(Some("marie@example.org")))
            .child(GAddressToken::new("wrong", "marie@").valid(false)),
    )
    .with(
        "List",
        address_token::address_list(cx)
            .relative()
            .w(px(320.))
            .child(address_token::address_row(
                "row",
                face("Marie Curie", 28.),
                "Marie Curie",
                "marie@example.org",
                cx,
            )),
    )
}

fn back_button_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "With the name of the page before",
        GBackButton::new("back", "Settings"),
    )
}

fn bar_pill_page(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    one(
        "Sizes",
        row()
            .child(GBarPill::new("pill", "cloud-sun", "18°", colors.accent))
            .child(GBarPill::new("large", "phone", "In a call", colors.success).large())
            .child(GBarPill::new("compact", "bell", "4", colors.warning).compact(true)),
    )
}

fn bar_title_page(_: &mut Window, _: &mut App) -> Variants {
    one("Plain", GBarTitle::new("Messages"))
        .with(
            "With a subtitle",
            GBarTitle::new("Messages").subtitle("2 unread"),
        )
        .with("In a sheet", GBarTitle::new("Messages").in_sheet())
}

fn card_row_page(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    one(
        "In a card",
        GCard::new(cx).w(px(420.)).p(px(16.)).child(
            column(388.)
                .child(
                    GCardRow::new("bread", "Buy bread")
                        .leading(GCheckCircle::new("todo", "To do", false)),
                )
                .child(
                    GCardRow::new("call", "Call Paul")
                        .done(true)
                        .leading(GCheckCircle::new("done", "Done", true)),
                )
                .child(
                    GCardRow::new("meeting", "Meeting")
                        .strong()
                        .detail("in 5 min", colors.warning),
                ),
        ),
    )
}

fn code_grid_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Words",
        column(420.).child(GCodeGrid::words([
            "river", "lamp", "stone", "green", "window", "paper",
        ])),
    )
    .with(
        "Groups",
        column(420.).child(GCodeGrid::groups([
            "41822", "90316", "77204", "15538", "62091", "34870",
        ])),
    )
}

fn disclosure_page(window: &mut Window, cx: &mut App) -> Variants {
    let open = state("disclosure", true, window, cx);
    let shown = *open.read(cx);
    one(
        "Live",
        column(260.)
            .child(
                GDisclosureHeader::new("live", "Text channels", shown)
                    .on_click(move |_, _, cx| put(&open, !shown, cx)),
            )
            .children(shown.then(|| words("What it holds", cx).pl(px(24.)))),
    )
    .with("Label", GSidebarLabel::new("Favourites"))
}

fn form_rows_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Title and value",
        column(420.).child(GLabeledContent::new("Version", GBadge::new("Up to date"))),
    )
    .with(
        "Buttons",
        column(420.)
            .child(GFormRowButton::new("export", "Export my data").icon("export"))
            .child(
                GFormRowButton::new("remove", "Delete my account")
                    .icon("trash")
                    .destructive(),
            )
            .child(GFormRowButton::new("off", "Disabled").disabled(true)),
    )
}

fn menu_row_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Opens a page",
        column(420.)
            .child(
                GMenuRow::new("sound", "Sounds")
                    .icon("speaker-high")
                    .value("On"),
            )
            .child(GMenuRow::new("privacy", "Privacy").icon("lock")),
    )
}

fn rail_item_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Rest, current, unread, hover",
        row()
            .child(GRailItem::new("today", "Today", "sun", false))
            .child(GRailItem::new("messages", "Messages", "chats-circle", true))
            .child(GRailItem::new("mail", "Mail", "envelope", false).badge(4))
            .child(GRailItem::new("notes", "Notes", "note", false).preview(Some(GPointer::Hover))),
    )
}

fn row_action_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Actions",
        row()
            .child(GRowAction::new("edit", "pencil-simple", "Edit"))
            .child(GRowAction::new("delete", "trash", "Delete").destructive(true))
            .child(GRowAction::new("off", "lock", "Lock").disabled(true)),
    )
    .with(
        "A setting",
        column(420.).child(
            GSettingRow::new("microphone", "Microphone")
                .detail("The one of this computer")
                .trailing(GButton::new("change", "Change")),
        ),
    )
}

fn search_field_page(window: &mut Window, cx: &mut App) -> Variants {
    let query = field("search", window, cx, |input| input.placeholder("Search"));
    let filled = field("search-filled", window, cx, |input| {
        input.with_text("Marie")
    });
    let clear = filled.clone();
    one(
        "Empty",
        column(320.).child(GSearchField::new("empty", query)),
    )
    .with(
        "Filled",
        column(320.).child(
            GSearchField::new("filled", filled).on_clear("Clear", move |_, cx| {
                clear.update(cx, |input, cx| input.set_text("", cx))
            }),
        ),
    )
}

fn search_result_page(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Message",
        column(460.).child(
            GSearchResult::new("message", face("Marie Curie", 32.), "Marie Curie")
                .place(Some("Laboratory"))
                .time(Some("10:24"))
                .excerpt(Some(found("The samples are ready.", &[4..11, 16..21], cx))),
        ),
    )
    .with(
        "Suggestions",
        column(460.)
            .child(
                GSuggestionRow::new("marie", "Marie Curie")
                    .leading(28., face("Marie Curie", 24.))
                    .highlighted(true),
            )
            .child(GSuggestionRow::new("lab", "Laboratory").detail(Some("Community"))),
    )
}

fn section_header_page(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Title and count",
        column(320.)
            .child(GSectionHeader::new("Members").count("12", cx.theme().colors.text_discret)),
    )
    .with(
        "Selection",
        column(420.).child(
            GSelectionBar::new("3 selected").child(GButton::new("remove", "Delete").destructive()),
        ),
    )
}

fn sidebar_row_page(window: &mut Window, cx: &mut App) -> Variants {
    let chosen = state("sidebar", 0usize, window, cx);
    let at = *chosen.read(cx);
    let rows = [
        ("Inbox", "tray"),
        ("Sent", "paper-plane-tilt"),
        ("Trash", "trash"),
    ];
    one(
        "Live",
        column(240.).children(rows.into_iter().enumerate().map(|(index, (name, symbol))| {
            let chosen = chosen.clone();
            GSidebarRow::new(name, name, symbol, at == index)
                .on_click(move |_, _, cx| put(&chosen, index, cx))
        })),
    )
    .with(
        "Detail, subtitle, tree",
        column(240.)
            .child(GSidebarRow::new("detail", "Inbox", "tray", false).detail("12"))
            .child(
                GSidebarRow::new("subtitle", "Work", "folder", false).subtitle("marie@example.org"),
            )
            .child(
                GSidebarRow::new("tree", "Folder", "folder", false)
                    .in_tree()
                    .disclosure(true, |_, _, _| {}),
            )
            .child(
                GSidebarRow::new("child", "Inside", "file-text", false)
                    .in_tree()
                    .indent(16.),
            ),
    )
}

fn strip_page(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Above",
        strip::strip_above(cx)
            .w(px(420.))
            .p(px(12.))
            .child(words("Over the content", cx)),
    )
    .with(
        "Lines of a card",
        GCard::new(cx).w(px(420.)).children((0..3).map(|index| {
            strip::card_line(("line", index), "Line", index, 3, tokens::radius::GLASS, cx)
                .p(px(12.))
                .child(words(format!("Line {}", index + 1), cx))
        })),
    )
}

fn tag_preview_page(_: &mut Window, cx: &mut App) -> Variants {
    one("Letters", GTagPreview::new("GAB", cx.theme().colors.accent))
}
