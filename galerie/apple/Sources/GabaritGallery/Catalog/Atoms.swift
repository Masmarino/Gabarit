import GabaritApple
import SwiftUI

extension GalleryEntry {
    static var atoms: [GalleryEntry] { buttons + fields + marks }

    private static var buttons: [GalleryEntry] { [
        GalleryEntry("GButtonStyle", .atoms) {
            Variant("Primary") { PointerStates { Button("Save") {}.buttonStyle(GButtonStyle(variant: .primary)) } }
            Variant("Secondary") { PointerStates { Button("Reset") {}.buttonStyle(GButtonStyle()) } }
            Variant("Ghost") { PointerStates { Button("Later") {}.buttonStyle(GButtonStyle(variant: .ghost)) } }
            Variant("Danger") { PointerStates { Button("Delete") {}.buttonStyle(GButtonStyle(variant: .danger)) } }
            Variant("Destructive") { PointerStates { Button("Leave", role: .destructive) {}.buttonStyle(GButtonStyle()) } }
            Variant("Large") { Button("Continue") {}.buttonStyle(GButtonStyle(variant: .primary, compact: false)) }
        },
        GalleryEntry("GCloseButton", .atoms) {
            Variant("Flat") { PointerStates { GCloseButton {} } }
            Variant("Glass") { GCloseButton(glass: true) {} }
        },
        GalleryEntry("GAddButton", .atoms) {
            Variant("On glass") { GAddButton("Add") {} }
            Variant("Flat controls") { GAddButton("Add") {}.environment(\.gControlFace, .flat) }
        },
        GalleryEntry("GSheetButton", .atoms) {
            Variant("Primary") { GSheetButton(title: "Create") {} }
            Variant("Danger") { GSheetButton(title: "Delete", variant: .danger) {} }
        },
        GalleryEntry("GQuietButton", .atoms) { GQuietButton("ellipsis", title: "More") {} },
        GalleryEntry("GComposerButton", .atoms, others: ["GComposerFace"]) {
            HStack(spacing: 12) {
                GComposerButton("plus", title: "Add", size: 44) {}
                GComposerButton("mic", title: "Record", size: 44, tint: .gAccentText) {}
                GComposerFace("photo", size: 36)
            }
        },
        GalleryEntry("GGlassDiscStyle", .atoms) { Button("Contacts", systemImage: "person") {}.buttonStyle(GGlassDiscStyle()) },
        GalleryEntry("GPressStyle", .atoms) {
            PointerStates { Button {} label: { Image(systemName: "bookmark").foregroundStyle(.gInk).padding(10) }.buttonStyle(GPressStyle()) }
        },
        GalleryEntry("GFadeStyle", .atoms) { Button("Fades when pressed") {}.buttonStyle(GFadeStyle()).foregroundStyle(.gInk) },
        GalleryEntry("GSendButton", .atoms) {
            HStack(spacing: 12) {
                GSendButton("Send") {}
                GSendButton("Send", symbol: "paperplane.fill", size: 36, color: .teal) {}
            }
        },
        GalleryEntry("GInkSendFace", .atoms) {
            HStack(spacing: 12) {
                GInkSendFace(isOn: true)
                GInkSendFace(isOn: false)
            }
        },
        GalleryEntry("GToolFace", .atoms) {
            Live(true) { on in Button { on.wrappedValue.toggle() } label: { GToolFace("pencil.tip", isOn: on.wrappedValue) }.buttonStyle(.plain).foregroundStyle(.gInk) }
        },
        GalleryEntry("GRemovableChip", .atoms) {
            Live(Samples.people) { people in
                HStack { ForEach(people.wrappedValue, id: \.self) { name in GRemovableChip(name, removeTitle: "Remove") { people.wrappedValue.removeAll { $0 == name } } } }
            }
        },
    ] }

