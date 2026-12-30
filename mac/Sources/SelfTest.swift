import WebKit

/// `DocGit --self-test FOLDER` runs the real app with a fictional sample and writes pictures to the
/// folder. It uses a new application folder, and its windows are not remembered.
final class SelfTest {
    private let folder: URL
    private let started = ProcessInfo.processInfo.systemUptime
    private var isReady = false
    private var failed = false

    init(folder: URL) { self.folder = folder }

    func ready(_ window: ProjectWindow) {
        guard !isReady else { return }
        isReady = true
        let time = ProcessInfo.processInfo.systemUptime - started
        print(String(format: "measure: page ready %.0f ms after main", time * 1000))
    }

    func start(_ app: App) {
        Task { @MainActor in
            NSApp.activate(ignoringOtherApps: true)
            await run(app)
            print(failed ? "FAILED" : "all checks passed")
            fflush(stdout)
            exit(failed ? 1 : 0)
        }
    }

    @MainActor private func run(_ app: App) async {
        guard let window = app.windows.first else { return check("a window", false) }
        await wait("the page starts") { self.isReady }
        await picture("start", window)
        memory("blank")

        let before = ProcessInfo.processInfo.systemUptime
        window.command("river")
        await wait("a sample opens") { !window.file.isEmpty && window.branches.count == 3 }
        let time = ProcessInfo.processInfo.systemUptime - before
        print(String(format: "measure: sample made in %.0f ms", time * 1000))
        check("the title of the window", window.window?.title == window.state["title"] as? String)
        await wait("commit and points can be used") { window.can("openPoints") }
        await pause(1)
        await picture("project", window)
        layout(window)

        for x in [150, window.toolsEdge + 260] { await drag(window, from: x) }

        window.command("toggle")
        await wait("the sidebar hides") { window.state["sidebar"] as? Bool == false }
        await pause(0.6)
        await picture("no-sidebar", window)
        window.command("toggle")
        await wait("the sidebar returns") { window.state["sidebar"] as? Bool == true }

        window.command("openPoints")
        await wait("the pane opens") { window.isPressed("openPoints") }
        await pause(1)
        await picture("pane", window)
        let pane = try? await window.page.evaluateJavaScript(
            "document.querySelector('#points').getBoundingClientRect().top")
        check("the pane begins below the toolbar", pane as? Double == Double(window.toolbarHeight))
        window.command("points:agent")
        await wait("the agent opens") { window.isPressed("points:agent") }
        await picture("agent", window)
        window.command("points:agent")
        await wait("the agent hides") { !window.isPressed("openPoints") }
        window.command("openPoints")
        await wait("the pane opens again") { window.isPressed("openPoints") }
        check(
            "the state of Apple's model is known",
            ["ready", "off", "loading", ""].contains(Model.state))
        if Model.state == "ready" {
            let fixed = await Model.answer(["kind": "correct", "text": "The boats leaves at noon."])
            check("Apple's model corrects a sentence", (fixed["text"] as? String)?.isEmpty == false)
        }
        let tray = NSMenu()
        app.tray.menuNeedsUpdate(tray)
        check("the menu bar has the menu", app.tray.isShown)
        check(
            "it names the open project",
            tray.items.contains { $0.title == window.window?.title && $0.state == .on })
        check(
            "the room is not in it without a room",
            !tray.items.contains { $0.title == Words.now.blankRoom })
        window.command("points:columns")
        await wait("the columns open") { window.isPressed("showCompare") }
        await pause(1)
        await picture("columns-web", window)
        memory("columns in the page")
        window.command("write")
        await wait("the text returns, with the pane") { window.isPressed("openPoints") }
        window.command("openPoints")
        await wait("the pane hides") { !window.isPressed("openPoints") }

        window.command("guide")
        await wait("a dialog opens") { window.state["modal"] as? Bool == true }
        await pause(0.5)
        let dialog = try? await window.page.evaluateJavaScript(
            "document.querySelector('dialog[open]').getBoundingClientRect().top")
        print("measure: the dialog begins at \(dialog ?? "?")")
        check(
            "a dialog stays below the toolbar",
            (dialog as? Double ?? 0) >= Double(window.toolbarHeight))
        app.windows.forEach { $0.window?.makeKeyAndOrderFront(nil) }
        _ = try? await window.page.evaluateJavaScript(
            "document.querySelector('dialog[open]').close()")
        await wait("the dialog closes") { window.can("openPoints") }

        for (name, several) in [
            ("importDocument", true), ("startDocument", false), ("askExtra", false),
        ] {
            // The last one is in the dialog for a new project.
            if name == "askExtra" {
                window.command("newProject")
                await wait("a new project is asked about") {
                    window.state["modal"] as? Bool == true
                }
                _ = try? await window.page.evaluateJavaScript(
                    "document.querySelector('#askExtra').click()")
            } else {
                window.command(name)
            }
            await wait("\(name) asks for a file") { window.window?.attachedSheet is NSOpenPanel }
            if let panel = window.window?.attachedSheet as? NSOpenPanel {
                check("\(name) takes the right number", panel.allowsMultipleSelection == several)
                panel.cancel(nil)
            }
            await wait("the dialog closes") { window.window?.attachedSheet == nil }
            _ = try? await window.page.evaluateJavaScript(
                "document.querySelector('dialog[open]')?.close()")
            await wait("the page can be used again") { window.can("openPoints") }
        }

        // The room shows a copy, and nothing in it runs.
        let html = "<section class=\"roomCopy\"><h2>Within 45 days</h2></section>"
        app.room.publish(
            html + "<script>document.title = 'ran'</script>", french: false,
            operator: window.window?.screen)
        await pause(1.5)
        let room = app.room.page
        check("the room shows the copy", await finds("Within 45 days", in: room))
        check("no script of the copy runs in the room", room?.title == "Room")
        let forced = try? await room?.evaluateJavaScript("1 + 1")
        check("no script can be run in the room at all", forced == nil)
        check("typing stays with the operator", app.room.window?.isKeyWindow == false)
        await picture("room", nil)
        app.blankRoom(nil)
        await pause(1)
        check("the room is cleared", !(await finds("Within", in: app.room.page)))
        app.room.close()

        // An ordinary file, as from the Finder.
        let file = folder.appendingPathComponent("terms.md")
        try? Data("# Terms\n\nPay in **30** days.\n".utf8).write(to: file)
        app.application(NSApp, open: [file])
        await wait("a file opens in its own window") {
            app.windows.count == 2 && app.windows[1].state["ordinary"] as? Bool == true
        }
        await pause(0.8)
        await picture("file", app.windows.last)
        check("the file is not changed", (try? String(contentsOf: file, encoding: .utf8))
            == "# Terms\n\nPay in **30** days.\n")

        window.command("french")
        await wait("the menus follow the language") {
            NSApp.mainMenu?.item(at: 1)?.submenu?.title == "Fichier"
        }
        for window in app.windows { window.window?.performClose(nil) }
        await wait("windows save and close") { app.windows.isEmpty }
        await sizes(app)
        app.host.finish()
    }

