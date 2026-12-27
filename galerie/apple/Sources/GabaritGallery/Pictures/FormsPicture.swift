import GabaritApple
import SwiftUI

struct FormsPicture: View {
    @State private var on = true
    @State private var name = "Florian"

    var body: some View {
        VStack(alignment: .leading, spacing: 18) {
            GForm {
                Section {
                    Toggle(isOn: $on) { Text("Show previews"); Text("The first words of a message.") }
                    LabeledContent("Devices", value: "3")
                    TextField("Name", text: $name)
                    GFormButtons {
                        Button("Reset") {}.buttonStyle(GButtonStyle())
                        Button("Save") {}.buttonStyle(GButtonStyle(variant: .primary))
                    }
                } header: {
                    Text("Messages")
                } footer: {
                    Text("Muted conversations never ring.")
                }
                Section("Sounds") {
                    Toggle("Sounds", isOn: $on)
                    LabeledContent("Ringtone", value: "Pebble")
                }
                Section {
                    GSheetButton(title: "Create") {}
                }
            }
            .environment(\.gFormTitle, GFormTitle(title: "Notifications", summary: "What reaches you, and when."))
            .frame(height: 640)
            VStack(alignment: .leading, spacing: 2) {
                GSidebarRow(title: "Profile", symbol: "person.crop.circle", selected: true)
                GSidebarRow(title: "Notifications", symbol: "bell", selected: false, detail: "12")
                GSidebarRow(title: "Privacy", symbol: "lock", selected: false, warns: true)
            }
            .frame(width: 240)
            .padding(.horizontal, 40)
        }
    }
}
