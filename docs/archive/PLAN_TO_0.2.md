# DocGit plan up to 0.2 (archive)

> **Archived on 30 December 2026.** The [current plan](../IMPLEMENTATION_PLAN.md) covers 0.3.0. This one records phases 00 to 14, their gates, the V1 qualification milestones and the feature proposals F1 to F16. Only its links were changed. “To do” here is not a commitment.

**Scope:** [PRD 0.4](../PRD.md), from the web prototype to desktop V1. Technical choices are in the [architecture](../ARCHITECTURE.md)  
**Status, 26 December 2026:** the code planned for V1 is written, and no gate after Phase 06 is formally closed. What remains is mostly checking with real machines, applications, accounts and people. [Where things stand](#where-things-stand) sums up each phase, and [Next steps](#next-steps) says what to do, in order.

The hardest promise in the PRD is that nothing is flattened: every position, session and decision stays separate and can be found again. So the plan builds the history first, then import, and the toolbar later. The first useful build lets someone import two returned files, settle some points, commit with the others still open, close the browser and carry on the next day.

Use the [qualification milestones](#v1-qualification-milestones) to track release evidence. The [feature milestones](#proposed-feature-milestones-after-v1) track five early implementations and the remaining proposals.

## Where things stand

“Built” means written, with automated tests that pass on Linux. It does not mean that the gate is closed.

| Phase | State | What keeps it open |
|---|---|---|
| 00 Risks | Measured on models and published texts | Files edited in Microsoft Word. Sessions with drafters |
| 01 to 06 Window, history, editor, files, points, views | Built | Usability sessions in both languages |
| 07 Web prototype | [Released](https://docgit-demo.vercel.app) | The mock session by someone who drafts for a living |
| 08 Mac app | Built. The first alpha ran on a real Mac | Compiled and self-tested on macOS 27 on 27 December 2026. Projector, VoiceOver |
| 09 Comments and full exchange | Built, with Writer files | Word itself, including pictures in cells and headers |
| 10 Larger negotiations | Built | Performance budgets on reference hardware |
| 11 Windows and Linux | Built. 0.2.1 is published for the Mac, 0.2.0 for Linux, alpha 2 for Windows | Nobody has used the Windows app. Signed updates are on since 0.1.0, and not tried on either system |
| 12 Pages | Built | Native print on each system against the approved reference pages |
| 14 Agent | Built, experimental | Real accounts and models, Antigravity, Mac and Windows |
| 13 Release | [Evidence is being collected](../QUALIFICATION.md) | Everything above |

The GitHub workflows are turned off, so every check is run by hand. See the [handover](../HANDOVER.md#build-and-check).

## Next steps

In this order. A step names who can do it and how to see that it is done.

### 1. The agent with real accounts

*The owner, half a day, on a Mac or a Linux computer. No code first.*

1. Install one agent with the command shown in the pane, and sign in from the pane.
2. With the River Marel sample, run the six ideas of the empty conversation, in French, with **Ask before changes**.
3. Then ask for a whole task: “Compare the two branches, prepare a compromise on the deadline and commit it.”
4. Write down each time the agent used the wrong tool, lost its way or asked twice for the same thing.
5. Repeat with the two others. **Antigravity has never been run**, so expect to adapt how its calls are recognised in [`chat.ts`](../../web/agent/chat.ts).

**Done when** each agent finishes the task without help and no change appears without its card. Then correct the [skills](../../web/agent/skills) from the notes, decide on the terms of each maker, and remove the word “Experimental” for the agents that passed.

### 2. The Mac app

*The owner, one day.*

1. Run `sh mac/build.sh` and fix what does not compile. [`Page.swift`](../../mac/Sources/Page.swift) changed for the agent.
2. Go through the [trial list](../DESKTOP.md#to-try-on-a-real-mac), which now has the agent, the new pane and the settings.
3. Check that no process of the agent is left after closing the window and after quitting.

**Done when** every line of the list is ticked or has an issue.

### 3. Word and Writer

*Anyone with Microsoft Word, two hours.*

1. Open a Word copy with comments and one with tracked changes. Answer, accept, save and import them again.
2. Repeat with a long numbered agreement, landscape pages and a table of contents.

**Done when** the losses are on the [list of limits](../WEB_PROTOTYPE.md#supported-files-and-limits), with a test for each repair.

### 4. Desktop updates

*The owner keeps the key on their computer, as decided on 26 December 2026. The code and the **Updates** settings are built, and the public key is in the app since 27 December 2026. See [Desktop updates](../UPDATES.md).*

1. Owner: make the key with `npm run update:key`, keep a second copy offline, and add its public half to `desktop/src/update.rs`.
2. An update and the question before a restart worked on a Mac on 27 December 2026. Still to try: a failed start on a Mac, and all of it on Windows. On Linux, try the question for the password.
3. **Done** with 0.1.0, which has the key inside and is signed with `npm run update:sign`.

**Done when** alpha 3 updates itself to alpha 4 on the three systems.

### 5. Workflows and alpha 3

*When GitHub runs the jobs of this account again, planned for early January 2027.*

1. Enable the three workflows and get them to pass on `main`.
2. Build the four packages, check them with `npm run verify:release`, and publish alpha 3 with notes in both languages.
3. Add its project to the [fixtures](../../fixtures/projects/README.md).
4. Have someone use the Windows app for the three scenarios.

### 6. People

*Five English-speaking and five French-speaking people per round.*

1. Run the [usability checks](../PRD.md#how-success-will-be-measured), without the agent, so that the core is judged alone.
2. Then a short session with the agent: do people read the cards, and do they know what was sent and to whom?
3. Have a French speaker review every text, a screen reader user on each system, and someone the pages in print.

### 7. Release

Close the open requirements of the [qualification record](../QUALIFICATION.md), freeze a candidate and follow the [rehearsal](../QUALIFICATION.md#rehearsal).

### Completed implementation tasks

Done on 26 December 2026: an **Agent** entry (⌥⌘A) in the View menu of the Mac, still to be compiled in step 2; pictures in table cells, headers and footers; filters for a person, for comments and for spaces in Tracks; a commit message composed from the changes; an agent test on 30,000 words; and [approved reference pages](../../fixtures/pages/README.md) for print and PDF.

## Delivery map

Each phase ends with something that can be shown and tested. The order suits one team. The “Requires” column shows what can overlap.

| Phase | Deliverable | Requires | Milestone |
|---|---|---|---|
| 00 | Remaining risks tested, interface tested | PRD, architecture | **Feasibility** |
| 01 | Bilingual web shell, deployed on Vercel | 00 | Internal |
| 02 | History: objects, branches, commits, recovery | 01 | Internal |
| 03 | Structured editor with stable block identities | 02 | Internal |
| 04 | Import and export: files become history | 03 | Internal |
| 05 | Points, taking in, merge | 04 | Internal |
| 06 | Changes, columns, tracks, lens, sessions and room | 05 | Internal |
| 07 | Web prototype release | 06 | **Web prototype** |
| 08 | Mac app | 07 | **Mac preview** |
| 09 | Comments, suggestions, full exchange with ODT | 07 | Internal |
| 10 | Six sources, version series, reports, full history tools | 07 | Internal |
| 11 | Windows, Linux, portable projects | 08, 09, 10 | **Review beta** |
| 12 | Print and page comparison | 09 | Internal |
| 14 | The agent beside the text, moved into V1 by the owner | 08, 09 | Internal |
| 13 | Qualification and release | 11, 12, 14 | **V1** |

Estimate dates after 00, from measured results and the people available.

**Decisions this plan waits for.** D1 (interface) and D5 (project container) are settled in [PRD section 13](../PRD.md#13-decisions-needed-from-the-owner). D2 (words shown to users) is needed before 01. D6 (Mac shell) is settled at the start of 08. For the others, the phases follow the “until decided” column.

**Put it in front of drafters early.** Run short sessions with three to five people who draft or negotiate texts for a living: on the [mockup](../mockups/final.html) in 00, on their own kind of files at the end of 04, and on a full mock session at the end of 06. Include at least one person who assembles documents from several contributors. Ask what they expect each action to do before they do it.

## Engineering boundaries

The [architecture](../ARCHITECTURE.md) makes the technical choices. This is how the work divides. A change to a choice is recorded as a [decision](../decisions).

| Module | Responsibility | Must not |
|---|---|---|
| `store` | Git objects, references, operation log, transactions, integrity | Know what a paragraph is |
| `model` | Blocks, sections, points, positions, decisions, and their conversion to files in a tree | Read a database |
| `match` | Pair the blocks of two texts, list what is ambiguous | Guess silently |
| `compare` | Word groups shared by all views | Know about screens |
| `history` | Import commits, taking in, merge, pick, restore, origin | Invent or alter a decision |
| `formats` | DOCX, Markdown, then ODT. Read, report losses, write, read again | Load anything from outside |
| `app` | Editor, views, language, accessibility | Contain merge logic |
| `host` | Storage location, files, windows for each platform | Differ in results |

The first six are the Rust core. `store` reaches SQLite through a small interface, so tests run in memory, the browser uses SQLite’s own WebAssembly build, and desktop uses the native library.

### Invariants

Automated tests check these in every phase, on fixed cases and on random ones. A failure stops the work.

| ID | Invariant |
|---|---|
| I1 | A commit read back is identical to what was written, on every platform |
| I2 | An export to Git passes `git fsck --strict` and has the same commits, branches and parents |
| I3 | After an interruption at any write, the project is in the state before or the state after |
| I4 | The preview of a commit and the commit are the same tree |
| I5 | Importing an unchanged export reports no change |
| I6 | A source is never credited with a change it did not make |
| I7 | Import changes one source branch and nothing else |
| I8 | Import and taking in never create, change or remove a decision. Merging a branch carries its decisions over unchanged, and two that disagree reopen the point |
| I9 | Taking sources in gives the same tree in any order, and twice is the same as once |
| I10 | An alternative disappears only when its own source withdraws it |
| I11 | Applying every change from A to B gives exactly B |
| I12 | Nothing private is found in an export or in the room window |

The models in [docs/experiments](../experiments) already check parts of I2, I5, I6, I8, I9 and I10. They become the first test fixtures.

## Phase 00: Prove the remaining risks

The storage format and the rules for returned files have been [tested on models](../ARCHITECTURE.md#11-what-is-proven-and-what-is-not). These questions remain. Work in this order, set a time limit for each, and stop to replan when an answer is no.

| # | Question | Test | Passes when | If not |
|---|---|---|---|---|
| 1 | Are blocks matched well on real texts? | Four pairs of public drafts, two in English and two in French, with moved and renumbered articles. Compare with matches made by hand | No wrong match goes unflagged. At most 5% of blocks need an answer | Ask more often. Narrow the first release to returned copies with known exports |
| 2 | Is the word comparison readable? | The same pairs. A drafter lists the changes by hand | No substantive change missed. Fewer than 5% badly grouped | Tune the grouping before any view is built |
| 3 | Does text survive Word and Writer unedited? | Export, open, save, import, on 20 varied files | Zero changes reported | Normalize what these programs rewrite, case by case, with a test for each |
| 4 | Can a difficult DOCX be edited without damage? | Change one sentence in five complex files, export with original XML for the rest, open in Word | Only that sentence differs | Keep the original XML for whole sections and restrict editing |
| 5 | Does the core run well in a browser? | Rust and SQLite in a worker, large fixture, in Safari, Firefox and Chromium | Commit under 200 ms, project opens in 2 s, download under 5 MB | Move heavy work to loading time, then reduce the size limit |
| 6 | Can people type? | ProseMirror with 6,000 blocks, dead keys, composition, tables and undo during a comparison | 50 ms at the 95th percentile, no lost accent, no duplicated ID | Render only visible sections |
| 7 | Does the interface work? | Session task on the mockup with a secretary, a chair, a delegate and two coordinators of joint documents, without coaching. Then six sources, 200 points, 100 pages, a narrow window and 200% zoom | Four of five finish. Nobody records an agreement by mistake | Adjust the mockup and repeat. Reopen the matching point of D1 if needed |
| 8 | Can a text be removed for good? | Remove a clause from a project with branches, tags, decisions and receipts, then search the raw file | Not found. Everything else opens | Do not promise it in V1 |

Questions 1 to 6 can run in parallel with 7. While doing this, build the corpus: English and French files made in Word, Writer and Markdown for the three PRD scenarios, with duplicate clauses, merged cells, nested lists, moved articles, footnotes, silent edits beside tracked ones, and unsupported objects. Use synthetic or public texts only. Write expected results by hand, apart from the code.

**Gate.** A scorecard for each question, the declared DOCX subset, an answer to D2, and the budgets corrected from measurements.

## Phase 01: A bilingual web shell

1. Set up the workspace, the WebAssembly build, the web app, language catalogs, fixtures and tests. Pin tool versions and document the commands.
2. Deploy to Vercel as a static site, with a preview for each change. Set a strict content security policy that blocks connections to other hosts. No analytics at first. Page views of the web demo are counted since 27 December 2026, never in the desktop apps.
3. Build the window from the [mockup](../mockups/final.html): sidebar shown and hidden, view switcher, sheets, menus, light and dark, keyboard and focus.
4. Run formatting, static checks, unit tests, a missing-translation check and browser tests in CI.

**Gate.** The deployed page opens in Safari, Firefox and Chromium. Language switches in place. Everything on it works from the keyboard. CI fails on a missing translation.

## Phase 02: History

1. Build `store`: Git encoding, hash checks, references, operation log, transactions. Keep an in-memory version for tests.
2. Build the project file with its schema version, and refuse or open read-only what is newer.
3. Add working copies, one for each branch, written within two seconds of a pause. Switching branches neither loses nor mixes them.
4. Add commit from a candidate tree, branch, tag, rename, delete and restore. Undoing any of them is a new operation.
5. Compute the layout of the history map: lines, stations, exact departure points and merges. Test it on generated histories. Add a plain list of commits, reading an old commit, and a comparison of any two commits.
6. In the browser, keep projects in private file storage. Let one tab write. Ask for persistent storage, show how much is used, and add **Download project** and **Open project**.
7. Export to a Git repository, for the tests first. The command for users comes in phase 10.

**Gate.** I1 to I4 pass, with a simulated failure at each write. Change 30 to 45 on one branch, close the tab, reopen, and find both branches and the uncommitted text. Delete a branch and get it back. Damage one object and see which commits it affects.

## Phase 03: The structured editor

1. Extend the text to headings, numbered articles, lists, tables, emphasis, links and footnotes. Apply the [rules for block IDs](../ARCHITECTURE.md#8-working-copy-and-commits) on split, join, copy, move and delete.
2. Build the prototype editor: named styles, simple tables, find, paste, outline, moving an article. Undo stays with its branch.
3. Track text typed since the last commit without asking the user to turn anything on.
4. Provide reading order, headings and changes to screen readers.

**Gate.** Move an edited article, commit, and see one move with one edit inside it. The comparison of the commits before and after gives exactly the edits made.

**State.** Built, and the gate passes in native tests and in Chromium. The gate stays open until the editor is tried in Safari and Firefox, with a screen reader, and with real keyboards and input methods. See [the editor](../DEVELOPMENT.md#the-editor).

## Phase 04: Import and export

This phase turns files into history. It is the center of the product, so it comes before the views.

1. **Read.** DOCX and Markdown in the declared subset. For a DOCX with tracked changes, produce the text with them accepted and with them rejected. List what could not be read. Limit unpacked size, XML depth and image size.
2. **Write.** Clean DOCX, starting from the original package, with original XML for unchanged blocks. Read each file again before saving it. Store a receipt.
3. **Match.** Identical blocks, then similar ones in order, then moves. List the ambiguous ones.
4. **Find the starting version.** Use the receipts, show the evidence, ask when two are equally likely.
5. **Record what was touched.** Update the source’s positions for touched passages only. Flag unmarked changes and passages that still hold brackets.
6. **Import a separate contribution.** One commit as received, one with its passages placed. Suggest a chapter for each and recognize what is already there.
7. **Build the import sheet** from the mockup: a list of waiting files, one review for each, nothing written before **Commit**.
8. Check clean exports for private notes, alternatives, authors and deleted text. Test hostile files.

**Gate.** I5 to I7 and the clean-export part of I12 pass. Then run this by hand with Word: send a text with open points to three testers. One edits with tracking on, one with it off, one starts from an older version. DocGit reports each tester’s changes exactly, and no others. Every loss is announced.

## Phase 05: Points, taking in, merge

1. Build points, alternatives and decisions as files in the tree, for the four facets: text, presence, place and style.
2. Take in one or more sources. Points still open get the new alternatives. Decisions keep their words and are flagged when their source has moved.
3. Propose one alternative, several in order, or a new wording. Record the agreement or approval as a separate step, with a reason or condition. Park and reopen.
4. Merge a working branch block by block, with the [table of cases](../ARCHITECTURE.md#6-taking-in-merging-and-picking).
5. Show the origin of a clause, limited to the commits the text descends from, with other branches listed apart.
6. Build all this with a plain list of points as the only screen. The rules must be right before the views exist.

**Gate.** I8 to I11 pass on the three PRD scenarios and on random projects with six sources. A branch made from session 1 shows the positions of session 1. Two parties rewriting overlapping words lose nothing.

## Phase 06: Views, sessions and the room

1. Build one set of word groups for all views, with one selection.
2. Build **Changes** and **Columns**. In columns, settle a point in its row, choose and hide sources, and limit rows to open points or to what moved.
3. Build **Tracks**, the railway map of the [history](../PRD.md#tracks-the-history-as-a-railway-map), started early in phase 02 with its list for screen readers. Add folding for long histories. Build the **lens** on the writing page.
4. Compare over time: this session with the last one, and a source with its previous text.
5. Build the session panel and the commit sheet, with items that can be left out. Fill in a **suggested message** composed from the changes, in English or French, such as “Moved Article 2, edited 1 passage”. No model is involved. The person can edit it before committing.
6. Build the room screen as a separate window that receives published copies only. It never reads the working copy.
7. Write the bracketed DOCX and the column table as a landscape DOCX. Both create receipts, because both come back edited.

**Gate.** All views agree on the number, place and state of points for every fixture. I12 passes for the room window. Run the [reference scenario](../PRD.md#reference-scenario-a-negotiation-over-three-sessions) through three sessions, with a DOCX in place of the Assembly’s ODT until phase 09, with the withdrawn concession, the wrong starting version and the power cut. Run the [third scenario](../PRD.md#third-scenario-a-plan-assembled-from-five-contributions) with three contributions.

## Phase 07: Release the web prototype

1. Add the two bilingual sample projects with a reset, help for each Git word at first use, and the notice to use synthetic or public texts only.
2. Check the supported browsers, size limits, storage loss and recovery from a downloaded project. Confirm in the network log that no document data leaves the browser.
3. Run both scenarios in English and French with automated browser tests. The project owner selected this approach for the prototype in place of the moderated round.
4. Publish the supported formats and the known limits.

**Web prototype gate.** The [release tests](../../tests/release.spec.js) run a two-delegation session, reopen it with a point unresolved, assemble a plan from three contributions and verify the source of each passage. Check recovery in a fresh browser profile, request traffic during document handling and file limits. These checks do not measure preparation time or errors relative to another tool.

## Phase 08: The Mac app

1. Build one screen, the columns view, twice: in a web view on native glass, and in SwiftUI or AppKit over the same core. Compare look, typing, accessibility, memory and effort. Record D6.
2. Build the native window: Liquid Glass in the toolbar and sidebar only, menu bar, shortcuts, tabs, full screen, restored windows. Follow Reduce Transparency, Increase Contrast and Reduce Motion.
3. Open the room screen on the second display. Test plugging and unplugging it in mid-session.
4. Store projects as files. Handle a project in a synced folder, a second writer and a sync conflict. Open and save an ordinary DOCX or Markdown file without a project.
5. Watch a folder chosen by the user and offer to import what arrives.
6. Package for Apple silicon, signed ad hoc and not notarized. Write first-launch instructions in both languages and try them on a clean Mac.

**State.** Steps 1 to 6 are built. D6 has an [answer](../decisions/0002-mac-shell.md), and the trial of a native screen was removed before 0.1.0. What remains is [the list to try on a real Mac](../DESKTOP.md#to-try-on-a-real-mac). Two branches of one project side by side wait for Phase 10.

**Mac preview gate.** The phase 06 scenario runs offline, on a projector. A project from the web prototype opens with the same commits and hashes. The app meets the budgets measured in 00 or the budget is revised with a reason.

### Interface sweep

Asked for by the owner on 26 December 2026, after the first pictures of the desktop app: parts of the interface are cluttered and some texts confuse. Do it after the Mac trial and before Phase 09 adds comments.

1. List every text on screen. Remove, shorten or move to the guide what does not help with the next action. Start with the first-use banner, the explanations in **Points** and the hints in dialogs, in both languages.
2. In **Points**, show the clause and the choices first. Fold sources, filters and the author’s name away until needed.
3. Shorten the ⋯ menu, and group what is about the project apart from what is about the app.
4. Show the result to the owner before it lands.

Steps 1 to 3 are done and wait for the owner. Branches, projects and stations have a menu on the right mouse button. The sidebar and the page move together.

The first Mac trial also found that dialogs went under the toolbar, that the window could not be moved, and that **Import documents** and **From Word or Markdown** opened nothing. In the second trial, with alpha 2 on 26 December 2026, the owner confirmed that the window can be moved. The other fixes were not named.

An [inspector beside the text](../decisions/0003-inspector.md) now holds Points and the lens, in place of the Points dialog. **Compare** holds the columns, the changes and the session. It waits for a trial on a real Mac.

### Word copy with tracked changes

**Built** on 26 December 2026. **Export Word copy…** can show the changes since any earlier commit of the branch, as Word insertions and deletions under the name of the author of the exported commit. The dialog first lists what Word cannot track: moves, styles and formatting. Refusing every change gives the earlier text and accepting them gives the new one, checked in DocGit and in Writer. A copy that comes back is compared with the version that was sent, so its reviewer is not credited with our changes.

Not checked in Word itself. To settle with the owner: whether the changes of each source should be tracked under the name of that source.

### Asked for by the owner

On 26 December 2026, in this order until the owner says otherwise. The first three come before the rest of Phase 09.

1. **Built**, and replaced by the final text of the table in item 17. Write a compromise in its cell of **Compare → Columns**, and read a version in **Tracks**. The **Agent** tab of the right pane is built as [Phase 14](#phase-14-the-agent).
2. **A stronger editor**, which also decides what Word and Writer files can keep. Bring the [editing checklist](../PRD.md#essential-editing-in-v1) forward. Each part arrives with its reading and writing in DOCX, then ODT.
   - **Built:** fonts, size, colour, highlighting, superscript and subscript, code, alignment, indentation, spacing, page breaks, merged cells, tables without lines, and pictures. They are saved, compared and carried by Word copies in both directions.
   - **Built for 0.2.0:** several paragraphs and lists in a table cell, its colour, the lines of each side and the vertical place of its words, all capitals and small capitals, and a warning for each thing that an import cannot keep.
   - **Later, only named by the import for now:** lines and colours around paragraphs, tab stops, “keep with next”, live cross-references, named styles, columns and landscape sections.
   - Column widths round-trip through Word and Writer. Find and replace, a word count, a focus mode and a list of every command are **built**. So are pictures in table cells, headers and footers.
   - **Fonts**, built: the desktop apps offer every font installed on the computer. The browser offers the built-in one and what it can name. A Word copy keeps the font’s name. Pages and PDF measure the real font and put it inside the file, unless its licence flags forbid it. Where a font is missing, DocGit says so and shows a substitute.
   - For formal documents: headers, footers, page numbers, page format, margins, a table of contents, clause numbers such as 1.1, a) or i), and signature blocks are **built**, and kept in Word copies.
3. **PDF export** is **built**, moved up from Phase 12, in the browser and in the apps, with footnotes and page numbers. Browser printing and PDF tags for titles, lists, tables, notes and figures are built. Verify them with screen readers, and desktop printing. Page comparison is available in Tracks under Phase 12.
4. **A real guide**: **a first version is built**, with a tutorial of eleven animated lessons that ends in a sample. A worked negotiation is included. A short clip greets people who have no project. The guide has four parts: the clip, the tutorial, the shortcuts and a help to search. Extend them after user trials.
5. **Better settings**: name, language, appearance, storage and a list of shortcuts are **built**. They are in eight categories: General, Appearance, Documents, AI agent, Storage, Shortcuts, Updates and About. Page and text size for new documents are available. The usual text format and a version ID in filenames can be chosen for each format. Storage lists each project with its size and its actions. Appearance has zoom and reduced motion. The owner has not chosen the rest of the list yet.
6. **Zoom** and **two pages side by side** are **built**, on the same pages as the PDF.
7. A **GitHub** button beside Help and Settings is **built**.
8. **Compare without preparation** is **built**. The owner could not get a table out of a new project. **Compare → Table** now shows at once how the branches differ, and an empty view names the next step with its button. Item 17 replaces this table.
9. **A sweep of the whole interface** once this phase is done. **A first, short pass is built**: one line of tools beside the pane, and an empty **Points** or **Lens** that names the next step. To go on: simplify each screen, and walk the way from a new project to an exported document to make each step clear. **A second pass is built**, over every screen and dialog in both languages and at four widths. Wherever a person can be stuck, one short line says what to do and a button does it. Then everything goes to `main`.
10. **Builds on the owner’s Mac**: `sh mac/build.sh` checks the tools, says what is missing, then builds. **Written, not yet tried on a Mac.** GitHub’s runners are out of reach until early January 2027, so until then only the Linux app is built and tested, and changes to the Mac app stay unchecked.
11. **One line of tools**, with the others behind a button, and a **menu on the right mouse button** in the text: **built**. The browser’s own menu, with its spelling, comes with Shift.
12. **An agent for V1** is **built**, with Mistral Vibe, Codex and Antigravity. See [Phase 14](#phase-14-the-agent).
13. **The right pane** has an icon and a count on each tab, in one low row, with the name as a tooltip: **built**.
14. **Undo and redo reach every action**: **built**. Comments, page setup and project actions share one order with the typing. Masking a text for good is the one exception. Undoing a commit or a merge returns its words to the working copy, as the [PRD](../PRD.md#4-changes-and-saving-follow-git) says.
15. **Desktop updates** are **built**, with the key of the owner. An update from GitHub worked on a Mac on 27 December 2026. Windows and Linux were not tried, see [step 4](#4-desktop-updates).
16. **Make the export of the comparison easy to find**: **built** with item 17. There is one table, and its Word and PDF copies are behind one button above it, without points and without a commit.
    - A copy that comes back edited is read as an ordinary document. Only the older table made from points was recognised. The core still reads those.
    - Still to do: name the comparison in the File menu of the Mac, and watch someone who has never used DocGit get a comparison into Word and PDF, in English and in French.
17. **A comparison table like the four columns of the EU**: **built** for 0.2.0, asked for on 28 December 2026. It replaces **Compare → Table** only. Points, Changes and Session stay as they are.
    - Every article, heading and paragraph has a row. The columns are branches, commits or dropped files, in any order. The last one is the final text, committed on a new branch or on an existing one.
    - The code is in [`src/table.rs`](../../src/table.rs), [`web/board.ts`](../../web/board.ts) and [`web/drag.ts`](../../web/drag.ts). See the [architecture](../ARCHITECTURE.md#the-comparison-table).
    - Left out for now: a passage that a version moved keeps the place of the starting version in the final text, a returned table is not split into versions again, and another DocGit project cannot be a column.
    - Still to do: a trial by someone who prepares such tables, touch screens, and screen readers.
18. **Project context, and a default agent**: **built**, asked for on 28 December 2026. See [project context](../PROJECT_CONTEXT.md) and [the default agent](../AGENT_MODE.md#the-default-agent). The tabs of the right pane now float like the other bars. It is part of 0.2.0. To decide after real use: [embeddings](../PROJECT_CONTEXT.md#embeddings).

## Phase 09: Comments, suggestions and full exchange

1. Anchor comments to a caret, range, block, cell or change. Send uncertain cases to **Needs placement**. Version discussions with the branch and keep private notes apart. Local private notes have separate history. **Built**: Session offers a comment on every uncommitted change, including a deleted passage, a table and the page setup. A discussion of something deleted stands beside the text.
2. Add suggestions inside the text, with author and state. **Built** for words of one passage. DOCX and ODT export one or several non-overlapping suggestions with their authors.
3. Complete the [editing checklist](../PRD.md#essential-editing-in-v1).
4. Extend DOCX to the V1 table and add ODT with its own reader and writer (**built**). Exchange comments (**built** for both), and tracked insertions and deletions. Run the reference scenario again with its original ODT file.

**Gate.** The PRD duplicate-phrase test passes with splits, moves and deletions. A tracked document goes to Word and Writer and back in both languages, and no suggestion is counted twice.

## Phase 10: Larger negotiations

The [handover](../HANDOVER.md) records the first implementation and the remaining gate checks. Keep this phase open until the performance measurements pass on reference hardware.

1. Bring every view to six sources and 200 open points, on the large fixture.
2. Import a series of versions as history, with an order the user confirms.
3. Choose what goes into a commit, and take one change from another branch.
4. Add HTML reports for a session, for a comparison, and for the sources of a document, in either language, with no scripts and a warning about deleted text.
5. Export a project to a Git repository. Private notes are left out unless the user asks for them.
6. Clean up unused objects after the recovery period, and offer the permanent removal tested in phase 00, with a clear account of which commits change. **Built**: a text or a passage with all its wordings is masked in history and drafts, following the [removal model](../DEVELOPMENT.md#permanent-removal-experiment).

**Gate.** The six-source fixture stays within the [performance budgets](../PRD.md#proposed-performance-budgets). The exported repository passes `git fsck` and shows the same graph in `git log`. A removed text cannot be found in the project file or in backups made afterwards.

## Phase 11: Windows, Linux and portable projects

Plan automatic desktop updates through GitHub Releases for macOS, Windows and Linux. Check the selected release channel, show release notes and let the user defer. Verify the signed manifest and platform package before installation, save work before restarting and recover the previous version on failure. Test offline startup, invalid signatures and interrupted downloads.

**Started early.** One app serves both systems. A Debian package, a Windows zip and an installer are built on every push. The Linux app was run on a virtual display. The Windows app has not been tried by a person.

**State.** Two copies of one project can be [joined](../ARCHITECTURE.md#9-the-file-on-disk), on the web and in the apps. A project from each published release opens with the same commits, in the core and in Chromium. To do: turning on desktop updates, which need the key of the owner, moves between real Windows, Linux and Mac machines, removable disks, and step 4.

1. Package Windows and Linux with the same core and each platform’s conventions. Build all three systems in CI from 08 on, so surprises come early.
2. Move projects between systems in both directions. Test file names, locks, removable disks and missing assets. Open two conflicting copies of one project and join their histories.
3. Test backup, restore, upgrades from every earlier project version, and refusal of a newer one.
4. Test keyboard and screen reader use on each system, on AZERTY and QWERTY. Have a French speaker review every surface.

**Progress.** Browser and desktop filename suggestions handle Windows device names and long Unicode titles. Desktop recovery distinguishes missing names from lookup failures. The browser transfer test checks a reserved filename and verifies project integrity with native SQLite. Cross-platform qualification remains open.

**Review beta gate.** The three PRD scenarios pass in both languages on each platform, and the finished project opens on another with the same hashes.

## Phase 12: Pages

1. Add page settings and print, with lists, tables, footnotes and missing fonts.
2. Compare pages: thumbnails, paired pages, overlay. Label a layout change as such and offer no text decision for it.

**Progress.** Tracks offers paired thumbnails, highlighted pages and an adjustable overlay. Browser print uses named paper sizes. Chromium tests exercise margin reflow, a French wording edit and landscape Letter printing. Desktop print commands are wired. [Approved pages](../../fixtures/pages/README.md) with the fonts of DocGit, a missing font included, are compared with the layout and the PDF in the core and in Chromium, and with what Chromium would print. Native output checks remain open.

**Gate.** Changing margins shows reflow and no text change. Print and PDF match the approved fixtures with pinned fonts. If page comparison is the last item open, apply D4 and release without it.

## Phase 14: The agent

The owner moved this into V1 on 26 December 2026. The [agent mode](../AGENT_MODE.md) document describes what is built.

1. **Built:** a process host and a local tool server in the desktop crate, 37 tools and seven skills, the conversation in the right pane, consent, three levels of permission, a card for each change, history on this computer, and settings.
2. **Checked on Linux:** the stand-in agent in the browser tests, and the real programs of Vibe and Codex with a scripted model.
3. **Added on 27 December 2026:** [Claude Code from outside](../AGENT_MODE.md#claude-code-from-outside), and [a service with an API key](../AGENT_MODE.md#a-service-with-an-api-key), also on the web. Both were checked with scripted models only.
4. **Decided on 27 December 2026:** Albert API stays in the desktop apps. It refuses calls from web pages, and the web demo gets no relay, so that no keys or texts pass through a server of DocGit.
5. **To do:** [step 1](#1-the-agent-with-real-accounts) and [step 2](#2-the-mac-app) above.

**Gate.** With each agent that is offered, a person with a real account compares two branches, writes a compromise and commits it, in both languages, on each system. No change appears without the permission that was given, no process is left behind, and nothing private leaves.

## Phase 13: Qualify and release V1

1. **Integrity.** Run every round trip, merge and failure case. Zero lost commits, silent misplacements or undisclosed losses.
2. **Performance.** Measure the [PRD budgets](../PRD.md#proposed-performance-budgets) on release builds.
3. **Privacy.** Verify offline work, network silence, logs, clean exports and the room screen.
4. **People.** Run the [PRD usability checks](../PRD.md#how-success-will-be-measured) in both languages.
5. **Rehearsal.** Freeze a candidate, install it fresh, upgrade an old project, restore a backup. Prepare bilingual help, notes, checksums and known limits.
6. **Release.** Download the published files, run the three scenarios again, and withdraw the build if data loss or a privacy defect appears.

**Progress.** The [qualification record](../QUALIFICATION.md) maps all 35 requirements to checks and remaining evidence. It includes a rehearsal procedure and a bilingual tester notice. V1 is still blocked.

**V1 gate.** Every requirement in [PRD section 14](../PRD.md#14-requirements-by-release) has recorded evidence.

## V1 qualification milestones

Use these milestones to divide the remaining work in [Phase 13](#phase-13-qualify-and-release-v1). All are open. Record the build, platform, language, fixture, expected result and observed result in [Qualification](../QUALIFICATION.md). Link a regression test for each repair. A failed check stays open across builds until someone repeats it successfully.

| Milestone | Lead and prerequisites | Evidence to collect |
|---|---|---|
| Q1. Reproducible baseline | Engineering, current main | Run the [local checks](../HANDOVER.md#build-and-check) and archive tool versions and fixture hashes. Reopen both [alpha projects](../../fixtures/projects/README.md) and compare branch heads, working text and comments before and after a save. |
| Q2. Editing under load | Performance lead, Q1 | Measure the [standard and large fixtures](../PRD.md#proposed-performance-budgets) for 30 runs on each reference system. Report p95, peak and settled memory. Repeat 20 open and close cycles. Check accents while comparing, cancellation and switching branches. |
| Q3. Safe recovery | Desktop maintainers, Q1 | Interrupt autosave, import and upgrade separately. Disconnect a removable drive during save. Reopen the last intact copy, recover the original and verify every commit. Join two diverged synced copies and undo the join. |
| Q4. Independent exchange | Word and Writer testers, Q1 | Return a copy with a changed amount, moved clause, deleted row and overlapping suggestions. Check attribution and placement against an answer sheet. Compare printed output with the [approved pages](../../fixtures/pages/README.md). List every loss by application version. |
| Q5. Accessible review | Language and accessibility reviewers, Q1 | Run the same conflict from import through export with VoiceOver, NVDA and Orca in both languages. Log lost focus, inaccessible choices and untranslated labels. Repeat with zoom, high contrast and reduced motion. |
| Q6. Private session | Session chair, Q1 | Seed a private note, a deleted clause and an unsent proposal in River Marel. Inspect the projector through reconnect, branch changes and undo. Check each export against its disclosure prompt. Stop on any unexpected disclosure. |
| Q7. Agent trial | Owner, Q6 and real accounts | Run [the account trial](#1-the-agent-with-real-accounts) per provider. Refuse an edit, interrupt a turn, reopen offline and compare the project with its starting state. Record only outcomes and tool names. |
| Q8. Installer rehearsal | Release maintainer, Q3 and owner key | Verify four downloaded packages. Exercise the [signed update](../UPDATES.md) from alpha 3 to alpha 4, including a refused restart with two windows and a failed launch. Both projects must reopen intact. |
| Q9. Moderated negotiation | Research lead, Q4–Q6 | Run the three PRD scenarios and [score each language separately](../PRD.md#how-success-will-be-measured). Record time, missed edits, wrong agreements and whether recipients understood which comments would leave the project. Repeat failed tasks after fixes. |
| Q10. Candidate decision | Release maintainer, Q1–Q9 | Check all 35 evidence entries against the candidate. Repeat affected checks after any change. Freeze the exact revision, rehearse withdrawal and verify the published downloads before closing Phase 13. |

## Proposed feature milestones after V1

**Implemented early at the owner’s request** — F1 to F8 and F11. See [the review workflow](../WEB_PROTOTYPE.md#review-a-history) and [the handover](../HANDOVER.md#built-last) for the scope of the first versions. Qualification remains open. Search and minutes use commits, including commits before the current session. Reviewers choose between possible successors of a clause. Figure filters are reading aids and do not validate the figures.

The remaining items are proposals for prioritization after the trials. The numbers give a suggested order within each group. Start with the failed task that affects the most reviewers. A proposal can be dropped if the existing workflow passes the same exercise. Each row gives the related PRD requirements and a test for a first usable version.

### Find and explain changes

| Milestone | Features | Acceptance exercise |
|---|---|---|
| **F1.** Search across versions (R01, R06) | Search a branch or all reachable commits. Group identical wording, mark first and last occurrence and jump back to the original selection. | In a 500-commit project find a deleted amount, follow it across a rename and return without changing the working copy. After permanent removal, the result must disappear too. |
| **F2.** Follow a clause (R06, R09) | Pin a passage in Tracks, show wording before and after each change and flag splits or uncertain matches. | Move a clause twice, duplicate it and edit one copy. Show both possible successors until the reviewer chooses. |
| **F3.** Check figures (R07, R08) | Filter amounts, dates, percentages and units. Show surrounding words and the original spelling beside each match. | Compare French decimal commas, narrow spaces, a currency change and a deleted table row. Find every seeded value and distinguish formatting from changed quantities. |
| **F4.** Resume a review (R05, R10) | Save a local review position, filters and reviewed changes against a version pair. Show what became stale after another commit. | Review half of 200 changes, reopen offline and edit one reviewed passage. Require review of that passage again without losing unrelated progress. |

### Run a negotiation

| Milestone | Features | Acceptance exercise |
|---|---|---|
| **F5.** Prepare an agenda (R10, R11) | Group points by topic, order them for a meeting and carry parked items forward with reasons. | Reorder six points, close two and reopen the project. Preserve the remaining order and all six decisions or open states. |
| **F6.** Compare six positions (R08, R13) | Pin a reference column, save a column order and collapse identical positions with a count and source names. | Start with three identical offers. Change one in a branch and verify it separates with correct attribution in every view. |
| **F7.** Rehearse the room screen (R12) | Preview the exact public view locally, blank the projector with a shortcut and require explicit publication after reconnect. | Disconnect while editing a private compromise. Reconnect to a blank screen, publish once and verify only approved words appear. |
| **F8.** Prepare minutes (R03, R11, R20) | Select two session boundaries and preview decisions, conditions, reopened points and unresolved items by topic. | Agree, reopen and defer the same point. Show its sequence and final status, with private notes excluded from the exported minutes. |

### Exchange documents with confidence

| Milestone | Features | Acceptance exercise |
|---|---|---|
| F9. Inspect returned files (R18, R19, R31) | Show evidence for each possible starting version, preview differences between candidates and queue uncertain passages for placement. | Return a file with stripped metadata and two plausible ancestors. Keep both choices available and leave history untouched on cancel. |
| F10. Assemble contributions (R32–R34) | Preview repeated headings and duplicate contributions, reorder additions at a shared anchor and save an unfinished placement locally. | Resume the five-contribution scenario after closing halfway. Preserve source files, chosen order and the destination of every accepted passage. |
| **F11.** Check before sending (R17–R21) | Remember local export preferences by format. Preview omitted features, unresolved suggestions, version and comment inclusion together. | Alternate a commented Word draft and clean Markdown copy. Reopen both outputs and match them to the previews. Require explicit consent for each lossy export. |
| F12. Improve accessible output (R22–R24) | Add PDF document language, tagged links and a review of missing picture descriptions. | Read a bilingual agreement aloud, follow links by keyboard and check figure descriptions and table reading order against the source. |
| F13. Extend page fidelity (R18, R19, R22) | Prototype pictures in footnotes, tables in headers and landscape column output in Writer. Qualify each feature separately. | Round-trip a multi-page fixture in both office suites and compare with PDF. Keep the existing warning for each case that still loses content. |

### Recover and maintain local projects

| Milestone | Features | Acceptance exercise |
|---|---|---|
| F14. Inspect backups (R02, R04, R27) | List local recovery copies with their age and branch heads. Verify a selected copy and restore beside the current file. | Truncate the newest backup. Explain the failure, restore the previous one and verify that neither original file changed. |
| F15. Explain disk use (R27, R30, R35) | Break down space used by embedded originals, reachable history and unused objects. Show which external backups and Git exports remain outside permanent removal. | Use a project with a shared picture and two branches. Count shared bytes once and compare estimated savings with a compacted copy. |
| F16. Inspect agent actions (R04, R29) | Show the version a proposal was prepared against, a local list of affected passages and a way to discard pending proposals together. | Edit the same passage during a turn. Require fresh review before applying the stale proposal. Refusal leaves document history unchanged. |

For any selected milestone, add an English and French keyboard path, a synthetic fixture and a failure case before implementation. Compare desktop and browser results for shared features. For changes to stored data, rehearse upgrade and recovery with the oldest supported fixture. Keep private review state out of shared copies, exports and the room.

## Risks to watch

Review at every gate. Each row names the result that triggers the fallback.

| Risk | Phase | Trigger | Fallback |
|---|---|---|---|
| Blocks are matched wrongly on real texts | 00, 04 | A wrong match that was not flagged | Ask the user more often before building more views |
| A returned file is misread | 00, 04 | One change credited to a source that did not make it | Stop. Limit import to files with a known export |
| Open points become fragile over many commits | 05 | One alternative lost or attached to the wrong clause | Stop until the cause has a test |
| The core is too heavy for the browser | 00 | A commit on the large fixture takes over 500 ms | Lower the size limit of the web version |
| Git words put people off | 00, 02 | Two of five cannot say what a commit is after using it | Change the words shown, keep the model (D2) |
| Browser storage is cleared | 02, 07 | A tester loses a project | Make **Download project** part of every commit, or bring the Mac app forward |
| Something private reaches the room screen | 06, 08 | One case | Stop the release |
| An agreement changes or appears without a person recording it | 05, 06 | One case | Stop the release |
| DOCX loses content people notice | 00, 04 | An unexplained loss after two approaches | Keep the original package and change only the edited parts. Narrow the subset |
| Typing lags | 00, 03 | Over 50 ms at the 95th percentile, or a lost accent | Render only visible sections |
| The interface breaks with many parties | 00, 10 | People lose their place with six sources | Show four at a time, starting with those that differ on the point |
| Glass hurts reading | 08 | Contrast fails in any system setting | More opaque controls |
| Page layout consumes the schedule | 12 | Fixtures still disagree when 11 is done | Accept D4 |
| People prefer the tool they have | 07 | No fewer missed changes and no time saved | Pause and revisit the product |

## Working rules

Split each phase into reviewable tasks. Name the PRD requirement, the fixture and the expected result in each. Keep tests with the behavior they protect. Close a phase only after its gate is shown on a recorded build.

| PRD requirements | Phases |
|---|---|
| R01, R02, R04 history, storage and recovery | 02, 08, 11 |
| R03, R11, R12 merge, sessions and room | 05, 06, 08 |
| R05, R06 partial commits and origin | 05, 06, 10 |
| R07–R10 comparison | 06 |
| R13 six sources | 10 |
| R14, R16, R21 editing, comments, suggestions | 03, 09 |
| R15 ordinary files | 08 |
| R17–R20 exchange and exports | 04, 06, 09 |
| R22 pages | 12 |
| R23, R24 languages and accessibility | 01, then every phase |
| R25, R26 platforms | 08, 11 |
| R27 portable projects | 02, 08, 11 |
| R28, R29 performance and safety | 00, 04, 13 |
| R30 permanent removal | 00, 10 |
| R31, R32 import of returned copies and contributions | 04, 08, 09 |
| R33 version series | 10 |
| R34 several additions kept | 05 |
| R35 export to Git | 02, 10 |

**After V1.** Live collaboration, hosted projects, exchange with remote Git repositories and more formats stay outside this plan. Decide on them from what people run into. So do local models and a [summary linked to each change](../PRD.md#11-optional-ai) without an agent.
