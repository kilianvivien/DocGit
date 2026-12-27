# Session handover

Read [AGENTS.md](../AGENTS.md) first and sync main. This session started from `a9f63e2`. See the [roadmap](IMPLEMENTATION_PLAN.md) and [build instructions](HANDOVER.md#build-and-check).

## Done

- **Settings.** Storage lists each project with its size and actions. Appearance has zoom and reduced motion. Documents has the text format and a version ID in filenames for each format. The single version ID setting is gone. Its old value still counts for a format that has no choice of its own. See [what was built last](HANDOVER.md#built-last).
- **Copying another project** in the desktop apps no longer closes the one on the page. See `export` in `desktop/src/lib.rs`.
- **Introduction, first screen and guide** are new. The owner found the shared guide and tour broken. The clip is now a component, `Clip` in `web/clip.ts`, and is no longer moved between the page and a dialog. To change a scene, edit the times in `movesOf` and the chapter starts.
- **A sweep** of 25 screens at 1,280, 820 and 390 pixels, over light, dark, English and French. It fixed overlapping settings categories on phones, an empty line and a misplaced summary in the export dialogs, and deletion buttons that looked like any other.
- **The working screens.** The choice slides between views and tabs. The lines of Tracks run in when it opens and when a commit is added. Folded parts, menus and dialogs open and close softly. Points show their state in colour, with a full or an empty dot. Menus, right-click menus and the list of commands have icons and shortcuts, and deletions are red. **Changes committed** passes over the page and leaves after five seconds, so the text no longer moves. The window that compares pages, the empty comments and the session have the look of the rest.
- **A right-click menu opened with the mouse** marks nothing until the mouse or an arrow key chooses. From the keyboard, the first action still has the focus.
- **A test was repaired.** `three_sessions_with_word_and_writer_mandates_and_a_late_return` changed the words of a coloured cell without its colours, and failed since the coloured tables.

## To do next

1. Ask the owner to look at the clip, the first screen, the guide and the new movements in a browser and in the Mac app. Only Chromium was used here, not Safari, Firefox or the desktop windows. The headline uses the serif font of the system, which this cloud machine does not have.
2. Check long multipage tables in Word and in a PDF reader, French labels, wide tables and the import of an edited Word copy. No installed Office application was used here.
3. Try the storage settings in the real desktop windows. Tests played the dialogs of the system.
4. `only_the_agent_of_the_conversation_reaches_the_tools` in `desktop/src/mcp.rs` failed once under load, when the server closed a refused connection before the test had read the answer. It passed three times alone.

## Test record

On Linux, with the finished code:

- All 156 browser tests passed in Chromium, including five new ones for movement and menus.
- The whole Rust workspace passed, with one test ignored as before. Clippy, formatting and the TypeScript check passed.
- The script tests, the fixture check and the two document experiments passed.
- `reference.spec.js` "pages of fonts" failed in one earlier run, with a difference of 7.66 for a limit of 3, and passed in the two later ones. The cause was not looked for.
- Screens were looked at in 1,280, 820 and 390 pixels, in part of the combinations of light, dark, English and French.

Not run: Firefox, WebKit, macOS, Windows, and any installed Office application.
