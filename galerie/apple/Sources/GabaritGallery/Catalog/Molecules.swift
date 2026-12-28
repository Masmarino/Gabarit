import GabaritApple
import SwiftUI

extension GalleryEntry {
    static var molecules: [GalleryEntry] { choices + rows + titles + emptiness }

    private static var choices: [GalleryEntry] { [
        GalleryEntry("GPicker", .molecules) {
            Variant("Menu") { Live(1) { GPicker("Appearance", selection: $0, options: [(0, "System"), (1, "Light"), (2, "Dark")], detail: "What the app follows.") } }
            Variant("Chips") { Live(1) { GPicker("Size", selection: $0, options: [(0, "Small"), (1, "Medium"), (2, "Large")], style: .chips) } }
            Variant("States") { PointerStates { GPicker("", selection: .constant(1), options: [(1, "Light"), (2, "Dark")]) } }
        },
        GalleryEntry("GSegmentedControl", .molecules) {
            Live("Day") { GSegmentedControl("Period", selection: $0, options: [("Day", "Day"), ("Week", "Week"), ("Month", "Month")]) }
        },
        GalleryEntry("GNavTabs", .molecules) { Live("Overview") { GNavTabs(tabs: ["Overview", "Members", "Roles"], title: { $0 }, selection: $0) } },
        GalleryEntry("GScrollingTabs", .molecules) {
            Live("Profile") { GScrollingTabs(selection: $0, tabs: ["Profile", "Privacy", "Themes", "Sounds"], title: { $0 }, isLocked: { $0 == "Themes" }) }
        },
        GalleryEntry("GSearchField", .molecules) { Live("") { GSearchField(text: $0, prompt: "Search").frame(width: 320) } },
        GalleryEntry("GBarSearchField", .molecules, others: ["gBarSearchPanel"]) { BarSearchSample() },
        GalleryEntry("GSearchBox", .molecules) {
            Variant("Rest") { Live("") { GSearchBox(text: $0, prompt: "Search", clearTitle: "Clear") } }
            Variant("Busy") { Live("Music") { GSearchBox(text: $0, prompt: "Search", isBusy: true, clearTitle: "Clear") } }
        },
        GalleryEntry("GSelectableTile", .molecules, others: ["GNoneTile", "GTileGrid"]) {
            Live("None") { chosen in
                GTileGrid {
                    GSelectableTile("None", isSelected: chosen.wrappedValue == "None") { chosen.wrappedValue = "None" } drawing: { GNoneTile() }
                    ForEach(Samples.people, id: \.self) { name in
                        GSelectableTile(name, isSelected: chosen.wrappedValue == name) { chosen.wrappedValue = name } drawing: { Samples.hue(name) }
                    }
                }
            }
        },
        GalleryEntry("GSelectableLabel", .molecules) {
            Live("Left") { side in
                HStack { ForEach(["Left", "Right"], id: \.self) { name in GSelectableLabel(name, isSelected: side.wrappedValue == name) { side.wrappedValue = name } } }
                    .frame(width: 320)
            }
        },
        GalleryEntry("GSuggestionList", .molecules) {
            Live(0) { chosen in
                GSuggestionList("People", items: Samples.people.enumerated().map { Suggested(id: $0.offset, name: $0.element) }, selected: chosen.wrappedValue) {
                    chosen.wrappedValue = $0.id
                } row: { item in
                    Samples.avatar(item.name, size: 24)
                    Text(item.name).foregroundStyle(.gInk)
                }
            }
        },
        GalleryEntry("GSuggestion", .molecules) {
            Live(false) { done in
                GSuggestion("Add to the calendar", detail: "Dinner, Friday 8 pm", warning: "Another event at that time", symbol: "calendar", isDone: done.wrappedValue,
                            undo: GSuggestionAction("Undo") { done.wrappedValue = false }, dismiss: GSuggestionAction("Dismiss") {}) { done.wrappedValue = true }
                    .fixedSize()
            }
        },
    ] }

    private struct Suggested: Identifiable {
        let id: Int
        let name: String
    }

