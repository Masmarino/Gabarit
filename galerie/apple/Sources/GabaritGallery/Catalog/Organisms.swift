import GabaritApple
import SwiftUI

extension GalleryEntry {
    static var organisms: [GalleryEntry] { forms + menus + sheets + stages + [
        .phoneOnly("GPhotoStack", .organisms, others: ["gStackedPhoto"]),
        .phoneOnly("GReplySwipe", .organisms, others: ["GReplySwipeMark"]),
        .phoneOnly("GSwipeRow", .organisms, others: ["GSwipeAction", "GSwipeActionFace"]),
        .phoneOnly("GSheetNavigation", .organisms),
        .phoneOnly("GSheetList", .organisms),
        .phoneOnly("GValidation", .organisms, others: ["gValidation"]),
        .phoneOnly("GCloseCross", .organisms, others: ["gCloseCross"]),
        .phoneOnly("GSmallTitle", .organisms, others: ["GTitleScroll", "gLargeTitle", "gTitleFollows", "gSmallTitleOnScroll"]),
        .phoneOnly("gHeadedSheet", .organisms, others: ["gHeadedPage"]),
    ] }

    private static var forms: [GalleryEntry] { [
        GalleryEntry("GForm", .organisms, others: ["gControls"]) {
            Variant("A page") {
                Live(true) { on in
                    GForm {
                        Section {
                            Toggle(isOn: on) { Text("Show previews"); Text("The first words of a message.") }
                            LabeledContent("Devices", value: "3")
                            Button("Invite people") {}
                        } header: { Text("Messages") } footer: { Text("Muted conversations never ring.") }
                        Section { GSheetButton(title: "Create") {} }
                    }
                    .environment(\.gFormTitle, GFormTitle(title: "Notifications", summary: "What reaches you, and when.", back: "Settings", onBack: {}))
                    .frame(height: 480)
                }
            }
            Variant("The controls alone") {
                Live(false) { on in
                    VStack(alignment: .leading) {
                        Toggle("A switch", isOn: on)
                        Button("A button") {}
                    }
                    .gControls().frame(width: 280)
                }
            }
        },
        GalleryEntry("GFormButtons", .organisms) {
            Variant("Trailing") { GFormButtons { Button("Reset") {}.buttonStyle(GButtonStyle()); Button("Save") {}.buttonStyle(GButtonStyle(variant: .primary)) } }
            Variant("Leading") { GFormButtons(leading: true) { Button("Reset") {}.buttonStyle(GButtonStyle()) } }
        },
        GalleryEntry("GUnsavedBar", .organisms) {
            let texts = GUnsavedTexts(title: "Unsaved changes", reset: "Reset", save: "Save", saving: "Saving…")
            Variant("Ready") { GUnsavedBar(texts, onReset: {}, onSave: {}) }
            Variant("Saving") { GUnsavedBar(texts, isSaving: true, onReset: {}, onSave: {}) }
        },
        GalleryEntry("GPageBand", .organisms) {
            GPageBand(symbol: "bell", title: "Notifications", summary: "What reaches you, and when.") { Button("Test") {}.buttonStyle(GButtonStyle()) }
        },
        GalleryEntry("GWindowHeader", .organisms) {
            GWindowHeader(title: "Settings", subtitle: "Gabarit") { Image(systemName: "gearshape").foregroundStyle(.gInk2) } trailing: { GCloseButton {} }
        },
    ] }

