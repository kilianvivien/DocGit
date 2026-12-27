# 0002. Mac shell

**Status:** in use for 0.1.0, 27 December 2026. It answers D6 in the [PRD](../PRD.md#13-decisions-needed-from-the-owner). The trial of a native screen is over, and it was removed.

## Decision for now

The Mac app is written in Swift. It owns the window, the toolbar, the menus, the dialogs and the room screen. The page, the same as on the web, does the writing and the review inside that window. The system draws the glass of the toolbar and the sidebar.

## Why it leans this way

| Subject | Page in a native window | SwiftUI |
|---|---|---|
| Work | Written and tested once for four systems | The editor, tracked words, tables, footnotes, Tracks and Points would be written again |
| Look | Glass, toolbar, menus and dialogs come from the system. Text comes from the page | Everything comes from the system |
| Results | The browser tests cover it | Needs its own tests |
| Memory | Pays for the helper processes of the web view | Lower. To be measured |

These are reasons from building.

## First trial, 26 December 2026

The owner opened both screens on a Mac and has not chosen yet. The native columns are easier to read, mostly through their layout: thin lines instead of a grid, a serif face for the text, and one group per article. The page has taken over the lines and the face. The groups can come with the [inspector](0003-inspector.md). The trial also shows a defect of the native screen: deleted and added words touch.

## Trial removed, 27 December 2026

The owner had the native screen removed before 0.1.0. The page stays, as decided above. The checks of typing, VoiceOver and memory between the two screens were not done. The code of the trial is in the history, up to commit `aa34652`.

The shell and the host would also serve native screens, so one can be tried again later, one at a time.
