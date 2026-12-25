# DocGit implementation plan

**Scope:** [PRD 0.3](PRD.md), from the web prototype to desktop V1  
**Status:** Proposed sequence. No phase has started.

The hardest promise in the PRD is that nothing is flattened: every position, session and decision stays separate and can be found again. So the plan builds the history first and the toolbar later. The first useful build lets someone import two positions, settle some points, commit with the others still open, close the browser and carry on the next day.

## Delivery map

Each phase ends with something that can be shown and tested. The order suits one team. The “Requires” column shows what can overlap.

| Phase | Deliverable | Requires | Milestone |
|---|---|---|---|
| 00 | Risks tested, interface direction chosen | PRD | **Feasibility** |
| 01 | Bilingual web shell, deployed on Vercel | 00 | Internal |
| 02 | Git model: objects, branches, commits, recovery | 01 | Internal |
| 03 | Structured editor with stable block identities | 02 | Internal |
| 04 | DOCX and Markdown in, DOCX out | 03 | Internal |
| 05 | Three forms of comparison | 03 | Internal |
| 06 | Merge with open points, sessions, room screen | 05 | Internal |
| 07 | Web prototype release | 04, 06 | **Web prototype** |
| 08 | Mac app | 07 | **Mac preview** |
| 09 | Comments, suggestions, full exchange with ODT | 07 | Internal |
| 10 | Six positions, reports, full history tools | 07 | Internal |
| 11 | Windows, Linux, portable projects | 08, 09, 10 | **Review beta** |
| 12 | Print, PDF and page comparison | 09 | Internal |
| 13 | Qualification and release | 11, 12 | **V1** |

Estimate dates after 00, from measured results and the people available.

