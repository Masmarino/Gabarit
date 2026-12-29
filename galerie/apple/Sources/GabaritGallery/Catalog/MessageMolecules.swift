import GabaritApple
import SwiftUI

extension GalleryEntry {
    static var messageMolecules: [GalleryEntry] { bubbles + lists + calls }

    private static var bubbles: [GalleryEntry] { [
        GalleryEntry("GMessageBubble", .molecules) {
            Variant("Someone else's") { GMessageBubble(own: nil, shape: .gBubble(own: false)) { Text("Are you coming tonight?") } }
            Variant("One's own") { GMessageBubble(own: .blue, shape: .gBubble(own: true)) { Text("With pleasure") } }
            Variant("A mention") { GMessageBubble(own: nil, shape: .gBubble(own: false), isMention: true, outlined: true) { Text("@Alice, look") } }
        },
        GalleryEntry("GDeletedBubble", .molecules) { GDeletedBubble("Message deleted") },
        GalleryEntry("GPromptBubble", .molecules) { GPromptBubble("Summarize my day") },
        GalleryEntry("GTypingBubble", .molecules) { GTypingBubble("Alice") { Samples.avatar("Alice", size: 28) } },
        GalleryEntry("GChatNotice", .molecules) { GChatNotice("Messages are not kept") },
        GalleryEntry("GMessageQuote", .molecules) {
            Variant("On a light bubble") { GMessageQuote(author: "Alice", onInk: false, thumbnail: Samples.picture, description: "Quote") { Text("Look at this") } }
            Variant("On one's own bubble") {
                GMessageBubble(own: .blue, shape: .gBubble(own: true)) { GMessageQuote(author: "Alice", onInk: true, description: "Quote") { Text("Look at this") } }
            }
        },
        GalleryEntry("GReplyBar", .molecules) { GReplyBar("Reply to Alice", description: "Reply", cancelTitle: "Cancel") { Text("Are you coming tonight?") } onCancel: {} },
        GalleryEntry("GThumbnailQuote", .molecules) { GThumbnailQuote("Story", text: "What a view") { Samples.picture.resizable() } },
        GalleryEntry("GViewOnceRow", .molecules) {
            GViewOnceRow("Photo", detail: "View once", symbol: "1.circle", isOpened: false).foregroundStyle(.gInk)
            GViewOnceRow("Photo", detail: "Opened", symbol: "1.circle", isOpened: true).foregroundStyle(.gInk)
        },
        GalleryEntry("GReactionStack", .molecules) { GReactionStack(["👍", "🎉", "❤️"], mine: "👍", trailing: false, description: "Reactions") { Text($0) }.padding(10) },
        GalleryEntry("GCodeBlock", .molecules) { GCodeBlock("let answer = 42", language: "swift", copyTitle: "Copy", copiedTitle: "Copied") {} },
        GalleryEntry("GLinkCard", .molecules) { GLinkCard(title: "Gabarit", summary: "A design system.", site: "example.com", image: Samples.picture) },
        GalleryEntry("GFileRow", .molecules) {
            GFileRow(name: "Report.pdf", detail: "2 MB", symbol: "doc.fill", ink: .white, ground: .indigo).foregroundStyle(.gInk)
            GFileRow(name: "Report.pdf", detail: "Sending…", symbol: "doc.fill", ink: .white, ground: .indigo, isLoading: true).foregroundStyle(.gInk)
        },
        GalleryEntry("GAttachmentRow", .molecules) { GAttachmentRow("Report.pdf", detail: "2 MB", symbol: "doc", ink: .indigo) },
        GalleryEntry("GFloatingPill", .molecules) {
            HStack {
                GFloatingPill("New messages", symbol: "arrow.down") {}
                GFloatingPill("New messages", symbol: "arrow.down", isCompact: true, compactTitle: "Latest message") {}
            }
        },
        GalleryEntry("gMapCard", .molecules, others: ["gMapPin"]) {
            Samples.picture.resizable().frame(width: 260, height: 150).gMapCard().overlay { Samples.avatar("Alice", size: 40).gMapPin() }
        },
    ] }

