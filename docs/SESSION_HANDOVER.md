# Session handover

Read this first to go on with the work. Last changed on 1 January 2027.

**The work on 0.3.0 is on `main` since 1 January 2027**, merged as `79cc188` from `feature/0.3.0` with [pull request 3](https://github.com/kilianvivien/DocGit/pull/3). Start from `main`, and do not go on with the old branch. **[Version 0.3.0](https://github.com/kilianvivien/DocGit/releases/tag/v0.3.0) is published for the Mac, Linux and Windows since 1 January 2027**, from `f409731`, with a signed update for the three. The owner chose to release it with the automated checks in Word, without waiting for the rest of the plan. The web demo is built from `main`, so it gets new work before any release.

## Where 0.3.0 stands

The [plan](IMPLEMENTATION_PLAN.md) has the full scope. The [handover](HANDOVER.md#state-by-theme) has the details of what is built.

| Milestone          | Built                                                                          | Still to do                                                               |
| ------------------ | ------------------------------------------------------------------------------ | ------------------------------------------------------------------------- |
| M1 Measure         | Benchmarks, a size check, projects of 0.1.0 and 0.2.1, a script for Word       | The 20 files made in Word, and measurements of the Mac app                |
| M2 Never lose work | Backups, approvals that are asked again, tests that stop each write            | Backups and their dialogs in the real Mac app                             |
| M3 Word files      | Untouched passages, references, pictures, marked objects, review of formatting | The 20 files made in Word, long documents, and Word for Windows           |
| M4 Light and fast  | The page starts with 181 KB compressed, from 289 KB. The rest loads after it   | Start time and memory of the Mac app, and memory across repeated sessions |
| M5 Agent           | Mixed drafts, comparison row sets, sourced briefings and contribution review   | Real accounts in both languages                                           |
| M6 Polish          | PDF language tags, plainer words and backup list focus                         | The three walkthroughs, VoiceOver, a French reader                        |
| M7 Release         | Published and signed for the three systems                                     | Check the update through the app, and try the Linux and Windows apps      |

## Latest implementation

- **Agent.** [Tool behavior](AGENT_MODE.md#review-tools-in-030) and [draft replay](../web/agent/proposals.ts). Use `draft: true` from the first edit for multi-call tasks. Document edits share a selection and undo step. Comparison rows have their own selection and table undo. A proposed choice never commits the final text. Briefings can be copied or saved as text.
- **Performance.** The project controller now imports [its words](../web/project-words.ts) and [browser updates](../web/watch-build.ts). The points pane defers decision forms until they are needed. The history rail and comparison table skip redundant redraws. Run `node bench/negotiation.js --profile` after building for timing and memory counters.
- **Accessibility.** PDF language detection includes cells and footnotes. The list of backups retains expanded rows and returns focus to the restored row.
- **Release.** [Notes in both languages](releases/v0.3.0.md). The Linux and Windows packages come from the [Desktop workflow](../.github/workflows/desktop.yml), which only starts by hand: `gh workflow run desktop.yml`. The Mac app is built on the owner’s Mac from the same commit. The release was made with `gh release create --draft`, signed by the owner, then published. The Checks and Release workflows are off. Release expects a commit in the first line of the notes, which those since 0.2 do not have.

## Waiting for the owner

- **The update to 0.3.0** from 0.2.1 through **Settings > Updates** on a Mac. It was not tried.
- **Windows and Linux.** Install the packages, open, write, save and restart. Nobody has used the Windows app yet.
- **Word files.** At least 20 fictional or public documents written in Microsoft Word, then the same [check](QUALIFICATION.md#microsoft-word-1-january-2027) as for the fixtures.
- **A Mac.** The app was built and passed its own checks on 1 January 2027. Its start time and memory are still to be measured, 30 runs each.
- **Accounts.** One task in French and one in English with each [agent](IMPLEMENTATION_PLAN.md#real-accounts).
- **People.** A French reader for every text.

## Decisions

- **Decided on 31 December 2026:** the correction to saving goes out with 0.3.0, without a 0.2.2.
- **Decided on 31 December 2026:** 0.2 does not need to read projects of 0.3.
- **Kept, and open to change:** any edit while an approval card waits makes DocGit ask again, not only an edit of the passage in question.
- **Decided: Albert API stays in the desktop apps.** It refuses calls from web pages, and the web demo gets no relay.
- **Recommended, for the owner to decide:** no [embeddings](PROJECT_CONTEXT.md#embeddings) for now. Nothing was downloaded and no dependency was added.
- **Decided: the project context and the default agent are part of 0.2.0.** The [notes](releases/v0.2.0.md) have them.
- **Decided on 31 December 2026:** the Mac app may take about 30 MB, and up to 40 MB. It had 28 MB in 0.2.1. “Light” is relative: work on speed and memory, not on sizes.
- **Decided on 31 December 2026: `anydoc` stays**, as the layer that lets DocGit open almost any file. It is young and its version is fixed. With files saved by LibreOffice it keeps deleted words beside inserted ones in tracked `.doc` and `.rtf` files, and joined two rows of a table in a PDF. The import warns of both.

## Seen in the interface

A sweep of the main screens on 1 January 2027, at 390, 640, 900 and 1,280 pixels, in English and light, and in French and dark. Nothing ran over the edge, no button was without a name and no contrast was too low. The backups and a connected agent were not looked at. Left for [M6](IMPLEMENTATION_PLAN.md#m6-polish):

- On a phone, the text of a card in **Session** is squeezed into a narrow column.
- On a phone, the floating bars for the zoom and the views cover some of the text.
- The French says both “Session” and “séance”, and both “commit” and “Valider”.

## Good to know

- The first browser tests that use the desktop host compile it, which can take longer than a test may last. Run `cargo build --locked -p docgit-desktop --example bridge` before them. Otherwise tests of `agent.spec.js` can fail with “Test timeout … while setting up "desk"”.
- With several workers on a small machine, a test sometimes runs out of time. Run it alone before looking for a fault.
- The reference PDFs change when the structure of a PDF changes. After `DOCGIT_APPROVE=1 cargo test --test reference`, check that the pictures of the pages are the same.
- A cloud session may be refused when it deletes a branch on GitHub. The owner then does it.

## Test record

For the release of 0.3.0, on an M4 Pro Mac with macOS 27.3, on 1 January 2027, with the files of `f409731`: 281 Rust tests and 228 browser tests passed, with Clippy, formatting, the script tests, the fixture check and the size check. The two browser tests for the Linux package were skipped. From a clean checkout of the commit, the Mac app was built and passed its 65 checks. GitHub built the Linux package, and the Windows packages after their 32 desktop tests. The seven published files were downloaded again and match the signature. [Microsoft Word](QUALIFICATION.md#microsoft-word-1-january-2027) opened, saved, accepted and refused as expected.

Memory, two runs of each: 0.3.0 took about 266 MB with an empty project and 386 MB with columns, 0.2.1 from 271 to 286 MB and from 386 to 407 MB. The self-test prints more, because it counts the web views of every app on the Mac: take away what `ps` shows before it starts. Neither meets the [budget](PRD.md#proposed-performance-budgets) of 150 MB for an empty window.

On an M4 Pro Mac on 1 January 2027, from `1d4c588` with the corrections below: the Mac app was built with the split page for the first time and passed its own 65 checks. 281 Rust tests and 228 browser tests passed, with Clippy, formatting, the script tests, the fixture check, the two document experiments and the size check. The two browser tests for the Linux package were skipped. Typing in 150,000 words took 27.7 ms at the 95th percentile in Chromium. With six sources and 200 points, each view opened in less than 0.5 s. These are single runs in Chromium, not the 30 runs of the Mac app that the plan asks for. Not run: Microsoft Word, a real agent account, VoiceOver, and the interruption tests, which need Linux.

- **Corrected.** A click on a point could miss it after another one was open: a rule of the style sheet from `f52e0f7` changed the height of the row that lost the focus. The rule is gone, and a test covers it.
- The benchmarks now set their language. On a Mac in French, the one with six sources looked for English buttons.
- Notes of a version newer than the app may not be in `docs/releases`: a test refuses them. Raise the version first.
- **Known.** The Undo button does nothing while a change is being saved, as in 0.2.1. Two agent tests now wait for the save.

On Linux after the mixed-draft changes, the release WebAssembly build and Linux desktop bridge built. The size check passed (181 KB compressed at startup). All 34 tests in the Rust pages, reference, table and versions suites passed, including the development fixture. The 11 script tests, fixture generator check and two document experiments passed. Targeted Chromium checks covered both 20-edit restart scenarios, stale approvals, mixed edits and table resizing, five proposed rows with one changed choice, ten briefing links and text export in each language, an outside agent invited to place a contribution, resuming five contributions, backup focus, Points, sessions, Tracks and table keyboard operations. These used stand-ins. The full browser and Rust suites and Clippy remain to be rerun before release.

**Performance remains open.** Chromium 156 on this two-CPU Linux host completed the six-source profile. Opening the comparison table was slowest at 6.7 s. On the 150,000-word typing test, all input checks passed and four saves completed, but p95 was 642.8 ms against a 50 ms budget. The frontend from `cd1a061` with the same new WebAssembly files measured 635.8 ms on this host. These single runs do not establish a speed change. Repeat on the reference Mac. The budget has not been raised.

At `906baf1`, on Linux in a cloud session with Node 22, on 31 December 2026: 222 browser tests in Chromium passed in one run, and 285 Rust tests. The interruption tests of the desktop host and of the core, the two document experiments, Clippy, formatting, the script tests, the fixture check and the size check passed too. The pictures of the reference PDF pages did not change. Not run on this commit: the typing and table benchmarks, a Mac, Microsoft Word, a screen reader, a real agent account, Firefox, WebKit and Windows.

Earlier runs of 0.3.0 are in the [handover](HANDOVER.md#resume-the-work-on-030).

## Before 0.3.0

### Done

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

### Trials of 0.2 still open

1. Try the project context with a real agent and real documents, and the default agent on each system.
2. Try the comparison table on real work, and an update from 0.1.0 to 0.2.0 in the Mac app and on Linux. The update is signed for both. See [desktop updates](UPDATES.md#what-is-not-checked).
3. Try what the [Mac release handover](MAC_RELEASE_HANDOVER.md) still lists as not tried.
4. Try Claude Code with a real account. It is in its test list.
5. On Windows the key is kept in a file, and a second file exists for the time of a request.

### Test record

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