    private static var rows: [GalleryEntry] { [
        GalleryEntry("GSidebarRow", .molecules, others: ["GSidebarIcon"]) {
            Variant("Rows") {
                VStack(spacing: 2) {
                    GSidebarRow(title: "Profile", symbol: "person.crop.circle", selected: true)
                    GSidebarRow(title: "Notifications", symbol: "bell", selected: false, detail: "12")
                    GSidebarRow(title: "Privacy", symbol: "lock", selected: false, warns: true)
                }
                .frame(width: 240)
            }
            Variant("States") { PointerStates { GSidebarRow(title: "Privacy", symbol: "lock", selected: false).frame(width: 130) } }
            Variant("Icon alone") { GSidebarIcon(symbol: "bell", selected: true) }
        },
        GalleryEntry("GSidebarLabelStyle", .molecules) { Label("Devices", systemImage: "laptopcomputer").labelStyle(GSidebarLabelStyle()).foregroundStyle(.gInk) },
        GalleryEntry("GSidebarCaption", .molecules) { GSidebarCaption("Settings") },
        GalleryEntry("GRailItem", .molecules) {
            Live("Messages") { page in
                HStack(spacing: 8) {
                    ForEach([("Today", "sun.max", 0), ("Messages", "bubble.left", 4), ("Spaces", "square.grid.2x2", 120)], id: \.0) { name, symbol, badge in
                        GRailItem(title: name, systemImage: symbol, current: page.wrappedValue == name, badge: badge) { page.wrappedValue = name }.frame(width: 80)
                    }
                }
            }
        },
        GalleryEntry("GRailTool", .molecules) {
            Live("Translate") { page in
                HStack(spacing: 4) {
                    ForEach([("Translate", "translate"), ("Hands free", "ear")], id: \.0) { name, symbol in
                        GRailTool(name, symbol: symbol, current: page.wrappedValue == name) { page.wrappedValue = name }.frame(width: 38)
                    }
                }
            }
        },
        GalleryEntry("GMenuRow", .molecules) {
            GMenuRow("Notifications", symbol: "bell", color: .orange) { Text("On") }
            GMenuRow("Privacy", symbol: "lock", color: .blue)
        },
        GalleryEntry("GFormRowButtonStyle", .molecules) {
            Variant("Plain") { PointerStates { Button("Invite") {}.buttonStyle(GFormRowButtonStyle()).fixedSize() } }
            Variant("Destructive") { Button("Leave the space", role: .destructive) {}.buttonStyle(GFormRowButtonStyle()) }
        },
        GalleryEntry("GListRowStyle", .molecules, others: ["GRowHover", "GFormCardRow"]) {
            Variant("A button row") { Button {} label: { GCoverRow("Playlist", detail: "12 songs") { GIconTile("music.note", color: .pink, size: 40) } }.buttonStyle(GListRowStyle()) }
            Variant("Any row") { Text("Hover me").foregroundStyle(.gInk).modifier(GRowHover()) }
            Variant("A row in a card built by hand") {
                GFormCardRow { Text("Hover me").foregroundStyle(.gInk).padding(12).frame(maxWidth: .infinity, alignment: .leading).modifier(GRowHover()) }.gContentCard()
            }
        },
        GalleryEntry("GCompactLabelStyle", .molecules) { Label("Back", systemImage: "chevron.left").labelStyle(GCompactLabelStyle()).foregroundStyle(.gAccentText) },
        GalleryEntry("GRowGround", .molecules) {
            HStack(spacing: 12) {
                GRowGround(isSelected: true)
                GRowGround(isSelected: false, isHovered: true)
                GRowGround(isSelected: true, onGlass: true)
            }
            .frame(height: 44)
        },
        GalleryEntry("GGridCard", .molecules) {
            Live(true) { chosen in
                HStack {
                    GGridCard(isSelected: chosen.wrappedValue) { Text("Selected").foregroundStyle(.gInk) }
                    GGridCard { Text("Hover me").foregroundStyle(.gInk) }
                }
            }
        },
        GalleryEntry("GNumberedLine", .molecules) {
            GNumberedLine("1", text: "Open the settings of the app.")
            GNumberedLine("2", text: Samples.long)
        },
        GalleryEntry("GPointLine", .molecules) { GPointLine("lock", title: "Encrypted", text: "Nobody else reads your messages.") },
        GalleryEntry("GTable", .molecules, others: ["GTableCell"]) {
            GTable {
                GridRow { GTableCell(Text("Name"), isHeader: true); GTableCell(Text("Score"), alignment: .trailing, isHeader: true) }
                GridRow { GTableCell(Text("Alice")); GTableCell(Text("12"), alignment: .trailing) }
                GridRow { GTableCell(Text("Bruno")); GTableCell(Text("9"), alignment: .trailing) }
            }
        },
        GalleryEntry("GAgendaRow", .molecules) {
            GAgendaRow("Dinner", detail: "At home", start: "20:00", end: "22:00", color: .orange)
            GAgendaRow("Holiday", start: "All day", color: .teal)
        },
        GalleryEntry("GDayNumber", .molecules) {
            HStack { GDayNumber("12", font: GFont.body, ink: .gInk, size: 32); GDayNumber("13", font: GFont.body, ink: Color.white, size: 32, ground: AnyShapeStyle(Color.red)) }
        },
        GalleryEntry("GEventChip", .molecules, others: ["GEventBand", "gEventBlock"]) {
            GEventChip("Dinner", color: .orange).frame(width: 120)
            GEventBand("Holiday", color: .teal).frame(width: 220)
            Text("Meeting").font(GFont.caption).foregroundStyle(.gInk).padding(10).frame(width: 160, height: 60, alignment: .topLeading).gEventBlock(.indigo)
        },
        GalleryEntry("GNowLine", .molecules) { GNowLine() },
    ] }

