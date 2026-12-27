public enum GButtonVariant: Sendable { case primary, secondary, ghost, danger }

public enum GTone: Sendable, CaseIterable { case success, warning, error, info }

public enum GPickerStyle: Sendable { case menu, chips }

public enum GGlassDensity: Sendable, Hashable, CaseIterable {
    case thin, regular, thick

    public func opacity(_ kind: GGlassKind) -> Double {
        switch self {
        case .thin: kind.values.thin
        case .regular: kind.values.regular
        case .thick: kind.values.thick
        }
    }
}
