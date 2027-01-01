import UniformTypeIdentifiers
import WebKit

/// Gives the page its own files, from inside the app. Nothing else can be loaded.
final class PageFiles: NSObject, WKURLSchemeHandler {
    static let scheme = "docgit"
    static let rules = """
        default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'none'; img-src blob:; \
        base-uri 'none'; form-action 'none'
        """
    private static let kinds = [
        "index.html": "text/html", "app.js": "text/javascript",
        "chunk.js": "text/javascript", "later.js": "text/javascript", "style.css": "text/css",
        "editor.css": "text/css", "tutorial.js": "text/javascript", "licences.js": "text/javascript", "LICENSES.txt": "text/plain",
    ]

    static func read(_ name: String) -> Data? {
        guard kinds[name] != nil, let folder = Bundle.main.resourceURL else { return nil }
        return try? Data(contentsOf: folder.appendingPathComponent("page/" + name))
    }

    func webView(_ webView: WKWebView, start task: WKURLSchemeTask) {
        let path = task.request.url?.path ?? ""
        let name = path.isEmpty || path == "/" ? "index.html" : String(path.dropFirst())
        let data = Self.read(name)
        task.answer(data, kind: Self.kinds[name] ?? "text/plain", rules: Self.rules)
    }
    func webView(_ webView: WKWebView, stop task: WKURLSchemeTask) {}
}

extension WKURLSchemeTask {
    func answer(_ data: Data?, kind: String, rules: String) {
        guard let url = request.url,
            let response = HTTPURLResponse(
                url: url, statusCode: data == nil ? 404 : 200, httpVersion: "HTTP/1.1",
                headerFields: [
                    "Content-Type": kind + "; charset=utf-8", "Content-Security-Policy": rules,
                    "X-Content-Type-Options": "nosniff", "Cache-Control": "no-store",
                ])
        else { return }
        didReceive(response)
        didReceive(data ?? Data())
        didFinish()
    }
}

/// The page. A project dropped on it opens where it is, instead of as a copy.
final class PageView: WKWebView {
    var openDropped: ((URL) -> Void)?

    /// Spelling, copy and paste stay. What belongs to a browser goes.
    override func willOpenMenu(_ menu: NSMenu, with event: NSEvent) {
        super.willOpenMenu(menu, with: event)
        let names = [
            "Reload", "GoBack", "GoForward", "OpenLinkInNewWindow", "DownloadLinkedFile",
            "OpenFrameInNewWindow",
        ].map { "WKMenuItemIdentifier" + $0 }
        for item in menu.items where names.contains(item.identifier?.rawValue ?? "") {
            menu.removeItem(item)
        }
    }

    override func performDragOperation(_ info: NSDraggingInfo) -> Bool {
        let dropped = info.draggingPasteboard.readObjects(
            forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true])
        if let files = dropped as? [URL], let file = files.first, files.count == 1, file.isProject {
            openDropped?(file)
            return true
        }
        return super.performDragOperation(info)
    }
}

extension URL {
    var isProject: Bool { pathExtension.lowercased() == "docgit" }
}

/// The strip behind the toolbar. The page would otherwise take the mouse there, and the window
/// could not be moved.
final class WindowGrip: NSView {
    override var mouseDownCanMoveWindow: Bool { true }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

    override func mouseDown(with event: NSEvent) {
        guard let window else { return }
        guard event.clickCount == 2 else { return window.performDrag(with: event) }
        // What a double click does is set in System Settings.
        switch UserDefaults.standard.string(forKey: "AppleActionOnDoubleClick") {
        case "None", "No Action": break
        case "Minimize": window.performMiniaturize(nil)
        default: window.performZoom(nil)
        }
    }
}

/// The empty parts of the toolbar lie over the page as well, and move the window too.
final class PageWindow: NSWindow {
    var grip: WindowGrip?

    /// Whether the mouse is over the toolbar, and not over one of its tools.
    func isEmptyToolbar(_ place: NSPoint) -> Bool {
        guard place.y > contentLayoutRect.maxY, let frame = contentView?.superview else {
            return false
        }
        guard let hit = frame.hitTest(frame.convert(place, from: nil)) else { return false }
        return hit is WindowGrip || String(describing: type(of: hit)).contains("Space")
    }

    override func sendEvent(_ event: NSEvent) {
        if event.type == .leftMouseDown, attachedSheet == nil, let grip,
            isEmptyToolbar(event.locationInWindow)
        {
            return grip.mouseDown(with: event)
        }
        super.sendEvent(event)
    }
}

/// Dialogs the host asks for. The page can never name a path itself.
enum Dialog {
    static func types(_ name: String) -> [UTType] {
        switch name {
        case "docgit": return ["docgit"].compactMap { UTType(filenameExtension: $0) }
        // A program has no ending, so nothing is filtered.
        case "program": return []
        case "document":
            return ["docx", "odt", "md", "markdown", "txt"].compactMap { UTType(filenameExtension: $0) }
        default:
            // The person may switch between Word and Markdown.
            let end = (name as NSString).pathExtension
            let other = ["docx": "md", "md": "docx", "markdown": "docx", "txt": "docx"][end]
            return [end, other].compactMap { $0.flatMap { UTType(filenameExtension: $0) } }
        }
    }

    static func show(_ ask: Message, on window: NSWindow, done: @escaping (URL?) -> Void) {
        let name = ask["name"] as? String ?? ""
        let panel: NSSavePanel
        if ask["kind"] as? String == "save" {
            panel = NSSavePanel()
            panel.nameFieldStringValue = name
            panel.allowedContentTypes = types(name)
            panel.isExtensionHidden = false
        } else {
            let open = NSOpenPanel()
            open.canChooseDirectories = ask["kind"] as? String == "folder"
            open.canChooseFiles = !open.canChooseDirectories
            if open.canChooseFiles { open.allowedContentTypes = types(name) }
            panel = open
        }
        panel.beginSheetModal(for: window) { done($0 == .OK ? panel.url : nil) }
    }
}
