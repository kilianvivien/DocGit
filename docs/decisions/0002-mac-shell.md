# 0002. Mac shell

**Status:** provisional, 26 December 2026. It answers D6 in the [PRD](../PRD.md#13-decisions-needed-from-the-owner) for building. The owner confirms or reverses it after trying both screens on a Mac.

## Decision for now

The Mac app is written in Swift. It owns the window, the toolbar, the menus, the dialogs and the room screen. The page, the same as on the web, does the writing and the review inside that window. The system draws the glass of the toolbar and the sidebar.

## Why it leans this way

| Subject | Page in a native window | SwiftUI |
|---|---|---|
| Work | Written and tested once for four systems | The editor, tracked words, tables, footnotes, Tracks and Points would be written again |
| Look | Glass, toolbar, menus and dialogs come from the system. Text comes from the page | Everything comes from the system |
| Results | The browser tests cover it | Needs its own tests |
| Memory | Pays for the helper processes of the web view | Lower. To be measured |

These are reasons from building. How the two feel is still open.

## First trial, 26 December 2026

The owner opened both screens on a Mac and has not chosen yet. The native columns are easier to read, mostly through their layout: thin lines instead of a grid, a serif face for the text, and one group per article. The page has taken over the lines and the face. The groups can come with the [inspector](0003-inspector.md). The trial also shows a defect of the native screen: deleted and added words touch.

## How to settle it

Open the River Marel sample. Compare **Session > Columns** with **View > Columns in SwiftUI (Trial)**. The native screen reads the same answer from the same host and saves nothing.

| Check | Page | SwiftUI |
|---|---|---|
| Look, light and dark | To do | To do |
| Typing, accents, dictation, spelling | To do | To do |
| VoiceOver and full keyboard access | To do | To do |
| Memory | To do on the reference Mac | On a test machine, 4 MB more with this screen open as well |
| Size of the code for this screen | Shared with the web | About 200 lines, read-only |

If the native screen is clearly better, the shell and the host stay, and screens can move to SwiftUI one at a time. After the decision, remove [the trial](../../mac/Sources/Columns.swift).
