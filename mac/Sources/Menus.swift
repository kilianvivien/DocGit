import AppKit

/// Every command is in a menu. An item holds the name of a command for the page.
enum Menus {
    static func build(app: App) -> NSMenu {
        let w = Words.now
        let bar = NSMenu()

        func entry(
            _ title: String, _ action: Selector?, _ key: String = "",
            _ mask: NSEvent.ModifierFlags = .command
        ) -> NSMenuItem {
            let item = NSMenuItem(title: title, action: action, keyEquivalent: key)
            item.keyEquivalentModifierMask = mask
            return item
        }
        func page(
            _ title: String, _ command: String, _ key: String = "",
            _ mask: NSEvent.ModifierFlags = .command
        ) -> NSMenuItem {
            let item = entry(title, #selector(ProjectWindow.runCommand), key, mask)
            item.representedObject = command
            return item
        }
        func own(_ title: String, _ action: Selector, _ key: String = "") -> NSMenuItem {
            let item = entry(title, action, key)
            item.target = app
            return item
        }
        let line = { NSMenuItem.separator() }
        @discardableResult
        func menu(_ title: String, _ items: [NSMenuItem], in parent: NSMenu? = nil) -> NSMenu {
            let menu = NSMenu(title: title)
            items.forEach(menu.addItem)
            let holder = NSMenuItem(title: title, action: nil, keyEquivalent: "")
            holder.submenu = menu
            (parent ?? bar).addItem(holder)
            return menu
        }

        let services = NSMenuItem(title: w.services, action: nil, keyEquivalent: "")
        services.submenu = NSMenu(title: w.services)
        NSApp.servicesMenu = services.submenu
        menu("DocGit", [
            entry(w.about, #selector(NSApplication.orderFrontStandardAboutPanel(_:))),
            line(), page(w.settings, "settings", ","),
            own(w.showTray, #selector(App.toggleTray)),
            line(), services,
            line(), entry(w.hide, #selector(NSApplication.hide), "h"),
            entry(
                w.hideOthers, #selector(NSApplication.hideOtherApplications), "h",
                [.command, .option]),
            entry(w.showAll, #selector(NSApplication.unhideAllApplications)),
            line(), entry(w.quit, #selector(NSApplication.terminate), "q"),
        ])
        menu(w.file, [
            own(w.newWindow, #selector(App.newWindow), "n"),
            entry(w.newTab, #selector(NSResponder.newWindowForTab), "t"),
            page(w.newProject, "newProject", "n", [.command, .shift]),
            line(), page(w.openProject, "openProject", "o"),
            page(w.openFile, "openFile", "o", [.command, .option]),
            line(), page(w.save, "save", "s"),
            page(w.saveAs, "saveFileAs", "s", [.command, .shift]),
            page(w.keepHistory, "keepHistory"),
            line(), page(w.importDocument, "importDocument", "i", [.command, .shift]),
            page(w.watchFolder, "watchFolder"),
            page(w.pageSetup, "pageSetupOpen", "p", [.command, .shift]),
            page(w.exportWord, "exportWord", "e", [.command, .shift]),
            page(w.exportPdf, "exportPdf"),
            page(w.printPages, "print", "p"),
            page(w.copyProject, "download"), page(w.deleteProject, "deleteProject"),
            line(), entry(w.close, #selector(NSWindow.performClose), "w"),
        ])
        menu(w.edit, [
            page(w.undo, "textUndo", "z"), page(w.redo, "textRedo", "z", [.command, .shift]),
            line(), entry(w.cut, #selector(NSText.cut), "x"),
            entry(w.copy, #selector(NSText.copy(_:)), "c"),
            entry(w.paste, #selector(NSText.paste), "v"),
            entry(w.selectAll, #selector(NSText.selectAll), "a"),
            line(), page(w.find, "findOpen", "f"),
        ])
        let format = menu(w.format, [
            page(w.bold, "strong", "b"), page(w.italic, "em", "i"),
            page(w.underline, "underline", "u"), page(w.strike, "strike"),
            page(w.raised, "super"), page(w.lowered, "sub"),
            page(w.plain, "plain"),
            line(), page(w.alignLeft, "left", "l", [.command, .shift]),
            page(w.alignCenter, "center"),
            page(w.alignRight, "right"), page(w.justify, "justify"),
            page(w.newPage, "newPage", "\r"),
            line(), page(w.link, "link", "k"), page(w.note, "note"),
            line(),
        ])
        menu(w.style, [
            page(w.paragraph, "style:paragraph", "0", [.command, .option]),
            page(w.heading1, "style:heading1", "1", [.command, .option]),
            page(w.heading2, "style:heading2", "2", [.command, .option]),
            page(w.heading3, "style:heading3", "3", [.command, .option]),
            page(w.article, "style:article"), page(w.bullet, "style:bullet"),
            page(w.number, "style:number"), page(w.quote, "style:quote"),
        ], in: format)
        menu(w.table, [
            page(w.newTable, "newTable"), line(), page(w.row, "row"), page(w.column, "column"),
            page(w.headerRow, "headerRow"), line(), page(w.dropRow, "dropRow"),
            page(w.dropColumn, "dropColumn"), page(w.dropTable, "dropTable"),
        ], in: format)
        format.addItem(line())
        format.addItem(page(w.trackedText, "tracked"))

        // The same keys as in the page. They work from any window.
        let blank = own(w.blankRoom, #selector(App.blankRoom), "b")
        blank.keyEquivalentModifierMask = [.command, .option]
        let branch = menu(w.branch, [])
        branch.delegate = app
        menu(w.session, [
            page(w.columns, "points:columns"), page(w.changes, "points:changes"),
            page(w.record, "points:session"),
            line(), blank, own(w.closeRoom, #selector(App.closeRoom)),
        ])
        menu(w.view, [
            page(w.write, "write", "1"), page(w.tracks, "showTracks", "2"),
            page(w.compare, "showCompare", "3"),
            line(), page(w.sidebar, "toggle", "s", [.command, .control]),
            page(w.pane, "openPoints", "i", [.command, .option]),
            page(w.agent, "points:agent", "a", [.command, .option]),
            page(w.formatting, "formatOpen"),
            line(), page(w.asText, "asText"), page(w.asPages, "asPages"),
            page(w.asPairs, "asPairs"),
            line(), page(w.zoomReset, "zoomReset", "0"), page(w.zoomIn, "zoomIn", "+"),
            page(w.zoomOut, "zoomOut", "-"),
            line(), own(w.nativeColumns, #selector(App.openColumns)),
            line(),
            entry(w.fullScreen, #selector(NSWindow.toggleFullScreen), "f", [.command, .control]),
        ])
        NSApp.windowsMenu = menu(w.window, [
            entry(w.minimize, #selector(NSWindow.performMiniaturize), "m"),
            entry(w.zoom, #selector(NSWindow.performZoom)),
            line(), entry(w.bringAll, #selector(NSApplication.arrangeInFront)),
        ])
        NSApp.helpMenu = menu(w.help, [page(w.guide, "guide", "?"), page(w.examples, "examples")])
        return bar
    }

    /// The branch menu lists the branches of the window in front.
    static func fillBranch(_ menu: NSMenu, for window: ProjectWindow?) {
        let w = Words.now
        menu.removeAllItems()
        window?.fillBranches(menu)
        if menu.numberOfItems > 0 { menu.addItem(.separator()) }
        for (title, command, key) in [
            (w.newBranch, "newBranch", ""), (w.renameBranch, "renameBranch", ""),
            (w.deleteBranch, "deleteBranch", ""), ("", "", ""), (w.commit, "commit", "\r"),
            ("", "", ""), (w.undoStep, "undo", ""), (w.redoStep, "redo", ""),
        ] {
            if command.isEmpty {
                menu.addItem(.separator())
                continue
            }
            let item = NSMenuItem(
                title: title, action: #selector(ProjectWindow.runCommand), keyEquivalent: key)
            item.representedObject = command
            menu.addItem(item)
        }
    }
}
