import GabaritApple
import SwiftUI

struct StatesPicture: View {
    private func row<V: View>(_ name: String, @ViewBuilder _ control: @escaping () -> V) -> some View {
        GridRow {
            Text(name).font(GFont.caption).foregroundStyle(.gInk2).gridColumnAlignment(.leading)
            control()
            control().environment(\.gPointerPreview, .hover)
            control().environment(\.gPointerPreview, .pressed)
            control().disabled(true)
        }
    }

    var body: some View {
        Grid(alignment: .center, horizontalSpacing: 14, verticalSpacing: 14) {
            GridRow {
                Color.clear.frame(width: 1, height: 1)
                ForEach(["Rest", "Hover", "Pressed", "Disabled"], id: \.self) { Text($0).font(GFont.headline).foregroundStyle(.gInk) }
            }
            row("Primary") { Button("Save") {}.buttonStyle(GButtonStyle(variant: .primary)) }
            row("Secondary") { Button("Reset") {}.buttonStyle(GButtonStyle(variant: .secondary)) }
            row("Ghost") { Button("Later") {}.buttonStyle(GButtonStyle(variant: .ghost)) }
            row("Danger") { Button("Delete") {}.buttonStyle(GButtonStyle(variant: .danger)) }
            row("Destructive") { Button("Leave", role: .destructive) {}.buttonStyle(GButtonStyle(variant: .secondary)) }
            row("Close") { GCloseButton(title: "Close") {} }
            row("Chips") { GPicker("", selection: .constant(1), options: [(1, "On"), (2, "Off")], style: .chips) }
            row("Segments") { GSegmentedControl(selection: .constant(1), options: [(1, "Day"), (2, "Week")]) }
            row("Menu") { GPicker("", selection: .constant(1), options: [(1, "Light"), (2, "Dark")]) }
            row("Switch") { Toggle("", isOn: .constant(true)).toggleStyle(GToggleStyle()).frame(width: 60) }
            row("Slider") { GSlider(value: .constant(0.5), in: 0...1).frame(width: 110) }
            row("Stepper") { GStepper("", value: .constant(3), in: 0...9) }
            row("Field") { Text("Florian").font(GFont.body).frame(width: 90, alignment: .leading).modifier(GFieldFrame()) }
            row("Sidebar") { GSidebarRow(title: "Privacy", symbol: "lock", selected: false).frame(width: 130) }
            row("Selected") { GSidebarRow(title: "Profile", symbol: "person", selected: true).frame(width: 130) }
            row("Menu line") { GMenuItem(title: "Reply", systemImage: "arrowshape.turn.up.left") {}.frame(width: 130) }
        }
    }
}
