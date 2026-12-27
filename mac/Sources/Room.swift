import WebKit

/// The screen that other people see. It holds a published copy: no scripts, no link to the page of
/// the operator, and nothing it could show by itself.
final class Room: NSObject, WKURLSchemeHandler, WKNavigationDelegate, NSWindowDelegate {
    private static let scheme = "docgitroom"
    private static let home = URL(string: "docgitroom://room/")!
    private static let rules =
        "default-src 'none'; style-src 'self'; base-uri 'none'; form-action 'none'; sandbox"

    private var shown = ""
    private(set) var window: NSWindow?
    private(set) var page: WKWebView?
    /// The second screen it covers. Without one it is an ordinary window.
    private var screen: String?
    private var awake: NSObjectProtocol?

    override init() {
        super.init()
        NotificationCenter.default.addObserver(
            self, selector: #selector(check),
            name: NSApplication.didChangeScreenParametersNotification, object: nil)
    }

    var isOpen: Bool { window != nil }
    var isAway: Bool { screen != nil && window?.isVisible == false }

    func publish(_ html: String, french: Bool, operator main: NSScreen?) {
        let language = french ? "fr" : "en"
        let title = (french ? Words.fr : Words.en).room
        shown = """
            <!doctype html><html lang="\(language)"><head><meta charset="utf-8">\
            <title>\(title)</title><link rel="stylesheet" href="style.css"></head>\
            <body class="projection">\(html)</body></html>
            """
        // Perhaps another projector: look for a screen again.
        if isAway { drop() }
        if window == nil {
            open(on: NSScreen.screens.first { $0 != (main ?? NSScreen.main) }, title: title)
        }
        page?.load(URLRequest(url: Self.home))
    }

    func clear() {
        guard isOpen else { return }
        if let body = shown.range(of: "<body") {
            shown = shown[..<body.lowerBound] + #"<body class="projection"></body></html>"#
        }
        page?.load(URLRequest(url: Self.home))
    }

    func close() {
        drop()
        shown = ""
    }

    private func drop() {
        window?.delegate = nil
        window?.close()
        window = nil
        page = nil
        screen = nil
        if let awake { ProcessInfo.processInfo.endActivity(awake) }
        awake = nil
    }

    private func open(on second: NSScreen?, title: String) {
        let setup = WKWebViewConfiguration()
        setup.websiteDataStore = .nonPersistent()
        setup.defaultWebpagePreferences.allowsContentJavaScript = false
        setup.setURLSchemeHandler(self, forURLScheme: Self.scheme)
        let page = WKWebView(frame: .zero, configuration: setup)
        page.navigationDelegate = self
        let window: NSWindow
        if let second {
            window = NSWindow(
                contentRect: second.frame, styleMask: .borderless, backing: .buffered, defer: false)
            // Above the menu bar of that screen, on every space.
            window.level = NSWindow.Level(rawValue: NSWindow.Level.mainMenu.rawValue + 1)
            window.collectionBehavior = [.canJoinAllSpaces, .stationary, .ignoresCycle]
        } else {
            window = NSWindow(
                contentRect: NSRect(x: 0, y: 0, width: 1000, height: 700),
                styleMask: [.titled, .closable, .resizable, .miniaturizable], backing: .buffered,
                defer: false)
            window.tabbingMode = .disallowed
            window.center()
        }
        window.title = title
        window.isReleasedWhenClosed = false
        window.isRestorable = false
        window.isExcludedFromWindowsMenu = false
        window.contentView = page
        window.delegate = self
        self.window = window
        self.page = page
        screen = second?.name
        if let second { window.setFrame(second.frame, display: true) }
        // Typing goes on in the window of the operator.
        window.orderFrontRegardless()
        awake = ProcessInfo.processInfo.beginActivity(
            options: [.idleDisplaySleepDisabled, .userInitiated], reason: "Room screen")
    }

    /// Follow the second screen: hide without it, so that nothing lands on the screen of the
    /// operator. It comes back empty, because the text may have moved on while it was away.
    @objc func check() {
        guard let window, let screen else { return }
        if let back = NSScreen.screens.first(where: { $0.name == screen }) {
            window.setFrame(back.frame, display: true)
            if !window.isVisible { window.orderFrontRegardless() }
        } else if window.isVisible {
            clear()
            window.orderOut(nil)
        }
    }

    func windowWillClose(_ notification: Notification) {
        // Not from inside its own closing.
        DispatchQueue.main.async { self.close() }
    }

    func webView(_ webView: WKWebView, start task: WKURLSchemeTask) {
        switch task.request.url?.path ?? "" {
        case "", "/": task.answer(Data(shown.utf8), kind: "text/html", rules: Self.rules)
        case "/style.css":
            task.answer(PageFiles.read("style.css"), kind: "text/css", rules: Self.rules)
        default: task.answer(nil, kind: "text/plain", rules: Self.rules)
        }
    }
    func webView(_ webView: WKWebView, stop task: WKURLSchemeTask) {}

    func webView(
        _ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
        decisionHandler: @escaping (WKNavigationActionPolicy) -> Void
    ) {
        decisionHandler(action.request.url == Self.home ? .allow : .cancel)
    }
}

extension NSScreen {
    /// The same after unplugging, unlike the object or its number.
    var name: String {
        let key = NSDeviceDescriptionKey("NSScreenNumber")
        guard let number = deviceDescription[key] as? NSNumber,
            let id = CGDisplayCreateUUIDFromDisplayID(number.uint32Value)?.takeRetainedValue()
        else { return localizedName }
        return CFUUIDCreateString(nil, id) as String
    }
}