    /// A new window takes the size of the last one, also when none is open.
    @MainActor private func sizes(_ app: App) async {
        app.newWindow(nil)
        let size = NSSize(width: 903, height: 611)
        guard let first = app.windows.first, let window = first.window
        else { return check("a window to resize", false) }
        window.setFrame(NSRect(origin: window.frame.origin, size: size), display: true)
        check("the size is noted", app.lastFrame == window.frame && first.place == window.frame)
        app.newWindow(nil)
        check("a second window has the same size", app.windows.last?.window?.frame.size == size)
        app.windows.last?.window?.close()
        window.setFrame(NSRect(origin: window.frame.origin, size: size), display: true)
        window.toggleFullScreen(nil)
        await wait("the window fills the screen") { window.styleMask.contains(.fullScreen) }
        await pause(1.5)
        check("full screen does not replace the size", first.place.size == size)
        window.toggleFullScreen(nil)
        await wait("the window leaves full screen") { !window.styleMask.contains(.fullScreen) }
        await pause(1.5)
        let left = window.frame
        window.close()
        check("no window is open", app.windows.isEmpty)
        app.newWindow(nil)
        check("the next window stands where the last one was", app.windows.first?.window?.frame == left)
        check("and has its size", left.size == size)
        app.windows.first?.window?.close()
        let gone = NSRect(x: 90_000, y: 90_000, width: 903, height: 611)
        let back = app.open(frame: gone).window
        check(
            "a window from a display that is gone comes back with its size",
            back?.frame.size == size && back?.screen != nil)
        back?.close()
    }

    @MainActor private func finds(_ text: String, in page: WKWebView?) async -> Bool {
        (try? await page?.find(text, configuration: WKFindConfiguration()))?.matchFound == true
    }