    private static var lists: [GalleryEntry] { [
        GalleryEntry("GConversationRow", .molecules, others: ["GConversationRowStyle"]) {
            Live("Alice") { chosen in
                ForEach(Samples.people.prefix(3), id: \.self) { name in
                    Button { chosen.wrappedValue = name } label: {
                        GConversationRow(name, when: "08:28", isUnread: name == "Bruno", muted: name == "Chloe" ? "Muted" : nil) {
                            Samples.avatar(name, size: 48)
                        } extract: {
                            Text("Are you coming tonight?").font(GFont.callout).foregroundStyle(.gInk2)
                        } trailing: {
                            if name == "Bruno" { GUnreadBadge(2) }
                        }
                        .padding(.horizontal, 10)
                    }
                    .buttonStyle(GConversationRowStyle(isSelected: chosen.wrappedValue == name))
                }
            }
        },
        GalleryEntry("GChannelRow", .molecules) {
            GChannelRow("general", isSelected: true) { Image(systemName: "number").foregroundStyle(.gInk2) }.frame(width: 240)
            GChannelRow("music", isSelected: false, isUnread: true) { Image(systemName: "number").foregroundStyle(.gInk2) } trailing: { GUnreadBadge(2) }.frame(width: 240)
            GChannelRow("archive", isSelected: false, isMuted: true) { Image(systemName: "number").foregroundStyle(.gInk2) }.frame(width: 240)
        },
        GalleryEntry("GGlassChannelRow", .molecules) {
            GGlassChannelRow("general", symbol: "number", isSelected: true).frame(width: 240)
            GGlassChannelRow("music", symbol: "number", isSelected: false, isUnread: true).frame(width: 240)
        },
        GalleryEntry("GRailTile", .molecules) {
            Live(0) { current in
                HStack(spacing: 18) {
                    ForEach(0..<4) { index in
                        Button { current.wrappedValue = index } label: {
                            Samples.hue(Samples.people[index]).modifier(GRailTile(isCurrent: current.wrappedValue == index, radius: { $0 * 0.3 }, count: index == 1 ? 4 : 0,
                                                                                 mention: index == 2 ? "Mentioned" : nil, isLive: index == 3))
                        }
                        .buttonStyle(.plain)
                    }
                }
                .padding(16)
            }
        },
        GalleryEntry("GRailSpace", .molecules) {
            HStack(spacing: 16) {
                GRailSpace("bubble.left", size: 46, radius: 14, isCurrent: true)
                GRailSpace("bell", size: 46, radius: 14, isCurrent: false, count: 3)
            }
        },
        GalleryEntry("GFolderPreview", .molecules, others: ["gRailFolder", "gDockFolder"]) {
            Variant("Preview") { GFolderPreview(Samples.people, color: .teal, size: 56, radius: 16) { name, side, radius in Samples.hue(name).frame(width: side, height: side).clipShape(.rect(cornerRadius: radius)) } }
            Variant("An open folder in the rail") {
                VStack { ForEach(Samples.people.prefix(2), id: \.self) { Samples.avatar($0, size: 40) } }.gRailFolder(isOpen: true, color: .teal, radius: 20, closedRadius: 14, inset: 6)
            }
            Variant("An open folder in the dock") {
                HStack { ForEach(Samples.people.prefix(3), id: \.self) { Samples.avatar($0, size: 40) } }.gDockFolder(isOpen: true, color: .teal, tileRadius: 14, inset: 6).padding(6)
            }
        },
        GalleryEntry("GDropFrame", .molecules) { GDropFrame().frame(width: 60, height: 60) },
        GalleryEntry("GDockMarker", .molecules) { HStack(spacing: 24) { GDockMarker(isOpen: true); GDockMarker(isOpen: false, isNew: true) } },
        GalleryEntry("GProfileBlock", .molecules) { GProfileBlock { Text("A block of the profile").foregroundStyle(.gInk) } },
        GalleryEntry("GProfileNote", .molecules) { GProfileNote("Met at the conference") },
    ] }

    private static var calls: [GalleryEntry] { [
        GalleryEntry("GCallButton", .molecules) { OverMedia { HStack(spacing: 24) { GCallButton("phone.fill", title: "Answer", tint: .green) {}; GCallButton("phone.down.fill", title: "Decline", tint: .red) {} } } },
        GalleryEntry("GCallToggle", .molecules, others: ["GCallToggleFace"]) {
            OverMedia { Live(true) { on in HStack { GCallToggle("mic.fill", title: "Micro", isOn: on.wrappedValue) { on.wrappedValue.toggle() }; GCallToggleFace("video", title: "Camera", isOn: false) } } }
        },
        GalleryEntry("GCallDisc", .molecules, others: ["GCallBar"]) {
            OverMedia {
                Live(true) { on in
                    GCallBar {
                        GCallDisc("mic.fill", title: "Micro", isOn: on.wrappedValue) { on.wrappedValue.toggle() }
                        GCallDisc("video", title: "Camera", isOn: false, isEnabled: false) {}
                        GCallDisc("phone.down.fill", title: "Hang up", isOn: false, isDanger: true) {}
                    }
                }
            }
        },
        GalleryEntry("GCallLine", .molecules) {
            GCallLine("Call", detail: "12 min", symbol: "phone") { Button("Call back") {} }
            GCallLine("Missed call", detail: "08:28", symbol: "phone.arrow.down.left", isMissed: true)
        },
        GalleryEntry("GCallNotice", .molecules) { GCallNotice("Weak connection") },
        GalleryEntry("GCallTile", .molecules, others: ["GCallLetter"]) {
            HStack {
                GCallTile(name: "Alice", isMuted: true) { Samples.picture.resizable() }
                GCallTile(name: "Bruno") { GCallLetter("B") }
            }
            .frame(height: 160)
        },
        GalleryEntry("GCallPortrait", .molecules, others: ["GCallBackdrop"]) {
            GCallPortrait(size: 110, isRinging: true) { Samples.avatar("Alice", size: 110) }.frame(maxWidth: .infinity).padding(20)
                .background { GCallBackdrop(.orange) }.clipShape(.rect(cornerRadius: GRadius.lg))
        },
        GalleryEntry("GVoiceNotice", .molecules) { GVoiceNotice("Your microphone is off", symbol: "mic.slash", closeTitle: "Close") {} },
        GalleryEntry("GVoiceEcho", .molecules) { GVoiceEcho("Alice plays a sound") { Text("🎺") } },
        GalleryEntry("GVoiceJoinStyle", .molecules) { Button("Join") {}.buttonStyle(GVoiceJoinStyle()) },
        GalleryEntry("GVoiceActionFace", .molecules) { HStack { GVoiceActionFace("Join", symbol: "phone"); GVoiceActionFace("Leave", symbol: "phone.down", isDanger: true) } },
    ] }
}