    private static var fields: [GalleryEntry] { [
        GalleryEntry("GToggleStyle", .atoms) {
            Variant("Title and detail") {
                Live(true) { on in Toggle(isOn: on) { Text("Notifications"); Text("A sentence that explains the setting.") }.toggleStyle(GToggleStyle()) }
            }
            Variant("States") { PointerStates { Toggle("", isOn: .constant(true)).toggleStyle(GToggleStyle()).frame(width: 60) } }
            Variant("Off") { PointerStates { Toggle("", isOn: .constant(false)).toggleStyle(GToggleStyle()).frame(width: 60) } }
        },
        GalleryEntry("GSlider", .atoms) {
            Variant("Continuous") { Live(0.6) { GSlider(value: $0, in: 0...1, label: "Volume").frame(width: 300) } }
            Variant("With steps") { Live(4.0) { GSlider(value: $0, in: 0...10, step: 2, label: "Steps").frame(width: 300) } }
            Variant("States") { PointerStates { GSlider(value: .constant(0.5), in: 0...1).frame(width: 120) } }
        },
        GalleryEntry("GStepper", .atoms) {
            Live(3) { GStepper("Reminders", value: $0, in: 0...10).frame(width: 320) }
        },
        GalleryEntry("GTextField", .atoms) {
            Variant("Filled") { Live("Alice") { GTextField("Name", text: $0) } }
            Variant("With a prompt") { Live("") { GTextField("Note", text: $0, prompt: "A few words") } }
            Variant("Several lines") { Live(Samples.long) { GTextField("Note", text: $0, axis: .vertical) } }
            Variant("Disabled") { GTextField("Name", text: .constant("Alice")).disabled(true) }
        },
        GalleryEntry("GTextFieldStyle", .atoms) { Live("") { TextField("Place", text: $0).textFieldStyle(GTextFieldStyle()) } },
        GalleryEntry("GFieldFrame", .atoms, others: ["gEditorFrame", "gFieldBox"]) {
            Variant("States") { PointerStates { Text("Alice").foregroundStyle(.gInk).frame(width: 90, alignment: .leading).modifier(GFieldFrame()) } }
            Variant("Around an editor") { Live(Samples.long) { TextEditor(text: $0).scrollContentBackground(.hidden).frame(height: 80).gEditorFrame() } }
            Variant("A bare box") { Live("") { TextField("Search", text: $0).padding(10).gFieldBox() } }
        },
        GalleryEntry("GColorSwatch", .atoms) {
            let marks: [(String, GSwatchMark)] = [("Check and ring", .checkAndRing(glyph: 13)), ("Check", .check(glyph: 13)), ("Ring", .ring(width: 2, gap: 4))]
            ForEach(marks, id: \.0) { name, mark in
                Variant(name) {
                    Live("Alice") { chosen in
                        HStack(spacing: 14) {
                            ForEach(Samples.people, id: \.self) { person in
                                GColorSwatch(Samples.hue(person), title: person, isSelected: chosen.wrappedValue == person, mark: mark) { chosen.wrappedValue = person }
                            }
                        }
                    }
                }
            }
        },
        GalleryEntry("GColorDisc", .atoms) {
            Live(0) { chosen in
                HStack(spacing: 14) {
                    GColorDisc(colors: [.orange, .pink], title: "Sunset", isSelected: chosen.wrappedValue == 0) { chosen.wrappedValue = 0 }
                    GColorDisc(symbol: "plus", title: "Other", isSelected: chosen.wrappedValue == 1) { chosen.wrappedValue = 1 }
                }
                .frame(height: 48)
            }
        },
        GalleryEntry("GColorChoice", .atoms) {
            HStack(spacing: 8) {
                GColorChoice(.teal, isSelected: true)
                GColorChoice(.pink, isSelected: false)
                GColorChoice(nil, isCrossed: true, isSelected: false)
            }
        },
        GalleryEntry("GSelectableSwatch", .atoms) {
            HStack(spacing: 8) {
                GSelectableSwatch(ground: Color.teal, isSelected: true)
                GSelectableSwatch(ground: Color.white, outlined: true, isSelected: false)
                GSelectableSwatch(ground: Color.indigo, isSelected: false, isLocked: true)
            }
        },
    ] }

