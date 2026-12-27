import GabaritApple
import SwiftUI

extension GalleryEntry {
    static var mediaAtoms: [GalleryEntry] { portraits + symbols + media }

    private static var portraits: [GalleryEntry] { [
        GalleryEntry("GAvatar", .atoms) {
            HStack(spacing: 18) {
                Samples.avatar("Alice", size: 28)
                Samples.avatar("Bruno", size: 48)
                GAvatar(name: "Chloe", color: .pink, size: 48, image: Samples.picture)
                GAvatar(name: "David", color: .blue, size: 48, pulsing: true)
            }
            .padding(12)
        },
        GalleryEntry("GAvatarStack", .atoms) { GAvatarStack(Samples.people, size: 40) { Samples.avatar($0, size: 40) } },
        GalleryEntry("GPhotoDisc", .atoms) { HStack { GPhotoDisc(image: Samples.picture, size: 56); GPhotoDisc(image: nil, size: 56) } },
        GalleryEntry("GInitialFill", .atoms) { GInitialFill(name: "Alice", color: .orange, size: 56).frame(width: 56, height: 56) },
        GalleryEntry("GInitialDisc", .atoms) { GInitialDisc("A", size: 48, font: GFont.title2, ground: .teal) },
        GalleryEntry("GInitials", .atoms) { GInitials("GB", size: 56, ground: Color.indigo).frame(width: 56, height: 56) },
        GalleryEntry("GEntityIcon", .atoms) {
            HStack(spacing: 14) {
                GEntityIcon(image: Samples.picture, size: 56, radius: 14) { EmptyView() }
                GEntityIcon(image: nil, size: 56, radius: 14, rim: .white) { GInitials("GB", size: 56, ground: Color.teal) }
            }
        },
        GalleryEntry("GStoryRing", .atoms) {
            HStack(spacing: 16) {
                GStoryRing(isFresh: true) { Samples.avatar("Alice", size: $0) }
                GStoryRing(isFresh: false) { Samples.avatar("Bruno", size: $0) }
                GStoryRing(isFresh: nil, isBusy: true) { Samples.avatar("Chloe", size: $0) }
            }
        },
    ] }

    private static var symbols: [GalleryEntry] { [
        GalleryEntry("GIconTile", .atoms) { HStack { GIconTile("bell", color: .orange); GIconTile("person.3.fill", color: .blue, size: 48) } },
        GalleryEntry("GSymbolDisc", .atoms) {
            HStack(spacing: 14) {
                GSymbolDisc("phone.fill", size: 48, font: GFont.title3, ground: Color.green)
                GSymbolDisc("star.fill", size: 48, font: GFont.title3, ground: Color.indigo, radius: 12, rim: .white)
            }
        },
        GalleryEntry("GFramedSymbol", .atoms) { GFramedSymbol("tray") },
        GalleryEntry("GHeroSymbol", .atoms) { GHeroSymbol("lock.shield") },
        GalleryEntry("GSymbolFill", .atoms) { GSymbolFill("photo", font: GFont.title2, ground: .indigo).frame(width: 90, height: 60) },
        GalleryEntry("GPlaceholder", .atoms) { GPlaceholder { Image(systemName: "photo").foregroundStyle(.gInk2) }.frame(width: 160, height: 90) },
        GalleryEntry("GCanvas", .atoms) { GCanvas(.indigo) { Text("Canvas").foregroundStyle(.white) }.frame(width: 220, height: 110) },
        GalleryEntry("GBannerPlaceholder", .atoms) { GBannerPlaceholder().frame(width: 320, height: 100) },
    ] }

    private static var media: [GalleryEntry] { [
        GalleryEntry("GCover", .atoms, others: ["gCoverShadow"]) {
            HStack(spacing: 32) {
                GCover(size: 90, artwork: Samples.picture.resizable()).gCoverShadow()
                GCover(size: 90, isRound: true, artwork: EmptyView?.none)
            }
            .padding(.bottom, 24)
        },
        GalleryEntry("GRankDisc", .atoms) { GRankDisc(1) },
        GalleryEntry("GMediaToggleFace", .atoms, others: ["gMediaPatch"]) {
            OverMedia { Live(true) { on in Button { on.wrappedValue.toggle() } label: { GMediaToggleFace("shuffle", isOn: on.wrappedValue) }.buttonStyle(.plain) } }
        },
        GalleryEntry("GOverMediaButton", .atoms, others: ["GOverMediaFace"]) {
            OverMedia { HStack { GOverMediaButton("xmark", title: "Close") {}; GOverMediaFace("bolt.fill") } }
        },
        GalleryEntry("GScrubber", .atoms) { OverMedia { Live(40.0) { GScrubber(value: $0, in: 0...180).frame(width: 280) } } },
        GalleryEntry("GMediaLabel", .atoms) { OverMedia { HStack { GMediaLabel("0:42"); GMediaLabel("Alice", symbol: "mic.slash.fill") } } },
        GalleryEntry("GStoryBars", .atoms) { OverMedia { GStoryBars(count: 4, index: 1, progress: 0.4).frame(width: 260) } },
        GalleryEntry("GRecordDisc", .atoms) {
            Live(false) { on in Button { on.wrappedValue.toggle() } label: { GRecordDisc(isRecording: on.wrappedValue) }.buttonStyle(.plain) }
        },
        GalleryEntry("GRecordingDot", .atoms) { GRecordingDot() },
        GalleryEntry("GPlayDisc", .atoms) {
            HStack(spacing: 14) {
                Live(false) { on in
                    Button { on.wrappedValue.toggle() } label: { GPlayDisc(isPlaying: on.wrappedValue, ink: .white, ground: .indigo) }.buttonStyle(.plain)
                }
                GPlayDisc(isPlaying: false, isLoading: true, ink: .white, ground: .indigo)
                GPlayDisc(isPlaying: false, hasFailed: true, ink: .white, ground: .indigo)
            }
            .foregroundStyle(.white)
        },
        GalleryEntry("GSpeedChip", .atoms) {
            Live(1) { speed in GSpeedChip("\(speed.wrappedValue)×", ink: GColor.textPrimary, description: "Speed") { speed.wrappedValue = speed.wrappedValue % 3 + 1 }.foregroundStyle(.gInk) }
        },
        GalleryEntry("GWaveform", .atoms) {
            Live(0.4) { progress in
                GWaveform(levels: Samples.levels, progress: progress.wrappedValue, played: GColor.accent, rest: GColor.track).frame(width: 260, height: 40)
                GSlider(value: progress, in: 0...1).frame(width: 260)
            }
        },
        GalleryEntry("GLevelBars", .atoms) { GLevelBars(levels: Samples.bars, progress: 0.5, played: GColor.accent, rest: GColor.track) },
        GalleryEntry("GVoiceMark", .atoms) { HStack { GVoiceMark(); GVoiceMark(small: true) } },
    ] }
}
