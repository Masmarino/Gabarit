import GabaritApple
import SwiftUI

extension GalleryEntry {
    static var foundations: [GalleryEntry] { grounds + surfaces + decorations + interactions + [
        .phoneOnly("GHorizontalPan", .foundations),
        .phoneOnly("GVerticalPan", .foundations),
        .phoneOnly("GToolbarItem", .foundations, others: ["GToolbarItemGroup", "gFrameToolbar"]),
    ] }

    private static var grounds: [GalleryEntry] { [
        GalleryEntry("GGround", .foundations, others: ["gGround", "gPageGround"]) {
            LazyVGrid(columns: [GridItem(.adaptive(minimum: 170), spacing: 16)], spacing: 16) {
                ForEach(GGroundValues.all, id: \.name) { ground in
                    VStack(alignment: .leading, spacing: 4) {
                        Text(ground.name).font(GFont.headline).foregroundStyle(.gInk)
                        Text("Secondary").font(GFont.callout).foregroundStyle(.gInk2)
                        Text("Accent").font(GFont.callout.weight(.semibold)).foregroundStyle(.gAccentText)
                    }
                    .frame(maxWidth: .infinity, minHeight: 100, alignment: .topLeading).padding(14)
                    .gGround(ground)
                    .clipShape(RoundedRectangle(cornerRadius: GRadius.lg, style: .continuous))
                }
            }
        },
        GalleryEntry("GInk", .foundations) {
            Text("Primary ink").foregroundStyle(.gInk)
            Text("Secondary ink").foregroundStyle(.gInk2)
            Text("Discreet ink").foregroundStyle(.gInk3)
        },
        GalleryEntry("GAccentStyle", .foundations) {
            HStack(spacing: 16) {
                GDot(.gAccent, size: 40)
                Text("Text in the accent").font(GFont.body.weight(.semibold)).foregroundStyle(.gAccentText)
                Text("On the accent").foregroundStyle(.gOnAccent).padding(12).background(.gAccent, in: GControlShape())
                Text("Selection").foregroundStyle(.gInk).padding(12).background(GAccentStyle(.selectedFill), in: GControlShape())
            }
        },
        GalleryEntry("GFont", .foundations) {
            let fonts: [(String, Font)] = [
                ("Display", GFont.display), ("Large title", GFont.largeTitle), ("Title", GFont.title), ("Title 2", GFont.title2),
                ("Title 3", GFont.title3), ("Headline", GFont.headline), ("Body", GFont.body), ("Callout", GFont.callout),
                ("Subheadline", GFont.subheadline), ("Footnote", GFont.footnote), ("Caption", GFont.caption), ("Mono", GFont.mono),
            ]
            ForEach(fonts, id: \.0) { name, font in Text(name).font(font).foregroundStyle(.gInk) }
        },
        GalleryEntry("GTone", .foundations) {
            ForEach(GTone.allCases, id: \.self) { tone in
                HStack(spacing: 14) {
                    GDot(tone.base, size: 24)
                    GDot(tone.fill, size: 24)
                    Text("Text").foregroundStyle(tone.text)
                    Text("On its tint").foregroundStyle(tone.tintText).padding(8).background(tone.tint, in: GControlShape())
                }
            }
        },
    ] }

    private static var surfaces: [GalleryEntry] { [
        GalleryEntry("gGlass", .foundations) {
            ForEach([("Thin", GGlassDensity.thin), ("Regular", .regular), ("Thick", .thick)], id: \.0) { name, density in
                Variant(name) { Text(Samples.long).foregroundStyle(.gInk).padding(16).gGlass(density) }
            }
        },
        GalleryEntry("gLiquidGlass", .foundations) {
            Variant("Flat") { Text("Floats over the page").foregroundStyle(.gInk).padding(16).gLiquidGlass() }
            Variant("Thin") { Text("Floats over the page").foregroundStyle(.gInk).padding(16).gLiquidGlass(thin: true) }
            Variant("The system's glass") {
                Text("Floats over the page").foregroundStyle(.gInk).padding(16).gLiquidGlass(in: Capsule(), keepGlass: true)
            }
        },
        GalleryEntry("gLiquidControl", .foundations) {
            Variant("Plain") { Text("Control").foregroundStyle(.gInk).padding(12).gLiquidControl() }
            Variant("Hovered, pressed") {
                HStack {
                    Text("Hovered").foregroundStyle(.gInk).padding(12).gLiquidControl(hovering: true)
                    Text("Pressed").foregroundStyle(.gInk).padding(12).gLiquidControl(pressed: true)
                }
            }
            Variant("Prominent") { Text("Accent").foregroundStyle(.white).padding(12).gLiquidControl(prominent: .danger) }
        },
        GalleryEntry("gGlassHollow", .foundations) { Text("A field's hollow").foregroundStyle(.gInk).padding(12).gGlassHollow(in: GControlShape()) },
        GalleryEntry("GControlShape", .foundations) { GControlShape().fill(.gAccent).frame(width: 160, height: 40) },
        GalleryEntry("gSurface", .foundations, others: ["gContentCard", "gGlassBlock", "gCardDepth"]) {
            let shape = RoundedRectangle(cornerRadius: GRadius.lg, style: .continuous)
            Variant("Surface") { Text("Surface").foregroundStyle(.gInk).padding(16).gSurface(shape) }
            Variant("Tinted surface") { Text("Surface").foregroundStyle(.gInk).padding(16).gSurface(shape, tint: GColor.accent) }
            Variant("Content card") { Text("Card").foregroundStyle(.gInk).padding(16).gContentCard() }
            Variant("Glass block, whose cards are bare") { Text("Card").foregroundStyle(.gInk).padding(16).gContentCard().gGlassBlock() }
            Variant("Opaque card") { Text("Card").foregroundStyle(.gInk).padding(16).gCardDepth(shape, fill: GColor.surfaceOpaque) }
        },
        GalleryEntry("gMessageGround", .foundations) {
            Variant("Someone else's") { Text("Hello").foregroundStyle(.gInk).padding(12).gMessageGround(own: nil, in: UnevenRoundedRectangle.gBubble(own: false)) }
            Variant("One's own") { Text("Hello").foregroundStyle(.white).padding(12).gMessageGround(own: .blue, in: UnevenRoundedRectangle.gBubble(own: true)) }
        },
    ] }

