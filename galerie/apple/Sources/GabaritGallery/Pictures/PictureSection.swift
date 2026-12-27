import GabaritApple
import SwiftUI

@MainActor
struct PictureSection {
    let name: String
    let width: CGFloat
    let view: AnyView

    init<V: View>(_ name: String, width: CGFloat = 640, _ view: V) {
        self.name = name
        self.width = width
        self.view = AnyView(view)
    }

    static var all: [PictureSection] {
        [
            PictureSection("glass", width: 760, GlassPicture()),
            PictureSection("states", width: 800, StatesPicture()),
            PictureSection("controls", ControlsPicture()),
            PictureSection("accent", AccentPicture()),
            PictureSection("forms", FormsPicture()),
            PictureSection("frame", FramePicture()),
            PictureSection("feedback", FeedbackPicture()),
            PictureSection("window", width: 700, WindowPicture()),
            PictureSection("overlays", OverlaysPicture()),
            PictureSection("sheet", width: 560, SheetPicture()),
        ]
    }

    func page(_ appearance: PictureAppearance) -> some View {
        view
            .frame(width: width)
            .padding(24)
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .gGround(appearance.ground)
            .environment(\.colorScheme, appearance.isDark ? .dark : .light)
    }
}

struct PictureAppearance {
    let name: String
    let ground: GGroundSpec

    var isDark: Bool { ground.mode == .dark }

    static let usual = [
        PictureAppearance(name: "light", ground: GGroundValues.light), PictureAppearance(name: "dark", ground: GGroundValues.dark),
        PictureAppearance(name: "aurore", ground: GGroundValues.aurore), PictureAppearance(name: "dore", ground: GGroundValues.dore),
    ]
    static let onDemand = [PictureAppearance(name: "dore-sans-accent", ground: GGroundValues.dore.withAccent(nil))]

    static func named(_ names: Set<String>?) -> [PictureAppearance] {
        guard let names else { return usual }
        return (usual + onDemand).filter { names.contains($0.name) }
    }
}