    private static var menus: [GalleryEntry] { [
        GalleryEntry("GMenu", .organisms, others: ["GMenuItem"]) {
            Variant("A menu") { menu.fixedSize() }
            Variant("In a popover") {
                Live(false) { open in Button("Open") { open.wrappedValue = true }.buttonStyle(GButtonStyle()).popover(isPresented: open) { menu } }
            }
        },
        GalleryEntry("gCommandPalette", .organisms, others: ["GCommandKButton"]) {
            Variant("Click, or press Command K") {
                Live(false) { open in
                    ZStack(alignment: .topLeading) {
                        Color.clear
                        GCommandKButton().frame(width: 80)
                    }
                    .frame(height: 440)
                    .gCommandPalette(isPresented: open, prompt: "Search a page") {
                        [GCommandGroup(title: "Pages", items: Samples.people.map { GCommandItem(id: $0, label: $0, detail: "A contact", icon: "person") {} })]
                    }
                }
            }
        },
        GalleryEntry("GAttachMenu", .organisms) {
            Live(false) { open in
                ZStack(alignment: .bottomLeading) {
                    GCanvas(GColor.track) { Text("The conversation").foregroundStyle(.gInk2) }
                    if open.wrappedValue {
                        GAttachMenu([GAttachEntry(id: "photo", title: "Photo", symbol: "photo") {}, GAttachEntry(id: "file", title: "File", symbol: "doc") {}],
                                    closeTitle: "Close") { open.wrappedValue = false }
                    } else {
                        GComposerButton("plus", title: "Attach", size: 44) { open.wrappedValue = true }.padding(12)
                    }
                }
                .frame(height: 300).clipped()
            }
        },
        GalleryEntry("GReactionBar", .organisms, others: ["GReactionSlot"]) {
            Live("👍") { chosen in
                GReactionBar {
                    ForEach(["👍", "❤️", "😂", "🎉"], id: \.self) { glyph in
                        Button { chosen.wrappedValue = glyph } label: { GReactionSlot(width: 44, isCurrent: chosen.wrappedValue == glyph) { Text(glyph).font(.title2) } }
                            .buttonStyle(.plain)
                    }
                }
                .fixedSize()
            }
        },
    ] }

    private static var menu: some View {
        GMenu {
            GMenuItem(title: "Mark as read", systemImage: "envelope.open") {}
            GMenuItem(title: "Mute", systemImage: "bell.slash", checked: true) {}
            GMenuItem(title: "Leave", systemImage: "rectangle.portrait.and.arrow.right", role: .destructive) {}
        }
    }

    private static var sheets: [GalleryEntry] { [
        GalleryEntry("gSheet", .organisms, others: ["GSheetGround", "gSheetGround", "gSheetPage", "GSheetStack"]) {
            Variant("A sheet") {
                Live(false) { open in
                    Button("Open the sheet") { open.wrappedValue = true }.buttonStyle(GButtonStyle(variant: .primary))
                        .sheet(isPresented: open) {
                            GForm { Section("Members") { Button("Invite people") {} } }
                                .gSheet(title: "New space", summary: "A place to share with a few people.")
                                .frame(width: 460, height: 340)
                        }
                }
            }
            Variant("A stack of pages") {
                GSheetStack { Text("The first page").foregroundStyle(.gInk).frame(maxWidth: .infinity, minHeight: 90).gSheetPage(title: "Gabarit", summary: "") }
                    .clipShape(.rect(cornerRadius: GRadius.glass))
            }
        },
        GalleryEntry("gSideDrawer", .organisms) {
            Live(false) { open in
                Button("Open the drawer") { open.wrappedValue = true }.buttonStyle(GButtonStyle())
                    .frame(maxWidth: .infinity, minHeight: 300)
                    .gSideDrawer(isPresented: open) { GSidebarRow(title: "Messages", symbol: "bubble.left", selected: true).padding(16).frame(maxHeight: .infinity, alignment: .top) }
                    .clipped()
            }
        },
        GalleryEntry("gToastOverlay", .organisms, others: ["GToastCenter", "GToastLabel"]) {
            Variant("Shown for a while") {
                Live(GToastCenter()) { center in
                    Button("Copy the link") { center.wrappedValue.show("Link copied", systemImage: "link") }.buttonStyle(GButtonStyle())
                        .frame(maxWidth: .infinity, minHeight: 160).gToastOverlay(center.wrappedValue)
                }
            }
            Variant("The label") { GToastLabel(text: "Link copied", systemImage: "link") }
        },
    ] }