    private static var decorations: [GalleryEntry] { [
        GalleryEntry("gPlate", .foundations, others: ["gRoundPlate", "gPill"]) {
            Variant("Plate") { Text("Plate").foregroundStyle(.gInk).padding(12).gPlate() }
            Variant("Round plate") { Image(systemName: "star").foregroundStyle(.gInk).gRoundPlate(GColor.track, inset: 12) }
            Variant("Pill") { Text("Pill").foregroundStyle(.gInk).gPill(GColor.track, insets: CGSize(width: 14, height: 6)) }
        },
        GalleryEntry("gOutline", .foundations, others: ["gRoundOutline", "gOutlinedCard", "gPictureFrame"]) {
            Variant("Outline") { Text("Outline").foregroundStyle(.gInk).padding(12).gOutline() }
            Variant("Round outline") { Samples.avatar("Alice", size: 48).gRoundOutline(GColor.accent, width: 3) }
            Variant("Outlined card") { Text("Card").foregroundStyle(.gInk).padding(16).gOutlinedCard() }
            Variant("Picture frame") { Samples.picture.resizable().frame(width: 180, height: 120).gPictureFrame() }
        },
        GalleryEntry("gSelectionRing", .foundations, others: ["gSpeakingRing"]) {
            Variant("Selected: click") {
                Live(true) { on in
                    Button { on.wrappedValue.toggle() } label: { Text("Tile").foregroundStyle(.gInk).padding(16).gPlate().gSelectionRing(on.wrappedValue, radius: GRadius.lg) }
                        .buttonStyle(.plain)
                }
            }
            Variant("Speaking") { Samples.avatar("Bruno", size: 48).gSpeakingRing(true).padding(8) }
        },
        GalleryEntry("gLifted", .foundations, others: ["gIconShadow", "gShadow"]) {
            HStack(spacing: 32) {
                GIconTile("star", color: .orange, size: 56).gLifted(true)
                GIconTile("star", color: .teal, size: 56).gIconShadow()
                GIconTile("star", color: .pink, size: 56).gShadow(GShadowValues.card)
            }
            .padding(20)
        },
        GalleryEntry("gFadeDown", .foundations, others: ["gScrollFade"]) {
            Variant("Fades down") { Samples.picture.resizable().frame(width: 240, height: 120).gFadeDown(from: 0.4) }
            Variant("Fades at both ends") { Samples.picture.resizable().frame(width: 240, height: 120).gScrollFade(top: true, bottom: true, height: 120) }
        },
    ] }

    private static var interactions: [GalleryEntry] { [
        GalleryEntry("GLiveStyle", .foundations, others: ["gPointer", "gDimmedWhenDisabled", "gPressScale"]) {
            Variant("A sidebar row that follows the press") {
                Button {} label: { GSidebarRow(title: "Press me", symbol: "hand.tap", selected: false) }.buttonStyle(GLiveStyle()).frame(width: 240)
            }
            Variant("The pointer of a link") { Text("Hover me").foregroundStyle(.gInk).gPointer() }
            Variant("Dimmed when disabled") { Text("Disabled").foregroundStyle(.gInk).gDimmedWhenDisabled().disabled(true) }
            Variant("Shrinks when pressed") {
                Live(false) { on in
                    Toggle("Pressed", isOn: on).toggleStyle(GToggleStyle()).frame(width: 200)
                    GIconTile("star", color: .orange, size: 56).gPressScale(on.wrappedValue, to: 0.85)
                }
            }
        },
        GalleryEntry("GHover", .foundations) {
            GHover { hovering in Text(hovering ? "Under the pointer" : "Hover me").foregroundStyle(.gInk).padding(12).gPlate() }
        },
        GalleryEntry("gPageAppear", .foundations) {
            Live(0) { page in
                Button("Next page") { page.wrappedValue += 1 }.buttonStyle(GButtonStyle())
                Text("Page \(page.wrappedValue + 1)").font(GFont.title).foregroundStyle(.gInk).gPageAppear(value: page.wrappedValue)
            }
        },
        GalleryEntry("gFormBare", .foundations) {
            GForm {
                Section("One row in the card, one on the page") { Text("In the card") }
                Section { GTextField("Bare", text: .constant("On the page")).gFormBare() }
            }
            .frame(height: 260)
        },
    ] }
}
