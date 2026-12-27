import GabaritApple
import SwiftUI

struct FeedbackPicture: View {
    var body: some View {
        VStack(alignment: .leading, spacing: 18) {
            HStack(spacing: 8) {
                GBadge("Article", systemImage: "doc.text")
                GBadge("Synced", tone: .success)
                GBadge("Offline", tone: .warning)
                GBadge("Error", tone: .error)
                GBadge("New", systemImage: "sparkles", tone: .info)
            }
            VStack(alignment: .leading, spacing: 8) {
                GSkeleton(height: 16).frame(width: 260)
                GSkeleton(height: 16).frame(width: 200)
                GSkeleton(height: 60, cornerRadius: GRadius.md)
            }
            GTypingDots(label: "Writing")
            GToastLabel(text: "Link copied", systemImage: "link")
            GEmptyState(systemImage: "tray", title: "No messages yet", message: "Start a conversation with a contact.",
                        actionTitle: "New conversation", actionSystemImage: "square.and.pencil") {}
                .frame(height: 260)
        }
    }
}
