import AppKit

/// The menu of DocGit in the menu bar of the system. It is there while DocGit runs, also without a
/// window: open projects, what waits for the person, and the screen of the room.
final class Tray: NSObject, NSMenuDelegate {
    private unowned let app: App
    private var item: NSStatusItem?
    private let menu = NSMenu()

    init(app: App) {
        self.app = app
        super.init()
        menu.delegate = self
    }

    var isShown: Bool { item != nil }

    func show(_ on: Bool) {
        if !on {
            if let item { NSStatusBar.system.removeStatusItem(item) }
            item = nil
        } else if item == nil {
            let new = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
            new.menu = menu
            item = new
        }
        refresh()
    }

    /// The icon says when an agent waits for an answer. A name of a project is only in the menu,
    /// because others may see the screen.
    func refresh() {
        guard let button = item?.button else { return }
        let asks = app.windows.contains { $0.agent == "asks" }
        let label = asks ? "DocGit · " + Words.now.agentAsks : "DocGit"
        let image = NSImage(
            systemSymbolName: asks ? "exclamationmark.bubble" : "arrow.triangle.branch",
            accessibilityDescription: label)
        image?.isTemplate = true
        button.image = image
        button.toolTip = label
    }

    func menuNeedsUpdate(_ menu: NSMenu) {
        let w = Words.now
        menu.removeAllItems()

        func add(_ title: String, _ action: Selector, _ about: Any? = nil) -> NSMenuItem {
            let item = NSMenuItem(title: title, action: action, keyEquivalent: "")
            item.target = app
            item.representedObject = about
            menu.addItem(item)
            return item
        }
        /// A command for the page of one window, which comes to the front first.
        func page(_ title: String, _ command: String, in window: ProjectWindow?) {
            _ = add(title, #selector(App.trayCommand), [
                "window": window?.number ?? 0, "command": command,
            ] as Message)
        }

        // What waits for an answer comes first.
        for window in app.windows where window.agent == "asks" {
            page(w.agentAsks, "points:agent:show", in: window)
        }
        if menu.numberOfItems > 0 { menu.addItem(.separator()) }

        let open = app.windows.filter { !$0.file.isEmpty || $0.isOrdinary }
        if !open.isEmpty { menu.addItem(.sectionHeader(title: w.openProjects)) }
        for window in open {
            let shown = add(
                window.window?.title ?? "DocGit", #selector(App.trayFocus), window.number)
            shown.subtitle = [window.branch, window.savedText].filter { !$0.isEmpty }
                .joined(separator: " · ")
            shown.state = window === app.latest ? .on : .off
        }
        if let latest = app.latest, open.contains(where: { $0 === latest }) {
            if latest.can("commit") { page(w.commit, "commit", in: latest) }
            if latest.agent == "here" || latest.agent == "waits" {
                page(
                    latest.agent == "here" ? w.agentHere : w.agentWaits, "points:agent:show",
                    in: latest)
            }
        }
        if !open.isEmpty { menu.addItem(.separator()) }

        _ = add(w.newWindow, #selector(App.trayNew))
        page(w.newProject, "newProject", in: app.windows.first { $0.isUnused })
        page(w.openProject, "openProject", in: app.windows.first { $0.isUnused })
        if app.room.isOpen {
            menu.addItem(.separator())
            _ = add(w.blankRoom, #selector(App.blankRoom))
            _ = add(w.closeRoom, #selector(App.closeRoom))
        }
        menu.addItem(.separator())
        page(w.settings, "settings", in: app.latest)
        _ = add(w.hideTray, #selector(App.toggleTray))
        let quit = NSMenuItem(
            title: w.quit, action: #selector(NSApplication.terminate), keyEquivalent: "")
        quit.target = NSApp
        menu.addItem(quit)
    }
}