    private static var stages: [GalleryEntry] { [
        GalleryEntry("gChatPanel", .organisms, others: ["gChatField"]) {
            Live("") { text in
                VStack {
                    Spacer()
                    TextField("Ask anything", text: text).textFieldStyle(.plain).foregroundStyle(.gInk).padding(12).gChatField(isFocused: !text.wrappedValue.isEmpty)
                }
                .padding(12).frame(width: 340, height: 220).gChatPanel()
            }
        },
        GalleryEntry("GMediaHeader", .organisms) {
            Variant("Compact") { header(isWide: false) }
            Variant("Wide") { header(isWide: true) }
        },
        GalleryEntry("GImageCropper", .organisms) {
            Variant("Drag the picture") {
                Live(CGRect(x: 150, y: 50, width: 300, height: 300)) { crop in
                    GImageCropper(Samples.picture, imageSize: CGSize(width: 600, height: 400), crop: crop.wrappedValue, ratio: 1, shape: .circle, title: "Picture", value: "") { gesture in
                        guard case let .move(by, frameWidth) = gesture else { return }
                        let scale = crop.wrappedValue.width / frameWidth
                        crop.wrappedValue.origin.x = min(300, max(0, crop.wrappedValue.origin.x - by.width * scale))
                        crop.wrappedValue.origin.y = min(100, max(0, crop.wrappedValue.origin.y - by.height * scale))
                    }
                    .frame(height: 300)
                }
            }
        },
        GalleryEntry("GVoiceTile", .organisms, others: ["GVoiceStage"]) {
            Variant("Speaking: click") {
                Live(true) { speaking in
                    HStack {
                        voiceTile("Alice", isSpeaking: speaking.wrappedValue, sharing: nil).onTapGesture { speaking.wrappedValue.toggle() }
                        voiceTile("Bruno", isSpeaking: false, sharing: "Shares a screen")
                    }
                    .frame(width: 480)
                }
            }
            Variant("The stage") { GVoiceStage { Text("A shared screen").foregroundStyle(.white) }.frame(height: 160) }
        },
        GalleryEntry("GWeatherHeader", .organisms, others: ["GSkyGround", "GWeatherSymbol", "GSky"]) {
            Variant("Overcast") {
                GWeatherHeader("11°", symbol: "cloud.fill", lines: ["Overcast.", "Rain from 4 to 8."],
                               labels: [.init("Feels like 9°", icon: "thermometer.medium"), .init("14 km/h", icon: "wind")])
                    .padding(16)
                    .frame(width: 360)
                    .background(alignment: .top) { GSkyGround("cloud.fill") }
                    .clipped()
            }
        },
        GalleryEntry("GDayForecast", .organisms, others: ["GWeatherTone"]) {
            Variant("One chosen: click") {
                Live(0) { chosen in
                    GDayForecast([.init("Afternoon", value: "11°", symbol: "cloud.fill", sky: ["cloud.fill", "cloud.fill", "cloud.rain.fill"]),
                                  .init("Evening", value: "9°", symbol: "cloud.rain.fill", sky: ["cloud.rain.fill", "cloud.fill", "moon.stars.fill"]),
                                  .init("Tonight", value: "2°", symbol: "moon.stars.fill", sky: ["moon.stars.fill", "moon.stars.fill"]),
                                  .init("Tomorrow", value: "4°", symbol: "sun.max.fill", sky: ["cloud.sun.fill", "sun.max.fill"])],
                                 chosen: chosen, note: "Rain from 4",
                                 hours: [.init("Now", symbol: "cloud.fill", value: "11°", current: true),
                                         .init("15 h", symbol: "cloud.fill", value: "11°", chance: 0.3, rain: "30 %"),
                                         .init("16 h", symbol: "cloud.rain.fill", value: "10°", chance: 0.75, rain: "75 %")])
                        .frame(width: 360)
                }
            }
        },
        GalleryEntry("GForecastRow", .organisms, others: ["GSkyRibbon"]) {
            Variant("Dry, then wet") {
                VStack(spacing: 0) {
                    GForecastRow("Thursday", date: "31 Dec", symbol: "sun.max.fill", note: "Sunny", sky: ["sun.max.fill", "sun.max.fill", "moon.stars.fill"],
                                 high: "8°", low: "-7°")
                    GForecastRow("Friday", date: "1 Jan", symbol: "cloud.rain.fill", note: "Rain, 8 mm", sky: ["cloud.fill", "cloud.rain.fill", "cloud.fill"],
                                 rain: "90 %", high: "13°", low: "7°")
                }
                .frame(width: 360)
            }
        },
        GalleryEntry("GWeatherWidget", .organisms) {
            Variant("Small, medium, large") {
                HStack(alignment: .top, spacing: 16) {
                    weatherWidget(.small, width: 158, height: 158)
                    weatherWidget(.medium, width: 338, height: 158)
                    weatherWidget(.large, width: 338, height: 354)
                }
            }
        },
        GalleryEntry("GWeatherFigures", .organisms, others: ["GWeatherGauge"]) {
            Variant("Two columns") {
                GWeatherFigures([.init("Wind", value: "14 km/h", note: "Gusts at 43", gauge: .wind(45)),
                                 .init("Sun", value: "08:44 – 17:02", note: "3 h left", gauge: .daylight(rise: 0.36, set: 0.71, now: 0.58)),
                                 .init("Humidity", value: "72 %", note: "Pleasant", gauge: .water(0.72)), .init("UV", value: "1", note: "Low", gauge: .harm(0.09)),
                                 .init("Visibility", value: "18 km", note: "Clear", gauge: .level(0.9))], columns: 2)
                    .frame(width: 360)
            }
        },
    ] }

