import WebKit

/// One window, or one tab: the page over native glass, with a native toolbar.
///
/// The system draws the sidebar's glass and the toolbar. The page lies over both parts of a split
/// view that has no content of its own, and is transparent where the sidebar is.
final class ProjectWindow: NSWindowController, NSWindowDelegate, NSToolbarDelegate,
    WKScriptMessageHandler, WKNavigationDelegate, WKUIDelegate, NSMenuItemValidation
{
    static let sidebarWidth: CGFloat = 252  // As in web/style.css.
    private static var count: UInt64 = 0

    let number: UInt64
    let page: PageView
    private unowned let app: App
    private let sidebar: NSSplitViewItem
    private let split = NSSplitViewController()

    private(set) var ready = false
    private(set) var state: Message = [:]
    private var waiting: [Message] = []
    /// A file opened from the Finder. It answers the next question for a file.
    private var next: URL?
    private var closing = false
    private var flushed: ((Bool) -> Void)?
    private var flushes = 0
    private var top: NSKeyValueObservation?
    /// The frame of the window. In full screen, the one it had before and returns to.
    private(set) var place = NSRect.zero
    private var isFull = false

    var file: String { state["file"] as? String ?? "" }
    /// "asks" while an agent waits for an answer, "here" or "waits" for one outside of DocGit.
    var agent: String { state["agent"] as? String ?? "" }
    var isOrdinary: Bool { state["ordinary"] as? Bool == true }
    var savedText: String { state["saved"] as? String ?? "" }
    var isUnused: Bool { file.isEmpty && next == nil && waiting.isEmpty }
    var branch: String {
        let all = state["branches"] as? [Message] ?? []
        return all.first { $0["current"] as? Bool == true }?["name"] as? String ?? ""
    }

    var sidebarFrame: NSRect { sidebar.viewController.view.superview?.frame ?? .zero }
    var toolbarHeight: CGFloat {
        guard let window else { return 0 }
        return window.frame.height - window.contentLayoutRect.height
    }

    /// Where the first tool over the text begins.
    var toolsEdge: CGFloat { views.convert(views.bounds, to: nil).minX }

    init(app: App) {
        self.app = app
        Self.count += 1
        number = Self.count

        let setup = WKWebViewConfiguration()
        setup.setURLSchemeHandler(PageFiles(), forURLScheme: PageFiles.scheme)
        if app.checks != nil { setup.websiteDataStore = .nonPersistent() }
        setup.preferences.javaScriptCanOpenWindowsAutomatically = false
        let script = """
            window.docgitHost = { platform: "mac",
              post: (text) => window.webkit.messageHandlers.docgit.postMessage(text) };
            """
        setup.userContentController.addUserScript(
            WKUserScript(source: script, injectionTime: .atDocumentStart, forMainFrameOnly: true))
        page = PageView(frame: .zero, configuration: setup)
        // Without this the web view paints white over the glass.
        page.setValue(false, forKey: "drawsBackground")
        page.underPageBackgroundColor = .clear
        page.allowsMagnification = false

        let side = NSViewController()
        side.view = NSView()
        let main = NSViewController()
        main.view = NSView()
        sidebar = NSSplitViewItem(sidebarWithViewController: side)
        sidebar.minimumThickness = Self.sidebarWidth
        sidebar.maximumThickness = Self.sidebarWidth
        sidebar.canCollapse = true
        // The page moves with it, at the same pace: --calm in web/style.css.
        let slide = CABasicAnimation()
        slide.duration = 0.24
        slide.timingFunction = CAMediaTimingFunction(controlPoints: 0.2, 0.8, 0.2, 1)
        sidebar.animations = ["collapsed": slide]
        split.addSplitViewItem(sidebar)
        split.addSplitViewItem(NSSplitViewItem(viewController: main))

        let window = PageWindow(
            contentRect: NSRect(x: 0, y: 0, width: 1180, height: 800),
            styleMask: [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView],
            backing: .buffered, defer: false)
        super.init(window: window)
        let content = NSViewController()
        let base = NSView()
        content.view = base
        content.addChild(split)
        for view in [split.view, page] {
            view.translatesAutoresizingMaskIntoConstraints = false
            base.addSubview(view)
            NSLayoutConstraint.activate([
                view.leadingAnchor.constraint(equalTo: base.leadingAnchor),
                view.trailingAnchor.constraint(equalTo: base.trailingAnchor),
                view.topAnchor.constraint(equalTo: base.topAnchor),
                view.bottomAnchor.constraint(equalTo: base.bottomAnchor),
            ])
        }
        window.contentViewController = content
        // Over the page, and under the buttons of the toolbar.
        let grip = WindowGrip()
        grip.translatesAutoresizingMaskIntoConstraints = false
        base.addSubview(grip)
        window.grip = grip
        NSLayoutConstraint.activate([
            grip.leadingAnchor.constraint(equalTo: base.leadingAnchor),
            grip.trailingAnchor.constraint(equalTo: base.trailingAnchor),
            grip.topAnchor.constraint(equalTo: base.topAnchor),
        ])
        if let below = window.contentLayoutGuide as? NSLayoutGuide {
            grip.bottomAnchor.constraint(equalTo: below.topAnchor).isActive = true
        }
        window.setContentSize(NSSize(width: 1180, height: 800))
        window.minSize = NSSize(width: 560, height: 420)
        window.title = "DocGit"
        window.titleVisibility = .hidden
        window.titlebarAppearsTransparent = true
        window.toolbarStyle = .unified
        window.tabbingIdentifier = "docgit"
        window.collectionBehavior.insert(.fullScreenPrimary)
        // DocGit restores its windows itself, with the project in each.
        window.isRestorable = false
        window.isReleasedWhenClosed = false
        // The same colours as --win in web/style.css.
        window.backgroundColor = NSColor(name: nil) { look in
            look.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua
                ? NSColor(srgbRed: 0.114, green: 0.118, blue: 0.133, alpha: 1)
                : NSColor(srgbRed: 0.961, green: 0.965, blue: 0.973, alpha: 1)
        }
        window.delegate = self

        buildToolbar()

        setup.userContentController.add(Weak(self), name: "docgit")
        page.navigationDelegate = self
        page.uiDelegate = self
        page.openDropped = { [weak self] in self?.open($0) }
        page.load(URLRequest(url: URL(string: "docgit://app/")!))
        window.initialFirstResponder = page
        place = window.frame
        // The toolbar is taller with tabs.
        top = window.observe(\.contentLayoutRect) { [weak self] _, _ in
            DispatchQueue.main.async { self?.tellTop() }
        }
    }
    required init?(coder: NSCoder) { fatalError("not used") }

    /// What Apple's model is writing for this window.
    private var thinking: Task<Void, Never>?

    // MARK: Messages

    func userContentController(
        _ controller: WKUserContentController, didReceive message: WKScriptMessage
    ) {
        guard message.frameInfo.isMainFrame, let text = message.body as? String,
            let parsed = try? JSONSerialization.jsonObject(with: Data(text.utf8)),
            let message = parsed as? Message
        else { return }
        // Keep the print-only pages alive until AppKit has finished or cancelled.
        if message["action"] as? String == "printPages", let id = message["id"] as? NSNumber {
            let info = NSPrintInfo.shared.copy() as! NSPrintInfo
            info.paperSize = message["paper"] as? String == "letter"
                ? NSSize(width: 612, height: 792) : NSSize(width: 595.28, height: 841.89)
            info.orientation = message["landscape"] as? Bool == true ? .landscape : .portrait
            info.leftMargin = 0
            info.rightMargin = 0
            info.topMargin = 0
            info.bottomMargin = 0
            let operation = page.printOperation(with: info)
            operation.showsPrintPanel = true
            operation.run()
            send(["id": id, "reply": Message()])
            return
        }
        // The model belongs to the system, so the shared host knows nothing of it.
        if message["action"] as? String == "model", let id = message["id"] as? NSNumber {
            let kind = message["kind"] as? String
            if kind == "state" {
                return send(["id": id, "reply": ["state": Model.state]])
            }
            thinking?.cancel()
            if kind == "stop" { return send(["id": id, "reply": Message()]) }
            thinking = Task { @MainActor [weak self] in
                let reply = await Model.answer(message)
                self?.send(["id": id, "reply": reply])
            }
            return
        }
        if message["id"] is NSNumber { return answer(message, path: nil) }
        switch message["action"] as? String {
        case "ready":
            ready = true
            tellOpacity()
            tellTop()
            waiting.forEach(send)
            waiting = []
            app.becameReady(self)
        case "chrome": update(message)
        case "newWindow": app.newWindow(nil)
        case "room":
            app.room.publish(
                message["html"] as? String ?? "", french: message["language"] as? String == "fr",
                operator: window?.screen)
        case "roomClear": app.room.clear()
        case "repository":
            // The address is here and not in the message, so the page can open no other.
            if let url = URL(string: "https://github.com/kilianvivien/DocGit") {
                NSWorkspace.shared.open(url)
            }
        case "closed": finishFlush(message["ok"] as? Bool == true)
        default: break
        }
    }

    private func answer(_ message: Message, path: String?) {
        app.host.call(message, window: number, path: path) { [weak self] reply in
            guard let self else { return }
            guard let ask = reply["ask"] as? Message else {
                if reply["error"] as? String == "elsewhere", let other = reply["window"] as? UInt64 {
                    self.app.focus(other)
                }
                self.send(["id": message["id"]!, "reply": reply])
                if reply["restart"] as? Bool == true { self.app.update() }
                return
            }
            if ask["kind"] as? String == "trash" {
                let place = URL(fileURLWithPath: ask["path"] as? String ?? "")
                do {
                    try FileManager.default.trashItem(at: place, resultingItemURL: nil)
                    self.answer(message, path: nil)
                } catch {
                    self.send(["id": message["id"]!, "reply": ["error": "storage"]])
                }
                return
            }
            if ask["kind"] as? String == "open", let file = self.next {
                self.next = nil
                return self.answer(message, path: file.path)
            }
            guard let window = self.window else { return }
            Dialog.show(ask, on: window) { url in
                if let url { return self.answer(message, path: url.path) }
                self.send(["id": message["id"]!, "reply": ["error": "cancelled"]])
            }
        }
    }

    func send(_ message: Message) {
        guard let data = try? JSONSerialization.data(withJSONObject: message) else { return }
        // Text for the page to parse. It never runs.
        page.callAsyncJavaScript(
            "window.docgitReceive?.(text)", arguments: ["text": String(decoding: data, as: UTF8.self)],
            in: nil, in: .page)
    }

    /// Something from a menu, the toolbar or the Finder.
    func command(_ name: String) {
        let message = ["command": name]
        if ready { send(message) } else { waiting.append(message) }
    }

    func open(_ file: URL) {
        next = file
        command(file.isProject ? "openProject" : "openFile")
    }

    // MARK: What the page shows

    private func update(_ new: Message) {
        let before = file
        state = new
        let french = new["language"] as? String == "fr"
        let title = new["title"] as? String ?? ""
        window?.title = title.isEmpty ? "DocGit" : title
        switch new["theme"] as? String {
        case "dark": window?.appearance = NSAppearance(named: .darkAqua)
        case "light": window?.appearance = NSAppearance(named: .aqua)
        default: window?.appearance = nil
        }
        app.use(french: french)
        let hidden = new["sidebar"] as? Bool == false
        if sidebar.isCollapsed != hidden {
            let calm = NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
            (calm ? sidebar : sidebar.animator()).isCollapsed = hidden
        }
        updateToolbar()
        app.tray.refresh()
        if before != file { app.remember() }
    }

    func tellOpacity() {
        let opaque = NSWorkspace.shared.accessibilityDisplayShouldReduceTransparency
        if ready { send(["opaque": opaque]) }
    }

    /// Nothing of the page may be needed under the toolbar.
    private var toldTop: CGFloat = -1
    private func tellTop() {
        guard ready, toldTop != toolbarHeight else { return }
        toldTop = toolbarHeight
        send(["top": toolbarHeight])
    }

    private func button(_ id: String) -> Message? {
        (state["commands"] as? Message)?[id] as? Message
    }
    func can(_ id: String) -> Bool { button(id)?["on"] as? Bool == true }
    func isPressed(_ id: String) -> Bool { pressed(id) }
    private func pressed(_ id: String) -> Bool { button(id)?["pressed"] as? Bool == true }
    private func text(_ id: String) -> String { button(id)?["text"] as? String ?? "" }

    // MARK: Menus

    @objc func runCommand(_ item: NSMenuItem) {
        if let name = item.representedObject as? String { command(name) }
    }

    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        guard item.action == #selector(runCommand), let name = item.representedObject as? String
        else { return true }
        let parts = name.split(separator: ":", maxSplits: 1)
        item.state = pressed(name) ? .on : .off
        let modal = state["modal"] as? Bool == true
        switch parts.first {
        case "textUndo", "textRedo", "settings": return ready
        case "toggle":
            item.state = state["sidebar"] as? Bool == true ? .on : .off
            return ready && !modal
        case "save": return !modal && !file.isEmpty
        case "branch":
            item.state = parts.last.map(String.init) == branch ? .on : .off
            return !modal
        // The person can turn the agent off, so it has a state of its own.
        case "points": return can(name == "points:agent" ? name : "openPoints")
        case "style": return can("strong")
        case "watchFolder":
            if !text(name).isEmpty { item.title = text(name) }
            return can(name)
        default: return can(name)
        }
    }

    var branches: [String] {
        (state["branches"] as? [Message] ?? []).compactMap { $0["name"] as? String }
    }

    @objc override func newWindowForTab(_ sender: Any?) {
        let new = app.open()
        if let window, let added = new.window {
            window.addTabbedWindow(added, ordered: .above)
            added.makeKeyAndOrderFront(nil)
        }
    }

    // MARK: Toolbar

    private enum Tool: String, CaseIterable {
        case toggle, separator, branch, views, saved, commit, points
        var id: NSToolbarItem.Identifier { .init(rawValue) }
    }
    private let views = NSSegmentedControl()
    private let saved = NSTextField(labelWithString: "")
    private var tools: [Tool: NSToolbarItem] = [:]

    private func buildToolbar() {
        let toolbar = NSToolbar(identifier: "project")
        toolbar.delegate = self
        toolbar.displayMode = .iconOnly
        toolbar.allowsUserCustomization = false
        views.segmentCount = 3
        views.trackingMode = .selectOne
        views.target = self
        views.action = #selector(chooseView)
        saved.textColor = .secondaryLabelColor
        saved.font = .systemFont(ofSize: NSFont.smallSystemFontSize)
        saved.lineBreakMode = .byTruncatingTail
        saved.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        window?.toolbar = toolbar
        updateToolbar()
    }

    func toolbarDefaultItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] {
        [
            .flexibleSpace, Tool.toggle.id, Tool.separator.id, Tool.branch.id, Tool.views.id,
            .flexibleSpace, Tool.saved.id, Tool.commit.id, Tool.points.id,
        ]
    }
    func toolbarAllowedItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] {
        toolbarDefaultItemIdentifiers(toolbar)
    }

    func toolbar(
        _ toolbar: NSToolbar, itemForItemIdentifier id: NSToolbarItem.Identifier,
        willBeInsertedIntoToolbar inserted: Bool
    ) -> NSToolbarItem? {
        guard let tool = Tool(rawValue: id.rawValue) else { return nil }
        let item: NSToolbarItem
        switch tool {
        case .separator:
            return NSTrackingSeparatorToolbarItem(
                identifier: id, splitView: split.splitView, dividerIndex: 0)
        case .branch:
            let menu = NSMenuToolbarItem(itemIdentifier: id)
            menu.showsIndicator = true
            menu.menu = NSMenu()
            item = menu
        case .views:
            item = NSToolbarItem(itemIdentifier: id)
            item.view = views
        case .saved:
            item = NSToolbarItem(itemIdentifier: id)
            item.view = saved
            // Words, not a control: no glass around them.
            item.isBordered = false
        case .toggle, .points, .commit:
            item = NSToolbarItem(itemIdentifier: id)
            item.isBordered = true
            item.target = self
            item.action = #selector(press)
        }
        item.autovalidates = false
        #if compiler(>=6.2)
            if tool == .commit, #available(macOS 26.0, *) { item.style = .prominent }
        #endif
        tools[tool] = item
        DispatchQueue.main.async { [weak self] in self?.updateToolbar() }
        return item
    }

    @objc private func press(_ item: NSToolbarItem) {
        switch Tool(rawValue: item.itemIdentifier.rawValue) {
        case .toggle: command("toggle")
        case .points: command("openPoints")
        case .commit: command(state["ordinary"] as? Bool == true ? "save" : "commit")
        default: break
        }
    }
    private static let viewCommands = ["write", "showTracks", "showCompare"]
    @objc private func chooseView() {
        command(Self.viewCommands[views.selectedSegment])
    }

    private func updateToolbar() {
        let words = Words.now
        func show(_ tool: Tool, _ label: String, _ symbol: String?, on: Bool, shown: Bool = true) {
            guard let item = tools[tool] else { return }
            item.label = label
            item.toolTip = label
            item.isEnabled = on
            if let symbol {
                item.image = NSImage(systemSymbolName: symbol, accessibilityDescription: label)
            }
            item.isHidden = !shown
        }
        let modal = state["modal"] as? Bool == true
        let ordinary = state["ordinary"] as? Bool == true
        show(.toggle, words.sidebar, "sidebar.leading", on: ready && !modal)
        show(
            .branch, words.branch, "arrow.triangle.branch", on: !modal,
            shown: !branches.isEmpty)
        tools[.branch]?.title = branch
        if let menu = (tools[.branch] as? NSMenuToolbarItem)?.menu { fillBranches(menu) }

        let project = !branches.isEmpty
        views.setLabel(words.write, forSegment: 0)
        views.setLabel(words.tracks, forSegment: 1)
        views.setLabel(words.compare, forSegment: 2)
        views.setAccessibilityLabel(words.views)
        views.selectedSegment = Self.viewCommands.firstIndex(where: pressed) ?? 0
        views.isEnabled = !modal
        for part in 0..<views.segmentCount { views.setEnabled(!modal, forSegment: part) }
        show(.views, words.views, nil, on: !modal, shown: project)

        saved.stringValue = state["saved"] as? String ?? ""
        saved.toolTip = saved.stringValue
        saved.sizeToFit()
        show(.saved, saved.stringValue, nil, on: true, shown: !saved.stringValue.isEmpty)
        show(.points, words.pane, "sidebar.trailing", on: can("openPoints"), shown: project)
        let commit = ordinary ? words.save : words.commit.replacingOccurrences(of: "…", with: "")
        show(
            .commit, commit, nil, on: can("commit") || can("saveFile"), shown: project || ordinary)
        tools[.commit]?.title = commit
    }

    func fillBranches(_ menu: NSMenu) {
        menu.removeAllItems()
        for name in branches {
            let item = NSMenuItem(title: name, action: #selector(runCommand), keyEquivalent: "")
            item.representedObject = "branch:" + name
            item.target = self
            menu.addItem(item)
        }
    }

    // MARK: Closing

    /// Ask the page to save everything. If it cannot, the person decides.
    func flush(done: @escaping (Bool) -> Void) {
        guard ready, !closing else { return done(true) }
        // A second request replaces the first one, which then goes no further.
        flushed?(false)
        flushed = done
        flushes += 1
        let this = flushes
        send(["close": true])
        DispatchQueue.main.asyncAfter(deadline: .now() + 5) { [weak self] in
            // The page did not answer. Its text was last saved seconds ago.
            if self?.flushes == this { self?.finishFlush(false) }
        }
    }

    private func finishFlush(_ ok: Bool) {
        guard let done = flushed else { return }
        flushed = nil
        guard !ok, let window else { return done(true) }
        let alert = NSAlert()
        alert.alertStyle = .warning
        alert.messageText = Words.now.closeText
        alert.addButton(withTitle: Words.now.cancel)
        alert.addButton(withTitle: Words.now.closeAnyway).hasDestructiveAction = true
        window.makeKeyAndOrderFront(nil)
        alert.beginSheetModal(for: window) { done($0 == .alertSecondButtonReturn) }
    }

    func windowShouldClose(_ sender: NSWindow) -> Bool {
        if closing || !ready { return true }
        flush { [weak self] ok in
            guard ok, let self else { return }
            self.closing = true
            self.window?.close()
        }
        return false
    }

    func windowWillClose(_ notification: Notification) {
        page.configuration.userContentController.removeAllScriptMessageHandlers()
        app.closed(self)
    }
    func windowDidMove(_ notification: Notification) { placed() }
    /// Also after a zoom or a tile of the system, which are not a drag of the edge.
    func windowDidResize(_ notification: Notification) { placed() }
    func windowWillEnterFullScreen(_ notification: Notification) { isFull = true }
    func windowDidFailToEnterFullScreen(_ window: NSWindow) { isFull = false }
    func windowDidExitFullScreen(_ notification: Notification) {
        isFull = false
        placed()
    }

    private func placed() {
        guard !isFull, let window else { return }
        place = window.frame
        app.placed(place)
    }

    // MARK: The page stays in its place

    func webView(
        _ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
        decisionHandler: @escaping (WKNavigationActionPolicy) -> Void
    ) {
        let url = action.request.url
        let ours = url?.scheme == PageFiles.scheme && url?.host == "app"
        decisionHandler(ours && !action.shouldPerformDownload ? .allow : .cancel)
    }

    /// A field for files in the page. The app has to show the dialog, or nothing happens.
    func webView(
        _ webView: WKWebView, runOpenPanelWith parameters: WKOpenPanelParameters,
        initiatedByFrame frame: WKFrameInfo, completionHandler: @escaping ([URL]?) -> Void
    ) {
        guard frame.isMainFrame, let window else { return completionHandler(nil) }
        let panel = NSOpenPanel()
        panel.allowsMultipleSelection = parameters.allowsMultipleSelection
        panel.canChooseDirectories = false
        panel.allowedContentTypes = Dialog.types("document")
        panel.beginSheetModal(for: window) {
            completionHandler($0 == .OK ? panel.urls : nil)
        }
    }

    /// The text process ended. The page comes back from what was saved, with the same project.
    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        ready = false
        toldTop = -1
        let last = file
        if !last.isEmpty { waiting.append(["command": "open:" + last]) }
        page.load(URLRequest(url: URL(string: "docgit://app/")!))
    }
}

/// The controller of the page would otherwise keep its window for ever.
private final class Weak: NSObject, WKScriptMessageHandler {
    weak var target: ProjectWindow?
    init(_ target: ProjectWindow) { self.target = target }
    func userContentController(
        _ controller: WKUserContentController, didReceive message: WKScriptMessage
    ) {
        target?.userContentController(controller, didReceive: message)
    }
}
