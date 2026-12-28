import GabaritApple
import SwiftUI

extension GalleryEntry {
    static var mediaMolecules: [GalleryEntry] { [
        GalleryEntry("GMediaRow", .molecules) {
            Variant("Compact") {
                GMediaRow("A song", detail: "An artist", duration: "3:12") { cover($0) } action: {}
                GMediaRow("Playing", detail: "An artist", isPlaying: true) { cover($0) } action: {}
            }
            Variant("Wide: hover it") {
                GMediaRow("A song", detail: "An artist", number: 1, duration: "3:12", isWide: true) { cover($0) } action: {}
                GMediaRow("A song", detail: "An artist", duration: "3:12", isWide: true) { cover($0) } action: {}
            }
        },
        GalleryEntry("GCoverTile", .molecules) {
            HStack(alignment: .top, spacing: 18) {
                GCoverTile("Playlist", detail: "12 songs", width: 110) { cover(110) }
                GCoverTile("Album", detail: "An artist", width: 150, isLarge: true) { cover(150) }
            }
        },
        GalleryEntry("GCoverRow", .molecules) { GCoverRow("Playlist", detail: "12 songs") { cover(48) } },
        GalleryEntry("GMediaTile", .molecules) {
            HStack { GMediaTile { Samples.picture.resizable() }; GMediaTile(isBusy: true) { Samples.picture.resizable() } }.frame(width: 360)
        },
        .phoneOnly("GThumbnailStrip", .molecules),
        GalleryEntry("GMediaProgress", .molecules, others: ["gMediaRim"]) {
            Live(0.6) { value in
                Samples.picture.resizable().overlay { GMediaProgress(value.wrappedValue) }.frame(width: 220, height: 140).gMediaRim()
                GSlider(value: value, in: 0...1).frame(width: 220)
            }
        },
        GalleryEntry("GMediaCaption", .molecules, others: ["gOverMediaField"]) {
            OverMedia {
                VStack(spacing: 16) {
                    GMediaCaption("What a view")
                    Live("") { TextField("Reply", text: $0).textFieldStyle(.plain).foregroundStyle(.white).gOverMediaField() }
                }
                .frame(width: 280)
            }
        },
    ] }

    private static func cover(_ size: CGFloat) -> some View { GCover(size: size, artwork: Samples.picture.resizable()) }
}