**Decisions this plan waits for.** The phases follow the “until decided” column in [PRD section 13](PRD.md#13-decisions-needed-from-the-owner). D1 (interface) and D2 (words shown to users) are needed before 01. D5 (project container) is settled by the tests in 00. D6 (Mac shell) is settled at the start of 08.

**Put it in front of drafters early.** Run short sessions with three to five people who draft or negotiate texts for a living: on the mockups in 00, on plain text at the end of 02, and on a full mock negotiation at the end of 06. Ask what they expect each action to do before they do it.

## Engineering boundaries

These are starting points for phase 00. Record the choices and any change in short decision records.

| Component | Responsibility |
|---|---|
| Object store | Blobs, trees, commits, tags and references. Knows nothing about documents. Checks hashes on read, logs reference movements, packs and cleans up |
| Document core | The structured text, block identities, edits, validation. Converts to and from objects |
| Comparison and merge | Common ancestor, matching, points, alternatives, decisions. Works only on immutable inputs, with no interface or file access |
| Format adapters | Read and write exchange files through the document core. Report what they could not represent |
| Editor and views | Turn input into edits, show the three comparisons and the room screen, provide accessibility |
| Hosts | Browser first, then Mac, then Windows and Linux. Own storage location, dialogs, windows and system integration |

The first three are the shared core. The candidate is Rust, compiled to WebAssembly and run in a worker in the browser, then natively on desktop.

### The object store

Follow Git’s model and, unless tests show a serious cost, its exact encoding.

| Question for 00 | Candidates |
|---|---|
| Implementation | gitoxide, libgit2, or a small store of our own that writes Git’s object format |
| Container | SQLite file holding objects and references, or a folder like a bare Git repository |
| Browser storage | SQLite over the origin private file system, or IndexedDB |
| Hash | SHA-256 or SHA-1. SHA-256 is stronger. Check first which Git tools and hosts can read such a repository |

Two rules hold for every option. A commit becomes visible only when its reference moves, in one atomic step. And a project exported to an ordinary Git repository passes `git fsck` and shows the same commits, branches and parents in `git log --graph`. That check runs in CI and is the cheapest proof that the model is right.

### Open points in a commit

Git cannot commit a conflict. DocGit must. Store an open point as a block of its own that holds the base, each alternative with the commit it came from, and its state (open, parked, provisionally agreed). [Jujutsu](https://docs.jj-vcs.dev/latest/conflicts/) stores conflicts in commits in a similar way and is worth studying. A point must survive an edit next to it, a move of its clause and a new version of one position.

### Who owns an edit

Choose one authority for edits. Three candidates deserve a prototype:

| Candidate | Attraction | Main risk |
|---|---|---|
| Shared core as WebAssembly beside the editor, in the browser and on desktop | One engine, no slow boundary while typing | Memory and speed on the large fixture |
| Editor framework owns the live text, core receives its edits | Mature input, selection and undo | Two document models to keep equal |
| Core in the desktop host, called for each edit | Native speed | Each keystroke waits for an asynchronous answer. Not possible in the web prototype |

Test the first two. ProseMirror is a useful reference for the second: it [maps positions through edits and reports deleted ones](https://prosemirror.net/docs/ref/), which comments and open points need. Never rebuild history by reading rendered HTML.

### The negotiation record

Agree on this schema before writing a format adapter or a view, because all of them depend on it.

- **Point:** a passage, its base, and each alternative with its source commit. “No text” is an alternative.
- **Decision:** the exact words chosen, by hash, with their source, state (proposed or agreed), author, time, and reason or condition. A new decision replaces an old one without deleting it.
- **Park:** who asked, and what it waits for.
- **Suggestion:** a tracked edit read from a file or proposed in the text, never counted as accepted.
- **Published view:** the copy the room sees, built from a list of allowed fields.

The first mockups stored “the Council’s text” instead of the words themselves. A new mandate then changed an agreement silently. Keep that case, and the others in phase 00 step 3, as permanent tests.

## Phase 00: Test the highest risks

Work in this order and stop to replan when an answer is no. Give each prototype a time limit before starting it.

1. **Is the comparison good on real texts?** Take two public drafts of one agreement or law, in English and in French. Compare the result with the changes a person lists by hand. Count missed, false and badly grouped changes.
2. **Can the store hold it?** Write the River Marel project and the large fixture as Git-encoded objects. Measure commit time, branch switch, size after 500 commits, and loading in Safari. Run `git fsck` on the export. Then remove one text for good and prove it is gone from commits, packs, logs, originals and recovery copies, with branches, tags and decisions still valid.
3. **Can open points live in commits?** Model the 30/45/60 point through three sessions, one move and one revised mandate. Required results: an agreed wording survives a new mandate, a branch made from session 1 shows the positions of session 1, a partial commit matches its preview, and two parties rewriting overlapping words lose nothing.
4. **Can people type?** Test dead keys, composition, tables, undo and paste while a comparison runs. Measure delay in Safari, Firefox and Chromium.
5. **Can one difficult DOCX survive?** Open, edit a sentence, export and reopen it in Word. List every loss.
6. **Which interface?** Run the session task on the [four mockups](mockups/index.html) with a secretary, a chair, a delegate and two other drafters, in English and French, without coaching. Then draw the two leading directions with a 100-page text, six positions and 200 points, in a narrow window, at 200% zoom, and in empty and failed states. Test the column table on paper too. Record D1 and D2 only after that.
7. **Build the corpus.** Write English and French examples in Word, Writer and Markdown: both PRD scenarios, duplicate clauses, merged cells, nested lists, moved articles, footnotes, existing tracked changes, unsupported objects. Use synthetic or public texts only. Record expected results by hand, separately from the code.

**Gate.** A scorecard for each question, the declared DOCX subset, answers to D1, D2 and D5, and a named fallback for each failure.

## Phase 01: A bilingual web shell

1. Set up the workspace, the WebAssembly build, the web app, language catalogs, fixtures and tests. Pin tool versions and document the commands.
2. Deploy to Vercel as a static site, with a preview for each change. Set a strict content security policy that blocks connections to other hosts. No analytics.
3. Build the window layout chosen in D1: navigation, view switcher, sheets, menus, light and dark, keyboard and focus.
4. Run formatting, static checks, unit tests, a missing-translation check and browser tests in CI.

**Gate.** The deployed page opens in Safari, Firefox and Chromium. Language switches in place. Everything on it works from the keyboard. CI fails on a missing translation.

## Phase 02: The Git model

1. Build the object store with hash checks, references, a reference log and an in-memory version for tests.
2. Add working copies, one for each branch, written within two seconds of a pause. Switching branches neither loses nor mixes them.
3. Add commit, branch, tag, rename, delete and restore. A restore is a new commit.
4. Add the history graph, reading an old commit, and a comparison of any two commits as plain paragraphs and words.
5. Keep projects in browser storage. Ask for persistent storage, show how much is used, and add **Download project** and **Open project**.
6. Stop two tabs from writing to one project. Simulate a full disk, a closed tab in mid-write and a damaged object.

**Gate.** Change 30 to 45 on one branch, kill the tab, reopen, and find both branches and the uncommitted text. Delete a branch and get it back. Corrupt one object and see it reported. Export passes `git fsck`. People outside the project can say what a commit and a branch are after using them once.

## Phase 03: The structured editor

1. Extend the text to headings, numbered articles, lists, tables, emphasis, links and footnotes. Define what happens to a block’s identity on split, join, copy, move and delete.
2. Build the prototype editor: named styles, simple tables, find, paste, outline, moving an article. Undo stays with its branch.
3. Track text typed since the last commit without asking the user to turn anything on.
4. Provide reading order, headings and changes to screen readers.

**Gate.** Move an edited article, commit, and see one move with one edit inside it. The comparison of the commits before and after gives exactly the edits made.

## Phase 04: Files in and out

1. Define the adapter contract: read, list what cannot be represented, check before export, write.
2. Read DOCX and Markdown in the declared subset. Keep the original bytes as a blob in the import commit. Read tracked insertions and deletions in a DOCX as a separate state, never as accepted text.
3. Import onto a branch. Suggest the base from recorded exports, show why, and let the user change it.
4. Write a clean DOCX. The bracketed text and the column table follow in phase 06.
5. Limit unpacked size, XML depth and image size. Load nothing from outside. Test hostile files.
6. Inspect clean exports for private notes, alternatives, authors and deleted text.

**Gate.** Each export opens in Word and Writer with the expected content. Every loss is announced before writing. Tracked edits in a received file are never read as accepted text. No private note is found in any exported package.

## Phase 05: Three forms of comparison

1. Match blocks by identity inside a project, by content and context otherwise. Then compare words and characters. Give each change a stable number for the session.
2. Build tracked changes, columns and the visual view chosen in D1, on one set of changes and one selection.
3. In the columns, let people choose, hide and reorder columns, limit rows to open points, and write in the last one.
4. Compare over time: this session with the last one, and a party’s position with its previous one.
5. Add next, previous and choose by keyboard, and a list equivalent to the visual view.

**Gate.** All three views agree on the number, the place and the state of changes for every fixture. Equal inputs give no change. Applying every change to the first text gives the second.

## Phase 06: Merge and sessions

1. Find the common ancestor in the commit graph. Combine one or more branches. Merge what is independent, deduplicate what is identical and keep both origins.
2. Turn every real conflict into an open point. Propose one position, the original or a new wording. Record agreement as a separate step, with a reason or condition. Park it or reopen it.
3. When a new mandate is taken in, update the alternatives of open points and record a merge. Agreed points keep their words and show the difference.
4. Build the session panel and the commit sheet. The preview and the commit come from one candidate snapshot.
5. Build the room screen as a separate window that receives published copies only. The operator prepares, previews, then shows. It never reads the working copy.
6. Write the bracketed DOCX and the column table as a landscape DOCX. They need points, so they come here and not in phase 04.
7. Add origin for a clause, limited to the commits the text descends from, with other branches listed apart.

**Gate.** Run the [reference scenario](PRD.md#reference-scenario-a-negotiation-over-three-sessions) through three sessions, with a DOCX in place of the Assembly’s ODT until phase 09, with the withdrawn concession, the wrong base and the power cut. Search everything sent to the room window for the private notes and unfinished wording. There must be none.

## Phase 07: Release the web prototype

1. Add the bilingual sample negotiation with a reset, help for each Git word at first use, and the notice to use synthetic or public texts only.
2. Check the supported browsers, size limits, storage loss and recovery from a downloaded project. Confirm in the network log that no document data leaves the browser.
3. Run the first full round with drafters in both languages. Each person prepares and runs a mock session in DocGit and with their usual tool.
4. Publish the supported formats and the known limits.

**Web prototype gate.** A professional drafter runs a session with two delegations, commits with open points and resumes the next day. If DocGit does not reduce missed changes or preparation work compared with the usual tool, pause and revisit the product.

## Phase 08: The Mac app

1. Build one screen, the columns view, twice: in a web view on native glass, and in SwiftUI or AppKit over the same core. Compare look, typing, accessibility, memory and effort. Record D6.
2. Build the native window: Liquid Glass in the toolbar and sidebar only, menu bar, shortcuts, tabs, full screen, restored windows. Follow Reduce Transparency, Increase Contrast and Reduce Motion.
3. Open the room screen on the second display. Test plugging and unplugging it in mid-session.
4. Store projects as files. Handle a project in a synced folder, a second writer and a sync conflict. Open and save an ordinary DOCX or Markdown file without a project.
5. Watch a folder chosen by the user and offer to import what arrives.
6. Package for Apple silicon, ad hoc signed. Write first-launch instructions in both languages and try them on a clean Mac.

**Mac preview gate.** The phase 06 scenario runs offline, on a projector. A project from the web prototype opens with the same commits and hashes. The app meets the budgets measured in 00 or the budget is revised with a reason.

## Phase 09: Comments, suggestions and full exchange

1. Anchor comments to a caret, range, block, cell or change. Send uncertain cases to **Needs placement**. Version discussions with the branch and keep private notes apart.
2. Add suggestions inside the text, with author and state.
3. Complete the [editing checklist](PRD.md#essential-editing-in-v1).
4. Extend DOCX to the V1 table and add ODT as its own adapter. Exchange comments, and tracked insertions and deletions. Run the reference scenario again with its original ODT file.

**Gate.** The PRD duplicate-phrase test passes with splits, moves and deletions. A tracked document goes to Word and Writer and back in both languages, and no suggestion is counted twice.

## Phase 10: Larger negotiations

1. Compare and merge up to six positions. Test the chosen interface with six parties and 200 open points.
2. Choose what goes into a commit, and take one change from another branch.
3. Add HTML reports for a session and for a comparison, in either language, with no scripts and a warning about deleted text.
4. Pack old objects, clean up after the recovery period, and offer the permanent removal tested in phase 00, with a clear account of which commits change.

**Gate.** A six-party fixture gives the same result whatever order the branches are merged in. A removed text cannot be found in the project file, its packs or its backups made afterwards.

## Phase 11: Windows, Linux and portable projects

1. Package Windows and Linux with the same core and each platform’s conventions. Build all three systems in CI from 08 on, so surprises come early.
2. Move projects between systems in both directions. Test file names, locks, removable disks and missing assets.
3. Test backup, restore, upgrades from every earlier project version, and refusal of a newer one.
4. Test keyboard and screen reader use on each system, on AZERTY and QWERTY. Have a French speaker review every surface.

**Review beta gate.** Both PRD scenarios pass in both languages on each platform, and the finished project opens on another with the same hashes.

## Phase 12: Pages

1. Add page settings, print and PDF, with lists, tables, footnotes and missing fonts.
2. Compare pages: thumbnails, paired pages, overlay. Label a layout change as such and offer no text decision for it.

**Gate.** Changing margins shows reflow and no text change. Print and PDF match the approved fixtures with pinned fonts. If page comparison is the last item open, apply D4 and release without it.

## Phase 13: Qualify and release V1

1. **Integrity.** Run every round trip, merge and failure case. Zero lost commits, silent misplacements or undisclosed losses.
2. **Performance.** Measure the [PRD budgets](PRD.md#proposed-performance-budgets) on release builds.
3. **Privacy.** Verify offline work, network silence, logs, clean exports and the room screen.
4. **People.** Run the [PRD usability checks](PRD.md#how-success-will-be-measured) in both languages.
5. **Rehearsal.** Freeze a candidate, install it fresh, upgrade an old project, restore a backup. Prepare bilingual help, notes, checksums and known limits.
6. **Release.** Download the published files, run both scenarios again, and withdraw the build if data loss or a privacy defect appears.

**V1 gate.** Every requirement in [PRD section 14](PRD.md#14-requirements-by-release) has recorded evidence.

## Risks to watch

Review at every gate. Each row names the result that triggers the fallback.

| Risk | Phase | Trigger | Fallback |
|---|---|---|---|
| Comparison is wrong or unreadable on real texts | 00, 05 | A person finds a substantive change DocGit missed | Fix matching before building more views |
| Open points become fragile over many commits | 00, 06 | One alternative lost or attached to the wrong clause | Stop. Simplify to one point per block |
| Git’s encoding is too slow or large in the browser | 00 | A commit on the large fixture takes over 500 ms | Keep the model, change the encoding, and convert on export |
| Git words put people off | 00, 02 | Two of five cannot say what a commit is after using it | Change the words shown, keep the model (D2) |
| Browser storage is cleared | 02, 07 | A tester loses a project | Make **Download project** part of every commit, or bring the Mac app forward |
| Something private reaches the room screen | 06, 08 | One case | Stop the release |
| An agreement changes or appears without a person recording it | 00, 06 | One case | Stop the release |
| DOCX loses content people notice | 00, 04 | An unexplained loss after two approaches | Keep the original package and change only the edited parts. Narrow the subset |
| Typing lags | 00, 03 | Over 50 ms at the 95th percentile, or a lost accent | Change edit authority |
| The interface breaks with many parties | 00, 10 | People lose their place with six positions | Column picker, or the tracks of direction C |
| Glass hurts reading | 08 | Contrast fails in any system setting | More opaque controls |
| Page layout consumes the schedule | 12 | Fixtures still disagree when 11 is done | Accept D4 |
| People prefer the tool they have | 07 | No fewer missed changes and no time saved | Pause and revisit the product |

## Working rules

Split each phase into reviewable tasks. Name the PRD requirement, the fixture and the expected result in each. Keep tests with the behavior they protect. Close a phase only after its gate is shown on a recorded build.

| PRD requirements | Phases |
|---|---|
| R01, R02, R04 history, storage and recovery | 02, 08, 11 |
| R03, R11, R12 merge, sessions and room | 06, 08 |
| R05, R06 partial commits and origin | 06, 10 |
| R07–R10 comparison | 05 |
| R13 six positions | 10 |
| R14, R16, R21 editing, comments, suggestions | 03, 09 |
| R15 ordinary files | 08 |
| R17–R20 exchange and exports | 04, 06, 09 |
| R22 pages | 12 |
| R23, R24 languages and accessibility | 01, then every phase |
| R25, R26 platforms | 08, 11 |
| R27 portable projects | 02, 08, 11 |
| R28, R29 performance and safety | 00, 04, 13 |
| R30 permanent removal | 00, 10 |

**After V1.** AI, live collaboration, hosted projects, Git remotes and more formats stay outside this plan. Decide on them from what people run into.
