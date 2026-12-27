#if canImport(SwiftUI)
import SwiftUI

public struct GSegmentedControl<Value: Hashable>: View {
    @Binding var selection: Value
    let options: [(value: Value, title: String)]
    var label: String

    public init(_ label: String = "", selection: Binding<Value>, options: [(Value, String)]) {
        self.label = label
        _selection = selection
        self.options = options.map { (value: $0.0, title: $0.1) }
    }

    public var body: some View {
        GLensSegments(items: options.map(\.value), title: { value in options.first { $0.value == value }?.title ?? "" },
                      selection: $selection)
            .accessibilityLabel(label)
    }
}

struct GLensSegments<Value: Hashable>: View {
    let items: [Value]
    let title: (Value) -> String
    @Binding var selection: Value
    var fill = false
    @Namespace private var lens
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        HStack(spacing: 0) {
            ForEach(items, id: \.self) { item in
                let current = item == selection
                Button { gWithAnimation(GAnimation.bouncy, reduceMotion: reduceMotion) { selection = item } } label: {
                    GLive { hovering, pressed in
                        Text(title(item))
                            .font(GFont.callout.weight(current ? .semibold : .medium))
                            .foregroundStyle(current || hovering ? AnyShapeStyle(.gInk) : AnyShapeStyle(.gInk2))
                            .lineLimit(1)
                            .padding(.horizontal, 14)
                            .frame(maxWidth: fill ? .infinity : nil, minHeight: GControlMetrics.compact - 4)
                            .background {
                                if current {
                                    Color.clear
                                        .gLiquidControl(hovering: hovering, pressed: pressed)
                                        .matchedGeometryEffect(id: "lens", in: lens)
                                } else if hovering {
                                    GControlShape().fill(GColor.hover)
                                }
                            }
                            .contentShape(Capsule())
                            .gTouchTarget(height: GControlMetrics.compact - 4)
                    }
                }
                .buttonStyle(GLiveStyle())
                .accessibilityAddTraits(current ? .isSelected : [])
            }
        }
        .padding(2)
        .gLiquidGlass(interactive: false, thin: true)
        .fixedSize(horizontal: !fill, vertical: true)
        .gDimmedWhenDisabled()
        .accessibilityElement(children: .contain)
    }
}
#endif
