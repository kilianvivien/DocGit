import SwiftUI

/// The columns of the Points panel once more, in SwiftUI over the same host. It exists to settle
/// decision D6 on a real Mac. It reads the same answer as the page and changes nothing.
enum ColumnsScreen {
    static func window(host: Host, project: ProjectWindow) -> NSWindow {
        let model = ColumnsModel(file: project.file, branch: project.branch)
        let window = NSWindow(contentViewController: NSHostingController(rootView: Columns(model: model)))
        window.title = "\(project.window?.title ?? "DocGit"): \(Words.now.columns)"
        window.setContentSize(NSSize(width: 980, height: 640))
        window.isReleasedWhenClosed = false
        window.isRestorable = false
        window.tabbingMode = .disallowed
        window.appearance = project.window?.appearance
        window.center()
        let request: Message = ["do": "points", "branch": project.branch]
        host.call(
            ["action": "run", "file": project.file, "request": request], window: project.number
        ) { model.read($0) }
        return window
    }
}

final class ColumnsModel: ObservableObject {
    struct Piece {
        enum Kind { case same, gone, new }
        let text: String
        let kind: Kind
    }
    struct Row: Identifiable {
        let id: String
        let base: String
        /// By source. Nothing: this source proposes no change.
        let wordings: [String: [Piece]]
    }
    struct Article: Identifiable {
        let id: String
        let title: String
        var rows: [Row]
    }

    let file, branch: String
    @Published var sources: [String] = []
    @Published var articles: [Article] = []
    @Published var loaded = false

    init(file: String, branch: String) {
        self.file = file
        self.branch = branch
    }

    func read(_ panel: Message) {
        sources = (panel["sources"] as? Message ?? [:]).keys.sorted()
        // The article of each block: the last heading before it.
        var place: [String: Int] = [:]
        var found = [Article(id: "start", title: "", rows: [])]
        for block in panel["doc"] as? [Message] ?? [] {
            guard let id = block["id"] as? String else { continue }
            if block["kind"] as? String == "heading" {
                let runs = block["runs"] as? [[Any]] ?? []
                let title = runs.compactMap { $0.first as? String }.joined()
                found.append(Article(id: id, title: title, rows: []))
            }
            place[id] = found.count - 1
        }
        for point in panel["points"] as? [Message] ?? [] {
            guard let key = point["key"] as? String else { continue }
            var block = String(key.prefix { $0 != "." })
            if block.hasPrefix("add-") { block.removeFirst(4) }
            found[place[block] ?? 0].rows.append(row(key, point))
        }
        articles = found.filter { !$0.rows.isEmpty }
        loaded = true
    }

    private func row(_ key: String, _ point: Message) -> Row {
        let groups = point["groups"] as? [Message] ?? []
        var wordings: [String: [Piece]] = [:]
        for (index, option) in (point["options"] as? [Message] ?? []).enumerated() {
            guard let source = option["source"] as? String else { continue }
            var pieces: [Piece] = []
            for group in groups {
                let base = group["base"] as? String ?? ""
                let words = group["words"] as? [String] ?? []
                let own = words.indices.contains(index) ? words[index] : base
                pieces.append(Piece(text: group["prefix"] as? String ?? "", kind: .same))
                if own == base {
                    pieces.append(Piece(text: base, kind: .same))
                } else {
                    pieces.append(Piece(text: base, kind: .gone))
                    pieces.append(Piece(text: own, kind: .new))
                }
            }
            if groups.isEmpty {
                let value = option["value"] as? Message
                pieces = [Piece(text: value?["text"] as? String ?? "", kind: .new)]
            }
            wordings[source] = pieces.filter { !$0.text.isEmpty }
        }
        let base = (point["base"] as? Message)?["text"] as? String ?? ""
        return Row(id: key, base: base, wordings: wordings)
    }
}

struct Columns: View {
    @ObservedObject var model: ColumnsModel
    @State private var draft = ""

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                Text(Words.now.trialNote).font(.callout).foregroundStyle(.secondary)
                if model.loaded && model.articles.isEmpty { Text(Words.now.noPoints) }
                ForEach(model.articles) { article in
                    VStack(alignment: .leading, spacing: 8) {
                        Text(article.title).font(.system(.title3, design: .serif).bold())
                            .accessibilityAddTraits(.isHeader)
                        Grid(alignment: .topLeading, horizontalSpacing: 18, verticalSpacing: 12) {
                            GridRow {
                                name(Words.now.starting)
                                ForEach(model.sources, id: \.self) { name($0) }
                            }
                            ForEach(article.rows) { row in
                                Divider()
                                GridRow {
                                    cell(Text(row.base))
                                    ForEach(model.sources, id: \.self) { source in
                                        cell(wording(row.wordings[source]))
                                    }
                                }
                            }
                        }
                    }
                }
                Text(Words.now.tryTyping).font(.callout).foregroundStyle(.secondary)
                TextEditor(text: $draft)
                    .font(.system(size: 16, design: .serif))
                    .frame(minHeight: 90)
                    .accessibilityLabel(Words.now.tryTyping)
            }
            .padding(24)
        }
        .frame(minWidth: 520, minHeight: 360)
    }

    private func name(_ text: String) -> some View {
        Text(text).font(.headline).frame(maxWidth: .infinity, alignment: .leading)
    }
    private func cell(_ text: Text) -> some View {
        text.font(.system(size: 16, design: .serif)).textSelection(.enabled)
            .frame(maxWidth: .infinity, alignment: .leading)
            .fixedSize(horizontal: false, vertical: true)
    }
    private func wording(_ pieces: [ColumnsModel.Piece]?) -> Text {
        guard let pieces else { return Text(verbatim: "–").foregroundColor(.secondary) }
        var all = AttributedString()
        for piece in pieces {
            var part = AttributedString(piece.text)
            // Never by colour alone.
            if piece.kind == .gone {
                part.strikethroughStyle = .single
                part.foregroundColor = .secondary
            }
            if piece.kind == .new {
                part.underlineStyle = .single
                part.foregroundColor = .accentColor
            }
            all += part
        }
        return Text(all)
    }
}