    /// The parts drawn by the system must stand where the page expects them.
    @MainActor private func layout(_ window: ProjectWindow) {
        let side = window.sidebarFrame
        print("measure: sidebar \(side), toolbar \(window.toolbarHeight) points high")
        check("the sidebar is as wide as in the page", side.width == ProjectWindow.sidebarWidth)
        let shown = window.window?.toolbar?.visibleItems?.map(\.itemIdentifier.rawValue) ?? []
        print("measure: toolbar shows \(shown.joined(separator: ", "))")
        let all = window.window?.toolbar?.items.map(\.itemIdentifier.rawValue) ?? []
        print("measure: toolbar holds \(all.joined(separator: ", "))")
        print("measure: Write and Tracks begin at \(window.toolsEdge)")
        check("the tools stand over the text", window.toolsEdge > ProjectWindow.sidebarWidth)
        for tool in ["toggle", "branch", "views", "saved", "points", "commit"] {
            check("the toolbar shows \(tool)", shown.contains(tool))
        }
    }

    /// Take the window by an empty place of its toolbar, with the mouse of the system.
    @MainActor private func drag(_ project: ProjectWindow, from x: CGFloat) async {
        guard let window = project.window as? PageWindow, let screen = NSScreen.screens.first
        else { return check("a window to move", false) }
        let place = NSPoint(x: x, y: window.frame.height - 26)
        check("the toolbar is empty at \(x)", window.isEmptyToolbar(place))
        guard CGPreflightPostEventAccess() else {
            return print("measure: this Mac does not let the test move the mouse")
        }
        let before = window.frame.origin
        let at = window.convertPoint(toScreen: place)
        let start = CGPoint(x: at.x, y: screen.frame.height - at.y)
        func mouse(_ type: CGEventType, _ step: CGFloat) async {
            CGEvent(
                mouseEventSource: nil, mouseType: type,
                mouseCursorPosition: CGPoint(x: start.x - step, y: start.y),
                mouseButton: .left)?.post(tap: .cghidEventTap)
            await pause(0.05)
        }
        await mouse(.mouseMoved, 0)
        await mouse(.leftMouseDown, 0)
        for step in 1...8 { await mouse(.leftMouseDragged, CGFloat(step * 5)) }
        await mouse(.leftMouseUp, 40)
        await pause(0.6)
        print("measure: the window went from \(before) to \(window.frame.origin)")
        check("the window follows the mouse from \(x)", window.frame.origin.x < before.x - 10)
        window.setFrameOrigin(before)
    }

    private func check(_ name: String, _ ok: Bool) {
        print((ok ? "ok: " : "NOT ok: ") + name)
        fflush(stdout)
        if !ok { failed = true }
    }
    @MainActor private func pause(_ seconds: Double) async {
        try? await Task.sleep(nanoseconds: UInt64(seconds * 1e9))
    }
    @MainActor private func wait(_ name: String, until done: () -> Bool) async {
        for _ in 0..<150 where !done() { await pause(0.1) }
        check(name, done())
    }

    /// The page alone, and the whole screen where the system allows it.
    @MainActor private func picture(_ name: String, _ window: ProjectWindow?) async {
        if let image = try? await window?.page.takeSnapshot(configuration: nil),
            let data = image.tiffRepresentation,
            let png = NSBitmapImageRep(data: data)?.representation(using: .png, properties: [:])
        {
            try? png.write(to: folder.appendingPathComponent(name + "-page.png"))
        }
        let tool = Process()
        tool.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
        tool.arguments = ["-x", folder.appendingPathComponent(name + ".png").path]
        try? tool.run()
        tool.waitUntilExit()
    }

    /// Resident memory with the helper processes of the web view. Shared pages count each time.
    private func memory(_ what: String) {
        let tool = Process()
        let pipe = Pipe()
        tool.executableURL = URL(fileURLWithPath: "/bin/ps")
        tool.arguments = ["-axo", "rss=,comm="]
        tool.standardOutput = pipe
        try? tool.run()
        let text = String(decoding: pipe.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
        var total = 0
        for line in text.split(separator: "\n") {
            guard line.contains("com.apple.WebKit") || line.hasSuffix("/DocGit") else { continue }
            total += Int(line.split(separator: " ").first ?? "") ?? 0
        }
        print("measure: \(what): \(total / 1024) MB resident in all processes")
    }
}
