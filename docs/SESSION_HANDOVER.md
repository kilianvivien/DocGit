# Session handover

Read [AGENTS.md](../AGENTS.md) first and sync main. The latest work is the project context and the default agent, which started from `d919fd6`. The one before is the comparison table of 0.2.0, which started from `025729d`. The session before it started from `a211fa7`. **The next work is [version 0.3.0](IMPLEMENTATION_PLAN.md), planned on 30 December 2026.** See also the [build instructions](HANDOVER.md#build-and-check).

## Done

- **Version 0.2.1 for the Mac**, published on 30 December 2026 with [notes](releases/v0.2.1.md). Windows keep their size. Its update is signed for the Mac.
- **Table cells** with paragraphs, lists, colours, lines and a vertical place, **capitals**, and an import that names every loss. See the [handover](HANDOVER.md#built-last).
- **[Project context](PROJECT_CONTEXT.md)**, with a search, an index and four tools for the agent.
- **[A default agent](AGENT_MODE.md#the-default-agent)** that starts at once, with a menu to switch.
- **The tabs of the right pane** as floating glass, with more room below them.
- **The comparison table of 0.2.0** replaces the one made from points. Its columns are branches, commits or dropped files, and its last one is the final text. The guide, the introduction, the samples, Tracks, **Compare two files** and the instructions of the agent lead to it. See the [plan](archive/PLAN_TO_0.2.md#asked-for-by-the-owner), item 17, and the [architecture](ARCHITECTURE.md#the-comparison-table).
- **Version 0.2.0** in the source, with [notes](releases/v0.2.0.md). It was published for the Mac on 28 December 2026, and the Linux package was added the same day.
- **Claude Code from outside.** It connects to the open project over MCP, from its own window. DocGit never starts it, because its terms do not let another app drive it. See [agent mode](AGENT_MODE.md#claude-code-from-outside).
- **A service with an API key** as an agent, made with Albert API in mind, in the same pane and also on the web. It also corrects, rephrases and defines from the right-click menu where there is no model of Apple. See [agent mode](AGENT_MODE.md#a-service-with-an-api-key).
- **Apple’s model** for the same three actions, on a Mac that has it.
- **A menu in the menu bar of the Mac.**
- **Import of other kinds of files**: PDF, older Word files, slides, sheets and e-books. See [the formats](WEB_PROTOTYPE.md#supported-files-and-limits).
- **Preparation of 0.1.0 for the Mac**: signed ad hoc, not notarized, published on 27 December 2026, with updates turned on.
- **F4 to F7 of the plan**: progress of a review, an agenda, identical positions together, and a room that returns blank after its display was away.
- **Faults repaired.** The welcome page could start its clip behind an open guide. A commit right after typing failed while the Points pane was open, because reading the points discarded the prepared commit. The tool server did not wait for its port to be free, so a quick reconnection could change the address for no reason.

## Decisions

- **Decided: Albert API stays in the desktop apps.** It refuses calls from web pages, and the web demo gets no relay.
- **Recommended, for the owner to decide:** no [embeddings](PROJECT_CONTEXT.md#embeddings) for now. Nothing was downloaded and no dependency was added.
- **Decided: the project context and the default agent are part of 0.2.0.** The [notes](releases/v0.2.0.md) have them.
- **Open for the owner:** **`anydoc`** as the reader of other files. It is young and its version is fixed. With files saved by LibreOffice it keeps deleted words beside inserted ones in tracked `.doc` and `.rtf` files, and joined two rows of a table in a PDF. The import warns of both.

## To do next

Start with [M1 of the plan](IMPLEMENTATION_PLAN.md#m1-measure-first). These trials of 0.2 are still open, and the plan takes up those of the Mac and the agents:

1. Try the project context with a real agent and real documents, and the default agent on each system.
2. Try the comparison table on real work, and an update from 0.1.0 to 0.2.0 in the Mac app and on Linux. The update is signed for both. See [desktop updates](UPDATES.md#what-is-not-checked).
3. Try what the [Mac release handover](MAC_RELEASE_HANDOVER.md) still lists as not tried.
4. Try Claude Code with a real account. It is in its test list.
5. On Windows the key is kept in a file, and a second file exists for the time of a request.

## Test record

For the release of 0.2.1, on a Mac, on 30 December 2026, from `a65a42c`: the Rust workspace, Clippy, formatting, the script tests, 196 browser tests and the checks of the Mac app passed. The two browser tests for the Linux package were skipped. A copy of the app was started twice with a saved size and kept it. The published file was downloaded again and is identical. Not run: the fixture check, the two document experiments, an update through the app, a first start with the warning of macOS, windows with tabs and a second display.

For the Linux package of 0.2.0, on Ubuntu 24.04 in a cloud session, on 28 December 2026, from the tag `v0.2.0`: `desktop/packaging/linux.sh` built it, 247 Rust tests passed and one is ignored, and the installed package showed its first page on a virtual screen. Not run: the browser tests, Debian 13, a real desktop, work on a document in the installed app, and an update from 0.1.0.

For the release of 0.2.0, on a Mac, on 28 December 2026, from `39dc414`: 241 Rust tests and 196 browser tests passed, in the Chromium of a newer Playwright than the pinned one. The two for the Linux package were skipped. Clippy, formatting, the script tests, the fixture check, the two document experiments and the checks of the Mac app itself passed. The published files were downloaded again and are identical. Not tried: an update from 0.1.0 through the app, and a first start with the warning of macOS.

On a Mac, on 28 December 2026, for the project context and the default agent: 189 browser tests in Chromium passed and the two for the Linux package were skipped. The Rust workspace, Clippy, formatting, the TypeScript check, the script tests, the fixture check and the two document experiments passed. The Mac app was built and passed its own checks. Apple’s model was tried on two public licences and one short note. Not run: a real agent on a context, the new window by hand in the Mac app, Firefox, WebKit, Windows, Linux and a screen reader.

For the comparison table, on the same Mac and day: the browser tests in Chromium, the whole Rust workspace, Clippy, formatting, the TypeScript check, the script tests, the fixture check and the two document experiments passed. Two browser tests for the Linux package were skipped. The Mac app was built and passed its own checks. Not run: Firefox, WebKit, Windows, Linux, Microsoft Word, a touch screen and a screen reader.

For the session before:

On Linux, with the finished code:

- The last full run in Chromium passed 174 of 175 browser tests. The other one expected the old version number. It was corrected and passed with the other update tests.
- The whole Rust workspace, Clippy, formatting, the TypeScript check, the script tests, the fixture check and the two document experiments passed.
- The code of the service agent passed the checks of the compiler for macOS and Windows. It was not linked or run there.

Not run: Firefox, WebKit, macOS, Windows, any installed Office application, and any real account or key.
