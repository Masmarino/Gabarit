import GabaritApple
import SwiftUI

extension GalleryEntry {
    static var pages: [GalleryEntry] { [
        GalleryEntry("GReadingPage", .pages) {
            Variant("Centered") {
                GReadingPage(width: 420, centered: true) {
                    GSectionHeader("A page to read")
                    Text(Samples.long).foregroundStyle(.gInk)
                }
                .frame(height: 240)
            }
            Variant("Full width") { GReadingPage { Text(Samples.long).foregroundStyle(.gInk) }.frame(height: 120) }
        },
        GalleryEntry("GIntroductionPage", .pages) {
            GIntroductionPage(title: "Welcome", text: "A few words before you start.",
                              points: [("lock", "Your messages are encrypted."), ("person.2", "Invite the people you know.")]) { GHeroSymbol("hand.wave") }
                .frame(height: 520)
        },
        .phoneOnly("GIntroduction", .pages),
    ] }
}
