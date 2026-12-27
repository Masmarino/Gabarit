import GabaritApple
import SwiftUI

struct ControlsPicture: View {
    @State private var on = true
    @State private var off = false
    @State private var choice = 1
    @State private var value = 0.6
    @State private var count = 3
    @State private var segment = "Day"
    @State private var note = "A long text, on several lines, in a field with a row's corners."

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Controls").font(GFont.title2).foregroundStyle(.gInk)
            HStack(spacing: 10) {
                Button("Primary") {}.buttonStyle(GButtonStyle(variant: .primary))
                Button("Secondary") {}.buttonStyle(GButtonStyle())
                Button("Ghost") {}.buttonStyle(GButtonStyle(variant: .ghost))
                Button("Danger") {}.buttonStyle(GButtonStyle(variant: .danger))
                Button("Delete", role: .destructive) {}.buttonStyle(GButtonStyle())
                GCloseButton {}
            }
            Toggle(isOn: $on) { Text("Notifications"); Text("A sentence that explains the setting.") }.toggleStyle(GToggleStyle())
            Toggle("Off", isOn: $off).toggleStyle(GToggleStyle())
            VStack(alignment: .leading, spacing: 6) {
                Text("Name").font(GFont.caption.weight(.semibold)).foregroundStyle(GColor.textSecondary)
                Text("Florian").frame(maxWidth: .infinity, alignment: .leading).foregroundStyle(GColor.textPrimary).modifier(GFieldFrame())
            }
            GPicker("Appearance", selection: $choice, options: [(0, "System"), (1, "Light"), (2, "Dark")])
            GPicker("Size", selection: $choice, options: [(0, "Small"), (1, "Medium"), (2, "Large")], style: .chips)
            GSegmentedControl("Period", selection: $segment, options: [("Day", "Day"), ("Week", "Week"), ("Month", "Month")])
            GSlider(value: $value, in: 0...1)
            GStepper("Reminders", value: $count, in: 0...10)
            TextField("Note", text: $note, axis: .vertical).lineLimit(2...3).textFieldStyle(.plain).modifier(GFieldFrame(multiline: true))
            HStack {
                GBadge("Label")
                ForEach([GTone.success, .warning, .error, .info], id: \.self) { tone in
                    GBadge("state", tone: tone)
                }
                Spacer()
            }
        }
        .padding(24)
        .gSurface(RoundedRectangle(cornerRadius: GRadius.glass, style: .continuous))
    }
}
