struct GalleryArguments {
    let positional: [String]
    private let options: [String]

    init(_ arguments: [String]) {
        positional = arguments.filter { !$0.hasPrefix("--") }
        options = arguments.filter { $0.hasPrefix("--") }
    }

    func has(_ name: String) -> Bool { options.contains("--\(name)") }

    func value(_ name: String) -> String? {
        let prefix = "--\(name)="
        return options.first { $0.hasPrefix(prefix) }.map { String($0.dropFirst(prefix.count)) }
    }
}
