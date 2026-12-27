import GabaritApple
import SwiftUI

struct OverlaysPicture: View {
    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            GSheetTitle(title: "New space", summary: "A place to share with a few people.", back: {}) {}
            GForm {
                Section {
                    Button("Invite people") {}
                    Button("Leave the space", role: .destructive) {}
                } header: {
                    Text("Members")
                } footer: {
                    Text("They can leave at any time.")
                }
            }
            .frame(height: 220)
        }
        .gSheetGround()
        .clipShape(RoundedRectangle(cornerRadius: GRadius.glass, style: .continuous))
    }
}