    private static var marks: [GalleryEntry] { [
        GalleryEntry("GBadge", .atoms) {
            HStack(spacing: 8) {
                GBadge("Label")
                GBadge("Article", systemImage: "doc.text")
                GBadge("Synced", tone: .success)
                GBadge("Offline", tone: .warning)
                GBadge("Error", tone: .error)
                GBadge("New", systemImage: "sparkles", tone: .info)
            }
        },
        GalleryEntry("GTag", .atoms) {
            HStack(spacing: 8) {
                GTag("Tag", font: GFont.caption, ground: Color.indigo)
                GTag("Symbol", symbol: "star.fill", font: GFont.caption, ground: Color.teal)
                GTag("Square", font: GFont.caption, ink: .gInk, ground: GColor.track, rim: GColor.hairline, radius: GRadius.xs)
            }
        },
        GalleryEntry("GDotChip", .atoms) { GDotChip("Work", color: .teal) },
        GalleryEntry("GUnreadBadge", .atoms) {
            HStack(spacing: 12) {
                GUnreadBadge(3)
                GUnreadBadge(128)
                GUnreadBadge(128, capped: false)
            }
        },
        GalleryEntry("GMentionBadge", .atoms) { GMentionBadge(description: "Mentioned") },
        GalleryEntry("GUnreadMark", .atoms) { GUnreadMark() },
        GalleryEntry("GUnreadDisc", .atoms) { GUnreadDisc() },
        GalleryEntry("GDot", .atoms, others: ["gPresence"]) {
            Variant("Plain, with a rim") { HStack(spacing: 14) { GDot(.gAccent); GDot(Color.teal, size: 20, rim: .white) } }
            Variant("Presence") {
                HStack(spacing: 20) {
                    ForEach([GPresence.online, .away, .busy, .offline], id: \.self) { presence in
                        Samples.avatar("Chloe", size: 44).gPresence(presence, photoSize: 44, description: "Presence")
                    }
                }
            }
        },
        GalleryEntry("GLitDot", .atoms) { GLitDot(.green) },
        GalleryEntry("GDivider", .atoms) {
            Variant("Horizontal") { GDivider() }
            Variant("Vertical") { GDivider(.vertical, length: 40) }
        },
        GalleryEntry("GColorBar", .atoms) { GColorBar(Color.teal, width: 4, height: 40) },
        GalleryEntry("GInsertionMark", .atoms) { GInsertionMark().frame(width: 220) },
        GalleryEntry("GChevron", .atoms) { GChevron() },
        GalleryEntry("GGrabber", .atoms) { GGrabber() },
        GalleryEntry("GDropDisc", .atoms, others: ["gDropZone"]) {
            Variant("Far, near") { HStack(spacing: 24) { GDropDisc(isNear: false); GDropDisc(isNear: true) } }
            Variant("A targeted zone") { Text("Drop here").foregroundStyle(.gInk2).frame(width: 280, height: 110).gDropZone(true) }
        },
        GalleryEntry("GPageTitle", .atoms) { GPageTitle(title: "Notifications", summary: "What reaches you, and when.") },
        GalleryEntry("GTooltip", .atoms) { GTooltip("Messages") },
        GalleryEntry("GTypingDots", .atoms) { GTypingDots(label: "Writing") },
        GalleryEntry("GSkeleton", .atoms) {
            GSkeleton(height: 16).frame(width: 260)
            GSkeleton(height: 60, cornerRadius: GRadius.md)
        },
        GalleryEntry("GProgressRing", .atoms) {
            Live(0.4) { value in
                GProgressRing(value: value.wrappedValue, size: 72, lineWidth: 7, style: .gAccent, track: GColor.track) {
                    Text(value.wrappedValue, format: .percent.precision(.fractionLength(0))).font(GFont.caption).foregroundStyle(.gInk)
                }
                GSlider(value: value, in: 0...1).frame(width: 220)
            }
        },
        GalleryEntry("GRangeBar", .atoms) { GRangeBar(12...19, in: 8...24, colors: [.blue, .orange]).frame(width: 260) },
    ] }
}
