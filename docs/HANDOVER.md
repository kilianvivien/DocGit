# Handover

## Work towards 0.3.0

**To go on with the work, read the [session handover](SESSION_HANDOVER.md) first.** It says what comes next, what waits for the owner and what was tested last.

The work is on `main` since 1 January 2027, merged as `79cc188` from `feature/0.3.0`, which started at `a70d4a0`. It was published as 0.3.0 the same day. What the [plan](IMPLEMENTATION_PLAN.md) asked for and was not done is in the [session handover](SESSION_HANDOVER.md#where-030-stands).

### Marked Word objects

After `8ec6d5a`, [M3](IMPLEMENTATION_PLAN.md) gained marked Word objects. The owner decided that 0.2 need not read 0.3 projects. The new `object` kind is the first block that 0.2 cannot read.

- [The reader](../src/formats/docx.rs) gives each top-level equation, text box, drawing or embedded object a block. Search, comparison and the lines of a returned file see the readable words. [The editor](../web/editor.ts) lets you select the block, drag it, move it with Alt and an arrow, or delete it. Replace All skips it.
- [The object filter](../src/formats/objects.rs) and [drawing filter](../src/formats/reuse/drawing.rs) rebuild a limited set of Office Math and Word shapes. They store the XML under its blob ID and check it again on export. Word copies give shapes fresh drawing IDs. The writer can put a whole paragraph back together when all its blocks are unchanged, together and free of new comments and revisions.
- **Limits.** Unsupported structures keep only readable words or a placeholder. No embedded file or linked data goes into a copy. Old VML text boxes keep simple text only. Objects in cells and notes can contribute text but have no separate block. Other formats get the words. Check the [format notes](DEVELOPMENT.md#word-documents). The shared fixtures are [en-objects.docx](../fixtures/documents/en-objects.docx) and [en-pictures.docx](../fixtures/documents/en-pictures.docx).
- **Checks on Linux.** 81 Rust tests passed across `documents`, `pictures`, `removal`, `tracked`, `word` and `writer`. TypeScript, Rust formatting and fixture regeneration passed. Chromium with the development WebAssembly core covered import parity, the bilingual export preview, picture positions and finding, moving, deleting and restoring a marked object.
- **Next.** Check actual Word files against the six M3 promises, especially alternate representations of shapes, equations with properties, wrapping and accepting or rejecting tracked moves. Extend the filters only with examples and tests. The full release build, separate reader, Mac app and Microsoft Word checks remain open.

### Two versions of the same work

On 31 December 2026 a session given the branch `claude/wizardly-bohr-awq6tt` built parts of 0.3.0 again, from main, without looking at `feature/0.3.0`. The versions here were kept. Taken over from there: the correction to saving, the backups of other files of a project, the language of paragraphs in a PDF, and tests of backups on the page ([`backups.spec.js`](../tests/backups.spec.js)). **Do not merge that branch.** Its approval cards ask again only when the passage in question changed, whereas here any change asks again. The stricter rule was kept.

### State by theme

- **Measurement.** The compatibility suite includes projects from the published 0.1.0 and 0.2.1 tags. See [qualification](QUALIFICATION.md#030-checks-in-progress) for commands, source file limits and remaining Word and Mac checks.
- **Protection.** See [desktop backups](DESKTOP.md#automatic-backups-in-030) and [approval checks](AGENT_MODE.md#pending-approvals). A save, a commit with its backup, a restore, an ordinary file and an upgrade are [stopped at each write](DEVELOPMENT.md#interruptions), and repeated on a full disk and on a drive that goes away. This found one fault, now corrected: on a full disk, an upgrade left a part of its copy under the name of a whole one. A hidden `.docgit-…` file that a stopped program leaves is removed after a day, when DocGit starts or opens a project in that folder. Loss of power was not tried. The backup catalogue uses library IDs, and also keeps the first version of each project. Masking therefore names the backups of the file that a project was restored or imported from. Backups made before this was recorded have only the ID.
- **Saving could stop without a word**, in every version up to 0.2.1. A letter typed and deleted again within 0.8 s was enough. The page then kept showing “Saving…” and later words were not saved until it was reloaded. `flush` in [`projects.ts`](../web/projects.ts) is corrected, with a test in [`projects.spec.js`](../tests/projects.spec.js). The owner decided on 31 December 2026 that this goes out with 0.3.0, without a 0.2.2.
- **Interchange.** Footnote links have their own Word relationships and work in Writer. Every Word copy of a project that began with a DOCX now starts from [that file](ARCHITECTURE.md#10-document-formats): clean, with comments, with tracked changes, with suggestions, and an ordinary file saved in place. Untouched passages keep their XML. Styles, numbering, theme, headers and sections come along. An edited passage keeps its paragraph properties, and a table can change one cell. The export dialog says what is kept and what the copy lacks. LibreOffice drew five difficult fictional files and their clean copies without one different pixel. **Microsoft Word has not opened any of these copies.** Untouched passages keep their live references while the place they lead to is in the copy, under new bookmark names. A copy can also take the look of another Word file, chosen in the export dialog, without any of its text. 47 test files of three public Python packages all worked as such a file, in memory and outside Git. Passages with unsupported layouts or automatic dates and headers with pictures can still be rebuilt. The review of a returned file lists the formatting, footnotes, table sizes and page setup that changed in it and are not taken in, for Word, Writer and Markdown. A match that DocGit made can be corrected there, and put back. Column widths and fonts without a name are not listed. Marked objects now use a new block kind. See [marked Word objects](#marked-word-objects).
- **Words on the screen.** The explanations, errors and help were rewritten in shorter, plainer sentences, in both languages. No person outside the project has read them yet. The notice about the web prototype is said once, in small type, on the welcome page of the browser. No dialog repeats it, and the desktop apps never show it, which a test checks. The advice to use fictional or public texts stays in the documentation.
- **Performance.** The browser build compiles the core for size: 1.95 MB compressed with the Word work, against 2.17 MB before it. The two Chromium benchmarks showed no difference beyond noise. Linking the whole program at once saved 1% for a build of three minutes, so it was dropped. The page starts with 179 KB compressed instead of 289: `app.js` and `chunk.js`. The agent, comparison table, side pane, sources, page view, history explorer, guide, export checks and updates are in `later.js` (110 KB), fetched once the page is on screen or as soon as something needs it. See [`load.ts`](../web/load.ts) and [`later.ts`](../web/later.ts). If it cannot be fetched, or belongs to another build, the text stays editable and the next click tries again. Both desktop apps list these files, and the build stops when there is a new one. The Mac app was built with them on 1 January 2027 and passed its own checks. Project strings and browser update checks now live in separate modules. The reader of other files stays, by decision of the owner. Mac performance work remains open.
- **Agent.** See the [review tools](AGENT_MODE.md#review-tools-in-030). Drafts group substitutions, insertions, moves, deletions, styles, formatting and table edits. Comparison proposals use the table’s own undo history. A review of a received file that was closed halfway [goes on when the same file is chosen again](DEVELOPMENT.md#unfinished-reviews-of-received-files). It was tried with five fictional contributions. Check all four real providers in English and French before removing experimental labels.
- **Polish and release.** Regular PDF exports offer a document language. Project preflight lists pictures without descriptions by number. The links of a PDF are tagged with their words, one area for each line, and `pdfinfo -struct-text` reads them. A paragraph in the other language of DocGit says its own language. Cells and notes also identify language changes. VoiceOver, full bilingual review, release qualification, signing and publication remain open.

### Resume the work on 0.3.0

Fetch and start from `main`. On Linux use Node 22 or 24, Chromium and Rust 1.92.0. One workspace had Cargo under `/workspace`: the first two lines are only for that case.

```bash
export PATH="/workspace/.cargo/bin:$PATH"
export CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
cargo test --locked -p docgit-core --test documents --test pages --test tracked --test versions
cargo test --locked -p docgit-desktop --test desk
# Linux with strace: faults at each write.
cargo test --locked -p docgit-core --lib -- --ignored
cargo test --locked -p docgit-desktop --test interrupted -- --ignored
npm run build
npx playwright test tests/agent.spec.js tests/settings.spec.js tests/join.spec.js --workers=1
node bench/measure.js
```

Run the benchmarks without competing builds. The cloud disk has only about 8 GB. Avoid simultaneous full debug and release builds. The [qualification notes](QUALIFICATION.md#030-checks-in-progress) describe the separate private Word check. Keep specimens outside Git and avoid logging paths, text or extracted XML.

Evidence collected during implementation on Linux follows. These checks cover intermediate builds. Repeat them on the final commit.

- The 10 core unit tests, 11 tracked exchange tests and release compatibility test passed with the changes in `37a2f1f` and `5109a99`. Three private DOCX files passed the imported-line check. Recheck the new single-edit and rejection cases.
- All 22 desktop host integration tests passed with the backup changes in `062b6ac`. The Storage restore and disable controls passed in Chromium using a prebuilt desktop bridge.
- Scripted Chromium tests passed for immediate and late approvals, grouping and undo, a 20-edit resumed conversation, a briefing with one invalid quote and an approved comparison cell. The approval check in `77d9d29` omits recomputed diffs so autosave of identical words does not trigger a third question.
- With live references and the look of another file: Clippy, the Rust tests, the four interruption tests, the script tests, all 217 Chromium tests in one run, formatting and the web build passed on Linux with Node 22. LibreOffice opened both kinds of copy and brought a kept reference up to date after its heading was edited. Microsoft Word opened none of them, and the Mac app was not built.
- Later on 31 December 2026, with the review of returned files, the sweep of hidden files and the new wording: Clippy, the Rust tests, the four interruption tests of the desktop host, the script tests, 216 Chromium tests, formatting and the web build passed on Linux with Node 22. The 216 did not pass in one run: 215 did, and the last one passed after its expected words were corrected.
- On 31 December 2026, at `1bc8fc2`, the whole workspace passed on Linux with Node 22 rather than 24: Clippy, the Rust tests, the five interruption tests, 211 Chromium tests, formatting and the web build. The page at the start is 180 KB compressed, down from 289 KB. Typing in 150,000 words took 93 to 104 ms at the 95th percentile on this shared machine, over the 50 ms target, so measure it on the reference Mac. The Mac app was not built with the new page files. No release or version bump was attempted.

## Start here

**[Version 0.3.0](https://github.com/kilianvivien/DocGit/releases/tag/v0.3.0) is published for the Mac, Linux and Windows since 1 January 2027**, from `f409731`. See its [notes](releases/v0.3.0.md). Its update is signed for the three systems. It was not tried through the app, and nobody has used the Windows app yet.

**[Version 0.2.1](https://github.com/kilianvivien/DocGit/releases/tag/v0.2.1) was published for the Mac on 30 December 2026**, from `a65a42c`. See its [notes](releases/v0.2.1.md). Its update is signed for the Mac. It was not tried through the app.

**[Version 0.2.0](https://github.com/kilianvivien/DocGit/releases/tag/v0.2.0) is published for the Mac and Linux since 28 December 2026**, from `39dc414`. See its [notes](releases/v0.2.0.md). The Linux package came later that day, and the signed description of the update lists both systems. An update from 0.1.0 to 0.2.0 through the app was not tried on either. The [Mac release handover](MAC_RELEASE_HANDOVER.md) has the steps for the next version and what was not tried. See the [session handover](SESSION_HANDOVER.md) for the latest changes and checks.

Follow the [repository instructions](../AGENTS.md) to fetch and verify main before starting a new task. [Phase 13](archive/PLAN_TO_0.2.md#phase-13-qualify-and-release-v1) qualification started on top of `d494583`, which combines the Phase 11 join and compatibility work with page comparison. Earlier gates remain open. The latest published desktop build at the start of this work was [alpha 2](https://github.com/kilianvivien/DocGit/releases/tag/v0.1.0-alpha.2).

See the [qualification record](QUALIFICATION.md) for all 35 requirements, the three scenario checks, remaining evidence and a bilingual tester notice. No candidate is frozen. Verify four downloaded packages with `npm run verify:release -- DIRECTORY` using a trusted checksum manifest. All four published alpha 2 packages matched their checksums. Neither the installers nor the apps were run.

**The code planned for V1 is written, apart from [what is listed below](#left-out-of-v1-or-waiting).** What remains is mostly checking on machines, in applications and with people that a cloud machine does not have. The last Linux run passed 203 Rust tests, 139 Chromium tests, Clippy, the web build, the release verifier and the removal model. See [measurements](QUALIFICATION.md#performance-observations).

**The GitHub workflows are turned off.** The owner asked for it on 26 December 2026. GitHub was not starting their jobs for this account, and marked every one as failed after two seconds. The red marks on earlier commits say nothing about the code. Checks, Desktop and Release are disabled in the Actions settings of the repository, and their files are unchanged. Until they are back, run the [checks](#build-and-check) by hand. To turn them on again, use **Enable workflow** on the page of each one, or:

```bash
for name in checks desktop release; do gh api -X PUT "repos/kilianvivien/DocGit/actions/workflows/$name.yml/enable"; done
```

**What to do next.** Version 0.3.0 is out. First try its update on a Mac and its packages on Windows and Linux, then close what its plan left open. The [plan](IMPLEMENTATION_PLAN.md) puts polish, lightness, speed, reliability and Microsoft Word first, with four improvements of the agent. [Where it stands](SESSION_HANDOVER.md#where-030-stands) lists what is left, which mostly needs a Mac, Microsoft Word, real agent accounts and people.

The [plan up to 0.2](archive/PLAN_TO_0.2.md) is archived. It has the [V1 qualification milestones](archive/PLAN_TO_0.2.md#v1-qualification-milestones), which wait until after 0.3.0, and the [proposed features after V1](archive/PLAN_TO_0.2.md#proposed-feature-milestones-after-v1). Record results in the qualification record before closing any gate.

## Built last

- **The size of the windows on the Mac**, for 0.2.1. The last frame is kept as `frame` in the preferences of the app, also without a project, and a new window takes it: `open` and `placed` in [`App.swift`](../mac/Sources/App.swift). Full screen does not replace it. The self-test covers it. Dragging an edge by hand, tabs and a second display were not tried.
- **Table cells and capitals.** A cell is still one text for the core. Where a paragraph starts in it, the break carries a mark `para:` with its list and its alignment, and `item` on the cell is the list of its first paragraph. `fill`, `stand` and `edges` are its colour, the place of its words and the sides with a line. In the editor a cell has real lines (`line` in [`editor.ts`](../web/editor.ts)), and `holds`, `offsetIn` and `said` translate between the two. `caps` and `smallcaps` are marks: the letters stay as typed. [`tests/cells.rs`](../tests/cells.rs) covers Word, Writer, the pages and tracked copies. LibreOffice read both files and returned the Writer one with nothing added but the widths of its columns, on 28 December 2026. **Microsoft Word did not open them.**
- **Every loss of an import is named.** The readers put a kind in `found`, and the page has its sentence in `copy.found` of [`projects.ts`](../web/projects.ts). [`warnings.test.js`](../scripts/warnings.test.js) fails when a kind has no sentence in one of the languages.
- **[Project context](PROJECT_CONTEXT.md)**: documents beside the text, kept as Markdown in the project file. The core is [`src/context.rs`](../src/context.rs), the window [`sources.ts`](../web/sources.ts), the request to Apple’s model `digest` in [`model.ts`](../web/model.ts). It is part of 0.2.0.
- **[A default agent](AGENT_MODE.md#the-default-agent)** that starts with the pane, and a menu to switch: `arrive` and `choices` in [`pane.ts`](../web/agent/pane.ts).
- **The tabs of the right pane** float as glass above what scrolls. The line beside the pane belongs to `#paneEdge` and fades towards the toolbar.
- **The comparison table of 0.2.0**, after the four columns of the EU. The core is [`src/table.rs`](../src/table.rs), the page [`board.ts`](../web/board.ts) and [`drag.ts`](../web/drag.ts). `boardFor` in [`projects.ts`](../web/projects.ts) connects it to the project. The arrangement and the choices not committed are in the project file, see the [architecture](ARCHITECTURE.md#the-comparison-table). The agent can open the table, but cannot read or change its arrangement. The older table, made from points, is gone from the page. The core still reads its returned Word copies.
- **A service with an API key** as an agent, such as Albert API: [`service.ts`](../web/agent/service.ts), [`api.ts`](../web/agent/api.ts), [`setup.ts`](../web/agent/setup.ts) and [`service.rs`](../desktop/src/service.rs). `Talk` in [`chat.ts`](../web/agent/chat.ts) holds what it shares with the other agents. **The owner tried Albert API with a real key on 27 December 2026.** The [stand-in](../tests/service.js) plays the service. See [agent mode](AGENT_MODE.md#a-service-with-an-api-key).
- **Claude Code from outside**, over MCP, in [`link.ts`](../web/agent/link.ts). See [agent mode](AGENT_MODE.md#claude-code-from-outside).
- **Import of other kinds of files** through [`anydoc`](https://github.com/firecrawl/anydoc) 0.2.5, in a crate of its own, [`reader/`](../reader). The browser loads it only for such a file. [`src/formats/other.rs`](../src/formats/other.rs) checks its answer like any other input. The version is fixed: the package is young, so compare the [samples](../fixtures/kinds) before updating it. **The owner decided on 31 December 2026 to keep it**, as the layer that lets DocGit open almost any file.
- **Correct, rephrase and define** from the right-click menu: [`model.ts`](../web/model.ts) and [`Model.swift`](../mac/Sources/Model.swift).- **A menu in the menu bar of the Mac**, [`Tray.swift`](../mac/Sources/Tray.swift).
- **F4 to F7**: progress of a review in [`review.ts`](../web/review.ts), agenda and identical positions in [`points.ts`](../web/points.ts), and a room that returns blank. What they remember is in [`local.ts`](../web/local.ts), on this device only.

- **Settings → Storage** lists each project with its size. Sizes are read when the category opens, without closing the project on the page. See [storage.ts](../web/storage.ts) and `listStored` in [projects.ts](../web/projects.ts). In the desktop apps, moving a file to the Trash and removing it from the list are separate actions, and the second saves the last words first.
- **Settings → Appearance** has zoom and **Reduce motion**, in [motion.ts](../web/motion.ts). The setting of the system always wins. **Settings → Documents** has the usual text format and a version ID in filenames for each format.
- **Movement** is in [motion.ts](../web/motion.ts): the mark of a chosen button that travels (`::before` in the style sheet), what arrives, and the ring after a commit. Tracks draws its lines in `travel`, in [tracks.ts](../web/tracks.ts), and leaves the map alone when nothing in it changed. A new movement asks `still()` first, or belongs to the style sheet, where one rule stops everything. Folded parts animate only in browsers with `interpolate-size`. Elsewhere they open at once.
- **The introduction is a clip** of 16 seconds, in [clip.ts](../web/clip.ts). Every frame follows from the time alone, so it can stop anywhere, and it shows still frames without motion. The first screen and the guide each have their own. The guide has its own window with four parts: the clip, a tutorial of eleven lessons, the shortcuts and the help. The words of the lessons are in [lessons.ts](../web/lessons.ts) and their moving pictures in [scenes.ts](../web/scenes.ts). A scene plays once and stays on its last frame.
- **Tracks → Explore…** now covers F1, F2 and F8 in [explore.ts](../web/explore.ts). The shared `snapshot` request reads one commit at a time. Search follows all parents. Clause history and minutes use the first parent, with explicit choices for ambiguous successors. Minutes are plain text. Review conditions before sharing.
- **Check figures** (F3) filters Tracks comparisons in [figures.ts](../web/figures.ts). Parsing uses common English and French forms. Ambiguous numbers still need human review.
- **Export checks** (F11) use [checks.ts](../web/checks.ts) and [preflight.ts](../web/preflight.ts) for committed document copies. Only filename preferences and the last text format persist. See [the bilingual guide](WEB_PROTOTYPE.md#review-a-history).

- **Desktop updates** are built, and the public key of the owner is in the app since 27 December 2026. The key itself stays on the owner’s computer. [Desktop updates](UPDATES.md) says how it works, how to make the key and what is not checked. **A real update from GitHub worked on a Mac. None was tried on Windows or Linux.**
- **About**, an eighth category of the settings, with a short sheet of licences and acknowledgements. `LICENSES.txt` used to leave out the Rust packages. It now has everything that is inside. Run `npm run licences` after a dependency changes. A test fails otherwise.
- **View → Agent** (⌥⌘A) in the Mac app opens and closes the agent. The page’s side is tested.
- **Pictures** stand in table cells, headers and footers too, up to 20 in a cell and one in each place of a header or footer. They go to PDF, Word and Writer and come back. A picture that floated in a header goes to its side, and the import says so.
- **Filters in Tracks** for spaces alone, for passages with comments and for the person who edited. The person comes from the commits between the two versions. In a merge, only what is in none of the joined versions counts for the one who merged. A change whose author is not known is never hidden by a name.
- **The commit message** is composed from the changes, such as “Moved Article 2, edited 1 passage in Article 1”, in [`web/message.ts`](../web/message.ts). It is in the language of the text, or of the interface when the text is too short to tell.
- **[Reference pages](../fixtures/pages/README.md)** for print and PDF. They showed two faults that are now corrected. **Print and Compare pages dropped the space after each word and stretched its letters.** A table that went on to the next page was not closed by a line. The owner approved the six pages on 26 December 2026.
- **The agent on 30,000 words**, with the stand-in. Searches, changes, comments and points used to stop at the first 30,000 characters without a way to go on. They now give the rest in parts, as reading did.
- **The [agent](AGENT_MODE.md)**, moved into V1 by the owner. Mistral Vibe, Codex or Antigravity works in the open project through 37 tools, in the desktop apps. The real programs of Vibe and Codex completed a conversation on Linux with a scripted model. **No real account and no real model was used, and Antigravity was never run.**
- **The right pane** has an icon and a count on each tab. The name is a tooltip and is read by screen readers.
- **Settings** are in eight categories.
- **Undo and redo** reach comments, the page setup and the actions of the project, in the order they were done, from the keyboard and from the arrows. The keyboard stays in this session and on this branch. The arrows go further.

- **The first screen** plays the introduction to people who have no project. From there people start from a document, write, open a project or **compare two files**: the earlier one starts a project and the later one is a column beside it in the comparison table.
- **Tools.** Find and replace, a word count, and a list of every command (Ctrl or ⌘ + Shift + P, or F1) in [`web/commands.ts`](../web/commands.ts). **Focus mode** shows the page alone. Its tools come with the mouse or a selection and leave when somebody types, in [`web/calm.ts`](../web/calm.ts). The pane can visit there, for comments or the agent. **Shortcuts** are listed once, in [`web/shortcuts.ts`](../web/shortcuts.ts), for the page, the menus, the settings and the guide. The editor and the table keep their own keys, so a change there needs a change in the list. The keys of the Mac menu bar were not pressed in the app. A note appears when something takes more than 0.4 s.
- **Files.** Writer files keep what Word files keep. Plain text and Markdown can be exported, and the dialog lists what they leave out. A text whose words were all given one size or font used to be refused by both exports. It is not any more.
- **Reviews in Tracks.** The changes between two versions can be listed by kind, with the number hidden and one button to show all. **New branch from this review** starts a branch at the first version with the chosen changes, in one step to undo. Moves, new passages and tables are kept or left out together.
- **PDF tags** name titles, lists, tables, notes and figures, and leave out repeated headers. [`src/formats/tags.rs`](../src/formats/tags.rs) writes them. There is no language entry unless the export names one, and each link has an element of its own, inside its paragraph, note or contents line. The approved PDF of the ferry document was written again for this. The pictures of its pages did not change by one pixel.
- **HTML reports** name versions and titles, say whether the comments are in them, and can include them.
- **Permanent removal** masks a passage with every wording it had. An [upgrade](ARCHITECTURE.md) of the storage first leaves a copy beside the project.
- **A sweep of the interface** in both languages, at 390, 640, 900 and 1,280 pixels, light and dark.
- **Dependencies.** `cargo audit` listed six advisories, all in `zip` 2.6 and about unpacking archives. DocGit now writes archives [as it reads them](../src/formats/zip.rs), with its own code, and `zip` 9 only checks the result in the tests. In the app it cannot be used: it needs a source of random numbers that stops the browser version from starting. On 27 December 2026 the last two faults went away. `glib` 0.22 replaces 0.18, which had an unsound iterator in the Linux app, with GTK 0.19, `wry` 0.58, `tao` 0.38, `rfd` 0.18 and Rust 1.92. `curve25519-dalek` 5.1, below the check of update signatures, replaces a version that could calculate wrongly on some processors when built with a nightly Rust, which DocGit never was. Two notices remain with no fix available to us: `ttf-parser`, and `chrono` in the import of PDF, are unmaintained. `npm audit` finds nothing.

## Left out of V1, or waiting

- Pictures in footnotes, and tables in headers. An import says when it leaves one out.
- The comparison table is exported to Word and PDF. Writer output remains open.
- A comparison table that comes back edited is read as an ordinary document. In the final text, a passage that a version moved keeps the place of the starting version.

## Phase 11 and Phase 12

- Browser and desktop exports now suggest names that avoid Windows device names and leave room for extensions on disks with byte limits. The project title stays intact. Desktop recovery stops on filename lookup errors and leaves a failed copy attempt alone. Check the destination for incomplete files after disk errors.
- In Tracks, select two versions under Changes and choose **Compare pages**. The [page viewer](../web/pages.ts) pairs pages by number at the same scale. Orange and blue mark differing drawing items, including text moved by reflow. A new page can shift all following pairs. The overlay has a keyboard-adjustable opacity slider. Page setup changes alone offer no text decision.
- Browser print requests the document’s paper and orientation. Chromium printed a landscape Letter fixture with the expected dimensions and page count. The Linux workspace tests, Clippy, web build and nine focused Chromium cases passed, including a French wording change, a margin-only commit and a project transfer through native SQLite.
- Neither gate is closed. Test actual systems, removable media, assistive technology and keyboard layouts. Desktop printing now uses the page view through the system print dialog, with a WKWebView print operation on macOS. Verify native output on each platform. Signed desktop updates remain open.

## Phase 09

- The editor supports fonts, colours, spacing, numbered clauses, contents, signature blocks, tables, pictures, headers, footers, page numbers and side-by-side pages. Unequal column widths pass through DOCX. New documents can have default paper and text sizes. An optional setting adds a short version ID to exported filenames.
- The guide includes a worked negotiation. Browser printing uses the page view. The PDF has tags for titles, lists, tables, notes and figures. Check them with screen readers. Native print verification, richer export preferences and another usability pass remain on [the owner’s list](archive/PLAN_TO_0.2.md#asked-for-by-the-owner).
- Public comments and suggestions follow the text through commits and merges. Uncertain anchors need placement. Session offers a comment on every uncommitted change, a deleted passage included. Private notes have separate history in local storage on this device. They stay out of copies, Git and the room. Clearing site data loses these notes.
- Export one or all eligible suggestions as tracked changes in DOCX or ODT. Overlaps require separate exports. Tests cover several suggestions, edited returns and unchanged ones in both languages.
- [ODT](../src/formats/odt/mod.rs) keeps what DOCX keeps, tracked changes and comments included. LibreOffice opened and saved the samples and DocGit read them again. See [Development](DEVELOPMENT.md).

## Phase 10

- Review and reorder files before importing them as successive commits. Use partial commits to choose what to keep, or take an individual change from Compare. The six-source test with 200 open points passed in the core and in Chromium across all views. Run the [browser check](DEVELOPMENT.md#six-source-negotiation) after building. Exercise every view on the large fixture and measure the [performance budgets](PRD.md#proposed-performance-budgets) on reference hardware.
- [HTML reports](../src/report.rs) cover committed session points, a comparison and the last first-parent change to each passage. Reports can disclose deleted text. [Git export](../src/store/git.rs) creates a zipped bare SHA-256 repository with reachable branch and tag history, including any committed originals. Private notes are always excluded. The store test checks the graph with Git and runs `git fsck --strict`.
- [Cleanup](../src/store/maintenance.rs) counts at least 90 days from first observing an unused object. Exact masking previews occurrences in history and working copies. Pictures and unused objects that hold the text are named and removed with it. Embedded originals require separate consent to remove all of them. A stale preview or failed rewrite leaves history intact. Rebuilding the SQLite file happens after commit and can fail independently. The [removal model](DEVELOPMENT.md#permanent-removal-experiment) is tested against the application, by reading the raw file. Older backups and private notes remain separate.

## Phase 11

- **Join another copy…** in the project menu brings the branches of a second copy of the project beside ours, with their uncommitted text. It shows a preview, merges nothing and is undone in one step. The rules are in [`src/store/join.rs`](../src/store/join.rs) and the [architecture](ARCHITECTURE.md#9-the-file-on-disk). Deleted branches and the undo log of the other copy are not brought. The message about a sync conflict points to it.
- [Projects written by alpha 1 and alpha 2](../fixtures/projects/README.md) are fixtures. Add one for each release. Both have the same storage version as today. The copy made before an upgrade is built and tested with a made-up older version.
- Still to do: signed desktop updates, real moves between systems, removable disks, screen readers on each system, and a review by a French speaker. The owner will keep the signing key on their computer with a second copy offline.

## Updates

The [web demo](WEB_PROTOTYPE.md) checks a same-origin build ID on startup, return to the tab and every five minutes while visible. Reload saves pending document edits and warns about discussion drafts. Later dismisses that build for the tab. Settings can turn checks off. Tabs running older code need a manual refresh once. [Desktop updates](UPDATES.md) start with 0.1.0, the first version with a public key. Leaving the Updates tab or closing Settings cancels the confirmation to discard drafts.

## Not checked

- **The comparison table** on a touch screen, with a screen reader, on Windows and Linux, and its copies in Microsoft Word.
- **Visit counts of the web demo.** [Vercel Web Analytics](DEVELOPMENT.md#deploying-on-vercel) is added by the Vercel build only. It was tried with a stand-in script. It must be turned on in the Vercel project, then checked on the deployed site.
- **The agent** with a real account of Codex or Claude Code, on Windows, and Antigravity anywhere. Mistral Vibe worked with a real account on a Mac. See [what is not checked](AGENT_MODE.md#not-checked).
- **Parts of the Linux app.** The 0.2.0 package was only installed and started, on Ubuntu 24.04 in a cloud session on 28 December 2026 with a virtual screen. The 0.1.0 package was installed on Ubuntu 24.04 in a cloud session on 27 December 2026 and tried on a virtual screen: it starts, opens a sample, saves what is typed, commits, shows it in Tracks and restarts. Its agents, its update window, its dialogs for files and a real desktop, Wayland included, were not tried.
- **The Mac app.** On 27 December 2026 it was compiled with Xcode 27.3 on macOS 27.3 and passed its own 56 checks, Apple’s model included. The owner tried part of the [test list](MAC_RELEASE_HANDOVER.md#result-on-27-december-2026).
- **Browser tests on a Mac.** They ran there for the first time on 27 December 2026, with Chromium revision 1260 instead of the pinned 1194: 169 passed and two for the Linux package were skipped. Tests of the desktop host sometimes waited in vain with several workers. Each worker built the host, and macOS killed the one that was starting. Since 28 December 2026 each worker has its own copy, and `--workers=1` is no longer needed.
- **Microsoft Word.** Files were checked in DocGit and LibreOffice Writer only.
- **Join another copy…** in a real synced folder, and through the system dialogs of the three apps. Tests play the dialogs.
- Windows, Firefox and WebKit since alpha 2, and **Paste** from the right-click menu in the Mac and Linux windows.
- The overflow menu with a physical keyboard. “The tools stay on one line” failed now and then because the test looked before the window had settled. It waits now, and passed twelve runs in a row.
- GitHub reported four [dependency alerts](https://github.com/kilianvivien/DocGit/security/dependabot) and refused their details. They are probably those of `zip`, which the app no longer contains. Look at the page to be sure.

## Build and check

On a Mac, this names any missing tool and then builds the app:

```bash
sh mac/build.sh
```

Every check, from the root of the repository. The first run needs `npm ci`:

```bash
npm run build
```

```bash
cargo test --workspace --locked
```

```bash
cargo clippy --workspace --locked --all-targets -- -D warnings
```

```bash
npx playwright test
```

If Playwright does not find its own browser, as on the cloud machine, name another one. The browser tests take about four minutes there:

```bash
DOCGIT_BROWSER=/opt/pw-browsers/chromium npx playwright test --trace off
```

The browser tests read `dist/`, so run `npm run build` again after a change to `web/` or `src/`, and not while they run.

[Development](DEVELOPMENT.md) has the rest, such as the check in Writer. Where to look: [`src/comments.rs`](../src/comments.rs) for discussions, [`src/formats/`](../src/formats) for files, [`src/store/join.rs`](../src/store/join.rs) for joining copies, [`web/projects.ts`](../web/projects.ts) for the project menu, [`web/toolbar.ts`](../web/toolbar.ts) and [`web/context.ts`](../web/context.ts) for the tools and menus, and [`web/agent/`](../web/agent) with [`desktop/src/agent.rs`](../desktop/src/agent.rs) for the agent.