    private static var titles: [GalleryEntry] { [
        GalleryEntry("GBarTitle", .molecules) { GBarTitle(title: "Messages", subtitle: "2 unread") },
        GalleryEntry("GSectionHeader", .molecules) {
            GSectionHeader("Members", detail: "12") { Button("Invite") {}.buttonStyle(GButtonStyle()) }
        },
        GalleryEntry("GGroupTitle", .molecules) { GGroupTitle("Favorites") },
        GalleryEntry("GDayTitle", .molecules) {
            GDayTitle("Today", date: "13 November", isToday: true)
            GDayTitle("Tomorrow", date: "14 November")
        },
        GalleryEntry("GDisclosureHeader", .molecules) {
            Live(false) { collapsed in
                GDisclosureHeader("Channels", collapsed: collapsed.wrappedValue, count: 4,
                                  texts: GDisclosureTexts(label: "Channels", collapsed: "Collapsed", expanded: "Expanded", add: "Add")) {
                    collapsed.wrappedValue.toggle()
                } onAdd: {}
                .frame(width: 240)
            }
        },
        GalleryEntry("GLabeledDivider", .molecules) {
            GLabeledDivider("Yesterday")
            GLabeledDivider("New messages", highlighted: true)
        },
        GalleryEntry("GSheetTitle", .molecules) {
            Variant("With a way back") { GSheetTitle(title: "New space", summary: "A place to share with a few people.", back: {}) {} }
            Variant("Alone") { GSheetTitle(title: "New space", summary: "A place to share with a few people.") {} }
        },
    ] }

    private static var emptiness: [GalleryEntry] { [
        GalleryEntry("GEmptyState", .molecules) {
            GEmptyState(systemImage: "tray", title: "No messages yet", message: "Start a conversation with a contact.",
                        actionTitle: "New conversation", actionSystemImage: "square.and.pencil") {}
                .frame(height: 280)
        },
        GalleryEntry("GEmptyPane", .molecules) {
            GEmptyPane("photo", title: "No pictures", text: "The pictures you send appear here.", card: true) { Button("Send one") {}.buttonStyle(GButtonStyle()) }
        },
        GalleryEntry("GEmptySection", .molecules) { GEmptySection("star", title: "No favorites", text: "Keep a message to find it here.") },
        GalleryEntry("GWarningGate", .molecules) {
            GWarningGate("18", title: "Sensitive content", text: "This page may contain sensitive content.") {
                Button("Go back") {}.buttonStyle(GButtonStyle())
                Button("Continue") {}.buttonStyle(GButtonStyle(variant: .primary))
            }
            .frame(height: 360)
        },
        GalleryEntry("gErrorAlert", .molecules) {
            Live(String?.none) { message in
                Button("Show an error") { message.wrappedValue = "The connection was lost." }.buttonStyle(GButtonStyle())
                    .gErrorAlert("Not sent", message: message)
            }
        },
    ] }
}

private struct BarSearchSample: View {
    @State private var text = ""
    @FocusState private var focused: Bool

    var body: some View {
        VStack(spacing: 8) {
            GBarSearchField(text: $text, prompt: "Search in Messages", focus: $focused) {}.frame(width: 360)
            Text("Results").font(GFont.body).foregroundStyle(.gInk).padding(16).frame(maxWidth: .infinity, alignment: .leading).gBarSearchPanel()
        }
    }
}
