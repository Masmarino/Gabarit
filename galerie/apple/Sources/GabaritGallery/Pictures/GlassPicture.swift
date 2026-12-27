import GabaritApple
import SwiftUI

private struct Conversation: Identifiable {
    let id: String
    let initial: String
    let hue: Color
    let last: String
    let time: String
}

struct GlassPicture: View {
    @State private var chosen: String? = "Camille Roux"
    @State private var query = ""
    private let conversations = [
        Conversation(id: "Camille Roux", initial: "C", hue: .orange, last: "A message that disappears", time: "08:28"),
        Conversation(id: "Friday dinner", initial: "R", hue: .teal, last: "Hugo is writing…", time: "08:27"),
        Conversation(id: "Marie Dupont", initial: "M", hue: .pink, last: "You: With pleasure", time: "08:26"),
        Conversation(id: "Hugo Petit", initial: "H", hue: .blue, last: "You: I will look at home", time: "05:25"),
    ]

    var body: some View {
        VStack(alignment: .leading, spacing: 22) {
            VStack(alignment: .leading, spacing: 4) {
                Text("FRIDAY 13 NOVEMBER").font(GFont.caption.weight(.semibold)).foregroundStyle(.gInk2)
                Text("Good morning").font(GFont.display).foregroundStyle(.gInk)
                Text("The ground, the surfaces, the glass that floats.").font(GFont.body).foregroundStyle(.gInk2)
            }
            HStack(alignment: .top, spacing: GSpacing.gap) {
                ForEach([("Thin", GGlassDensity.thin), ("Regular", .regular), ("Thick", .thick)], id: \.0) { name, density in
                    VStack(alignment: .leading, spacing: 6) {
                        Text(name).font(GFont.headline).foregroundStyle(.gInk)
                        Text("A long text reads on the glass: dense enough, the ground a whisper behind.")
                            .font(GFont.callout).foregroundStyle(.gInk2)
                            .fixedSize(horizontal: false, vertical: true)
                        Text("Discreet").font(GFont.caption).foregroundStyle(.gInk3)
                    }
                    .padding(16)
                    .frame(maxWidth: .infinity, minHeight: 130, alignment: .topLeading)
                    .gGlass(density)
                }
            }
            HStack(alignment: .top, spacing: GSpacing.gap) {
                VStack(alignment: .leading, spacing: 8) {
                    HStack {
                        Text("Messages").font(GFont.title3).foregroundStyle(.gInk)
                        Spacer()
                        Button("New message", systemImage: "square.and.pencil") {}.buttonStyle(GGlassDiscStyle(size: 28))
                    }
                    ForEach(conversations) { conversation in
                        Button { chosen = conversation.id } label: {
                            GConversationRow(conversation.id, when: conversation.time) {
                                GInitialDisc(conversation.initial, size: 36, font: GFont.headline, ground: conversation.hue)
                            } extract: {
                                Text(conversation.last).font(GFont.callout).foregroundStyle(.gInk2)
                            }
                            .padding(.horizontal, 12)
                        }
                        .buttonStyle(GConversationRowStyle(isSelected: chosen == conversation.id, onGlass: true))
                    }
                }
                .padding(12)
                .gGlass(.regular)
                .frame(width: 400)
                VStack(alignment: .leading, spacing: 16) {
                    HStack(spacing: 8) {
                        Image(systemName: "magnifyingglass").foregroundStyle(.gInk2)
                        TextField("", text: $query, prompt: Text("Search").foregroundStyle(.gInk3))
                            .textFieldStyle(.plain).font(GFont.body).foregroundStyle(.gInk)
                    }
                    .padding(.horizontal, 14)
                    .frame(height: 36)
                    .gGlassHollow(in: Capsule())
                    HStack(spacing: 10) {
                        GComposerButton("plus", title: "Add", size: 36) {}
                        GComposerButton("phone", title: "Call", size: 36) {}
                        GComposerButton("video", title: "Video", size: 36) {}
                    }
                    GToastLabel(text: "Link copied", systemImage: "link")
                    Spacer(minLength: 0)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
    }
}
