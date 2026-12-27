import AppKit
import Foundation
import GabaritApple

MainActor.assumeIsolated {
    let arguments = GalleryArguments(Array(CommandLine.arguments.dropFirst()))
    if arguments.has("check") { exit(GalleryCheck.run() ? 0 : 1) }
    GFonts.register()
    if let folder = arguments.positional.first {
        PictureCapture(folder: URL(fileURLWithPath: folder), sections: Set(arguments.positional.dropFirst()),
                       appearances: arguments.value("appearances").map { Set($0.split(separator: ",").map(String.init)) }).run()
    } else {
        GalleryApp(settings: GallerySettings(arguments: arguments)).run()
    }
}
