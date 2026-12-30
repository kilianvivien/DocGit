import AppKit
import UserNotifications

final class App: NSObject, NSApplicationDelegate, NSMenuDelegate, NSMenuItemValidation,
    UNUserNotificationCenterDelegate
{
    let host: Host
    let room = Room()
    private(set) lazy var tray = Tray(app: self)
    private(set) var windows: [ProjectWindow] = []
    private var quitting = false
    private var updating = false
    private var timer: Timer?
    private let store = UserDefaults.standard
    /// Where the last window stood, for the next one without a place of its own.
    private(set) var lastFrame: NSRect?
    /// For the checks in CI. Nothing is remembered from them.
    var checks: SelfTest?

    init(host: Host) {
        self.host = host
        super.init()
        let language = store.string(forKey: "language") ?? Locale.preferredLanguages.first
        Words.french = language?.hasPrefix("fr") == true
    }

    /// Not in the checks, which start as on a new Mac.
    private func recallFrame() {
        let frame = NSRectFromString(store.string(forKey: "frame") ?? "")
        if frame.width > 0, frame.height > 0 { lastFrame = frame }
    }

    // MARK: Start and end

    func applicationWillFinishLaunching(_ notification: Notification) {
        NSApp.mainMenu = Menus.build(app: self)
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        UNUserNotificationCenter.current().delegate = self
        NSWorkspace.shared.notificationCenter.addObserver(
            self, selector: #selector(displayOptions),
            name: NSWorkspace.accessibilityDisplayOptionsDidChangeNotification, object: nil)
        tray.show(checks != nil || store.object(forKey: "tray") as? Bool ?? true)
        if checks == nil {
            recallFrame()
            restore()
        }
        if windows.isEmpty { newWindow(nil) }
        timer = Timer.scheduledTimer(withTimeInterval: 2, repeats: true) { [weak self] _ in
            self?.host.arrivals { self?.arrived($0) }
        }
        checks?.start(self)
    }

    func applicationShouldHandleReopen(_ app: NSApplication, hasVisibleWindows: Bool) -> Bool {
        if windows.isEmpty { newWindow(nil) }
        return true
    }

    func application(_ application: NSApplication, open urls: [URL]) {
        for url in urls where url.isFileURL {
            let window = windows.first { $0.isUnused } ?? open()
            window.open(url)
            window.window?.makeKeyAndOrderFront(nil)
        }
    }

    func applicationShouldTerminate(_ app: NSApplication) -> NSApplication.TerminateReply {
        if quitting { return .terminateLater }
        remember()
        quitting = true
        flush(windows)
        return .terminateLater
    }

    /// Quit as usual, then come back as the new version.
    func update() {
        updating = true
        NSApp.terminate(nil)
    }

    /// One window after the other, so that at most one question is open.
    private func flush(_ rest: [ProjectWindow]) {
        guard let window = rest.first else {
            room.close()
            windows.forEach { host.leave($0.number) }
            host.finish()
            if updating { host.restart() }
            return NSApp.reply(toApplicationShouldTerminate: true)
        }
        window.flush { [weak self] ok in
            guard let self else { return }
            if ok { return self.flush(Array(rest.dropFirst())) }
            self.quitting = false
            self.updating = false
            NSApp.reply(toApplicationShouldTerminate: false)
        }
    }

    // MARK: Windows

    @discardableResult
    func open(frame: NSRect? = nil) -> ProjectWindow {
        // Read first: the new window reports its own places while it is made.
        let known = frame ?? lastFrame
        let last = windows.last?.window
        let new = ProjectWindow(app: self)
        windows.append(new)
        guard let window = new.window else { return new }
        if let known, let screen = (last?.screen ?? NSScreen.main)?.visibleFrame {
            // Its display may be gone, and this one smaller.
            let isShown = NSScreen.screens.contains { $0.visibleFrame.intersects(known) }
            let size = NSSize(
                width: max(window.minSize.width, isShown ? known.width : min(known.width, screen.width)),
                height: max(
                    window.minSize.height, isShown ? known.height : min(known.height, screen.height)))
            window.setFrame(NSRect(origin: known.origin, size: size), display: false)
            if !isShown { window.center() }
        } else {
            window.center()
        }
        if frame == nil, let last {
            let corner = NSPoint(x: last.frame.minX + 24, y: last.frame.maxY - 24)
            window.setFrameTopLeftPoint(corner)
        }
        return new
    }

    /// A window was moved or its size was changed, by the person or by the system.
    func placed(_ frame: NSRect) {
        lastFrame = frame
        // Many of these arrive during one movement.
        NSObject.cancelPreviousPerformRequests(
            withTarget: self, selector: #selector(remember), object: nil)
        perform(#selector(remember), with: nil, afterDelay: 0.3)
    }

    @objc func newWindow(_ sender: Any?) {
        open().window?.makeKeyAndOrderFront(nil)
    }

    func focus(_ number: UInt64) {
        guard let window = windows.first(where: { $0.number == number })?.window else { return }
        NSApp.activate(ignoringOtherApps: true)
        if window.isMiniaturized { window.deminiaturize(nil) }
        window.makeKeyAndOrderFront(nil)
    }

    func closed(_ window: ProjectWindow) {
        host.leave(window.number)
        windows.removeAll { $0 === window }
        tray.refresh()
        remember()
    }

    func becameReady(_ window: ProjectWindow) { checks?.ready(window) }

    /// The projects on screen come back at the next start, with their places and tabs.
    @objc func remember() {
        guard !quitting, checks == nil else { return }
        if let lastFrame { store.set(NSStringFromRect(lastFrame), forKey: "frame") }
        let open = windows.filter { !$0.file.isEmpty }
        let list: [Message] = open.compactMap { controller in
            guard let window = controller.window else { return nil }
            let group = window.tabGroup?.windows ?? []
            let first = open.firstIndex { other in
                other === controller || other.window.map(group.contains) == true
            }
            // Only the tab in front follows the size of its window.
            let front = window.tabGroup?.selectedWindow?.windowController as? ProjectWindow
            return [
                "file": controller.file, "frame": NSStringFromRect((front ?? controller).place),
                "with": first ?? 0,
            ]
        }
        store.set(list, forKey: "windows")
    }

    private func restore() {
        var shown: [ProjectWindow] = []
        for (index, item) in (store.array(forKey: "windows") as? [Message] ?? []).enumerated() {
            guard let file = item["file"] as? String else { continue }
            let new = open(frame: NSRectFromString(item["frame"] as? String ?? ""))
            new.command("open:" + file)
            shown.append(new)
            if let with = item["with"] as? Int, with < index, shown.indices.contains(with),
                let added = new.window
            {
                shown[with].window?.addTabbedWindow(added, ordered: .above)
            }
            new.window?.makeKeyAndOrderFront(nil)
        }
    }

    // MARK: Menus

    private var front: ProjectWindow? {
        (NSApp.mainWindow ?? NSApp.keyWindow)?.windowController as? ProjectWindow
    }

    func use(french: Bool) {
        guard french != Words.french else { return }
        Words.french = french
        if checks == nil { store.set(french ? "fr" : "en", forKey: "language") }
        NSApp.mainMenu = Menus.build(app: self)
        tray.refresh()
    }

    /// The window that was used last, also while another app is in front.
    var latest: ProjectWindow? {
        let ordered = NSApp.orderedWindows.lazy.compactMap { $0.windowController as? ProjectWindow }
        return front ?? ordered.first ?? windows.last
    }

    func menuNeedsUpdate(_ menu: NSMenu) { Menus.fillBranch(menu, for: front) }

    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        switch item.action {
        case #selector(closeRoom), #selector(blankRoom): return room.isOpen
        case #selector(toggleTray):
            item.state = tray.isShown && item.menu === NSApp.mainMenu?.item(at: 0)?.submenu
                ? .on : .off
            return true
        default: return true
        }
    }

    @objc func closeRoom(_ sender: Any?) { room.close() }

    /// The others see nothing, at once. Only a new publication shows something again.
    @objc func blankRoom(_ sender: Any?) { room.clear() }

    // MARK: The menu bar of the system

    @objc func toggleTray(_ sender: Any?) {
        let on = !tray.isShown
        tray.show(on)
        if checks == nil { store.set(on, forKey: "tray") }
    }

    @objc func trayNew(_ sender: Any?) {
        NSApp.activate(ignoringOtherApps: true)
        newWindow(sender)
    }

    @objc func trayFocus(_ item: NSMenuItem) {
        if let number = item.representedObject as? UInt64 { focus(number) }
    }

    @objc func trayCommand(_ item: NSMenuItem) {
        guard let about = item.representedObject as? Message,
            let command = about["command"] as? String
        else { return }
        let number = about["window"] as? UInt64 ?? 0
        let window = windows.first { $0.number == number } ?? open()
        window.window?.makeKeyAndOrderFront(nil)
        focus(window.number)
        window.command(command)
    }

    @objc private func displayOptions() { windows.forEach { $0.tellOpacity() } }

    // MARK: Watched folders

    private func arrived(_ files: [Message]) {
        let byWindow = Dictionary(grouping: files) { $0["window"] as? UInt64 ?? 0 }
        for (number, files) in byWindow {
            guard let window = windows.first(where: { $0.number == number }) else { continue }
            window.send(["arrived": files])
            if NSApp.isActive || checks != nil { continue }
            notify(file: files[0]["file"] as? String ?? "")
        }
    }

    /// Without the name of the file or of the project: the room may see it.
    private func notify(file: String) {
        let center = UNUserNotificationCenter.current()
        center.requestAuthorization(options: [.alert]) { allowed, _ in
            guard allowed else { return }
            let content = UNMutableNotificationContent()
            content.title = Words.now.arrived
            content.body = Words.now.arrivedText
            content.userInfo = ["file": file]
            center.add(UNNotificationRequest(identifier: file, content: content, trigger: nil))
        }
    }

    func userNotificationCenter(
        _ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse,
        withCompletionHandler done: @escaping () -> Void
    ) {
        let file = response.notification.request.content.userInfo["file"] as? String ?? ""
        DispatchQueue.main.async {
            if let window = self.windows.first(where: { $0.file == file }) {
                self.focus(window.number)
                window.command("review:" + file)
            }
            done()
        }
    }
}
