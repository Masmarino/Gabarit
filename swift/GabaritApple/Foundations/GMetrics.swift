#if canImport(SwiftUI)
import SwiftUI

enum GControlMetrics {
    #if os(macOS)
    static let height: CGFloat = 30
    static let compact: CGFloat = 28
    static let button: CGFloat = 30
    #else
    static let height: CGFloat = 44
    static let compact: CGFloat = 36
    static let button: CGFloat = 38
    #endif
    static let large: CGFloat = 44
}

public enum GFormMetrics {
    public static let readable: CGFloat = 680
    public static let column: CGFloat = 760
    public static let wide: CGFloat = 1160
    public static let sectionSpacing: CGFloat = 32
    #if os(macOS)
    public static let pageMargin: CGFloat = 40
    public static let sheetMargin: CGFloat = 24
    public static let rowHeight: CGFloat = 44
    public static let pageTop: CGFloat = 36
    static let touchTarget: CGFloat = 0
    #else
    public static let pageMargin: CGFloat = 20
    public static let sheetMargin: CGFloat = 20
    public static let rowHeight: CGFloat = 52
    public static let pageTop: CGFloat = 24
    static let touchTarget: CGFloat = 44
    #endif
}
#endif