    private static func header(isWide: Bool) -> some View {
        GMediaHeader("Playlist", detail: "12 songs", kind: "Playlist", glow: .pink, isWide: isWide) {
            GCover(size: $0, artwork: Samples.picture.resizable())
        } actions: {
            Button("Play", systemImage: "play.fill") {}.buttonStyle(GButtonStyle(variant: .primary))
        }
    }

    private static func weatherWidget(_ size: GWeatherWidget.Size, width: CGFloat, height: CGFloat) -> some View {
        let date = Date(), symbols = ["cloud.rain.fill", "cloud.rain.fill", "cloud.fill", "cloud.moon.fill", "moon.stars.fill", "moon.stars.fill"]
        let glance = GWeatherGlance(
            place: "Paris",
            hours: symbols.enumerated().map { .init(start: date.addingTimeInterval(Double($0) * 3600), temperature: 11 - $0, symbol: $1, rain: $0 < 2 ? 75 : 0,
                                                    sky: "Raining.", next: "Clearing around 8.") },
            days: ["Thursday", "Friday", "Saturday", "Sunday", "Monday"].enumerated().map {
                .init(start: date.addingTimeInterval(Double($0 + 1) * 86_400), name: $1, symbol: "cloud.sun.fill", rain: $0 * 15, high: 10 + $0, low: 4 - $0)
            })
        return GWeatherWidget(glance, at: date, size: size, now: "Now", empty: "Open SkollN")
            .padding(16)
            .frame(width: width, height: height)
            .background(GWeatherWidget.ground(glance, at: date), in: .rect(cornerRadius: 24, style: .continuous))
    }

    private static func voiceTile(_ name: String, isSpeaking: Bool, sharing: String?) -> some View {
        GVoiceTile(isSpeaking: isSpeaking, sharing: sharing) {
            Samples.hue(name).opacity(0.3)
        } photo: {
            Samples.avatar(name, size: 56)
        } caption: {
            Text(name).foregroundStyle(.white)
        }
    }
}
