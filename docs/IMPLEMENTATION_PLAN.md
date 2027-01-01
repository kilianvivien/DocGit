# Plan for DocGit 0.3.0

**Status, 1 January 2027.** Version 0.3.0 is published for the Mac, Linux and Windows, from `f409731`, before every check of this plan was done. The baseline and acceptance criteria below describe the original plan. See the [handover](HANDOVER.md#work-towards-030) for current scope and remaining checks. The review of what comes back (part of M3), resuming a contribution review (M5), tagged links (M6) and the interruption tests (M2) are written and pass on Linux. No milestone is closed yet.

DocGit does enough. Version 0.3.0 makes what is there **polished, light, fast and reliable**, and makes **Microsoft Word** files come back as they left. The one area that grows is the **agent**.

The [PRD](PRD.md) says what DocGit is and the [architecture](ARCHITECTURE.md) how it is built. The [plan up to 0.2](archive/PLAN_TO_0.2.md) keeps the earlier phases and their open gates.

## Decided by the owner

On 30 December 2026:

- The set of features is good. Quality comes before new functions, except for the four agent improvements below.
- 0.3.0 is one release, on the **Mac first**. Linux and Windows follow when they can.
- The checks of [V1](QUALIFICATION.md) with people and other machines wait until after 0.3.0.
- Automatic backups are on by default and stay on the computer.
- Mistral Vibe, Claude Code, Codex and Albert API each finish a real task before the release.

## Where we start

Measured on 30 December 2026 on an M4 Pro with 24 GB, macOS 27.3.1. The [budgets](PRD.md#proposed-performance-budgets) are for a slower Mac with 8 GB, so these figures do not prove them.

| What | Today |
|---|---|
| Mac app | 28 MB, of which 27.6 MB is one program |
| Page code, all loaded at the start | 828 KB, 289 KB compressed |
| Core for the browser | 6.0 MB, 2.1 MB compressed |
| Reader of other files for the browser, loaded when needed | 9.9 MB, 3.6 MB compressed |
| Typing in 150,000 words, 95th percentile | Not measured now: the benchmark fails. Older code took 45 to 62 ms on [cloud machines](QUALIFICATION.md#performance-observations) |
| Six sources and 200 points | Not measured now: the benchmark fails. Older code took 0.1 to 1.5 s for each view there |
| Cold start, memory | Not measured |

The code also shows these gaps:

- **Benchmarks.** `bench/typing.js` and `bench/negotiation.js` stop with an error on 0.2.1. They were last changed on 26 December, before the work on table cells and on the comparison table, so the scripts are probably out of date.
- **Word.** Each Word copy is [built from nothing](../src/formats/export.rs). What DocGit does not know is lost, even in passages that nobody touched. The [architecture](ARCHITECTURE.md#10-document-formats) describes how to keep it, and that part was never built. No file saved by Microsoft Word has been tested.
- **Backups.** There are none, apart from the copy made before a storage upgrade.
- **Agent.** An approval is not checked against the text it was given for. If the passage changes while a card waits, a removal, a move or a new style applies to the new words.
- **Old projects.** The [fixtures](../fixtures/projects/README.md) stop at alpha 2. Versions 0.1.0 and 0.2 are missing.

## Order of work

| Milestone | Result | Needs |
|---|---|---|
| [M1](#m1-measure-first) | Repeatable measurements and a set of real Word files | |
| [M2](#m2-never-lose-work) | Backups, and approvals that cannot go stale | M1 |
| [M3](#m3-word-files-that-come-back-intact) | Word files that come back intact | M1 |
| [M4](#m4-light-and-fast) | A smaller and faster app | M1 |
| [M5](#m5-a-better-agent) | Four agent improvements | M2 |
| [M6](#m6-polish) | Every screen reviewed, in both languages | M3, M4, M5 |
| [M7](#m7-release) | 0.3.0 on the Mac | M6 |

M3 carries the most risk, so start it as soon as M1 allows. M2 and M4 can run beside it. No new function starts after M5.

## M1: Measure first

1. **Word files.** Make at least 20 documents in Microsoft Word itself, half in English and half in French, with fictional or public text. Cover contracts, regulations, minutes and forms: templates with named styles, multilevel numbering, sections, headers, notes, cross-references, comments and tracked changes. Write the expected result of each by hand.
2. **A check with Word.** Write a script for the owner’s Mac that opens a file in Word, saves it, exports a PDF and accepts or refuses every change. Try Word’s scripting first. What it cannot do becomes a short manual list. Record the version of Word each time.
3. **Speed and memory.** Repair the two benchmarks first, and make sure that the fault is in them and not in the app. Then measure cold start, opening, typing, comparison, switching branches and memory in the Mac app, including its helper processes. Use the standard and large fixtures, 30 runs each. Run the benchmarks one at a time.
4. **Old projects.** Add projects written by 0.1.0 and 0.2.1 to the fixtures.

**Done when** one command gives the size and speed table, another gives the Word results, and both are recorded in [Qualification](QUALIFICATION.md). The budgets are then confirmed, or changed with a reason.

## M2: Never lose work

**Automatic backups**, in the desktop apps:

1. Copy a project after a commit and at most once an hour during work, only when it has changed. Use the copy function of SQLite, as [today](../src/store/sqlite.rs), then open the copy and verify it before counting it.
2. Keep them in DocGit’s own folder. Start with all of the last day, one a day for a month and one a month after that, within 1 GB in all. The newest good copy of each project is never thinned out.
3. **Settings → Storage** lists the copies with their date, size and branches. It can turn backups off, change the folder and delete copies.
4. **Restore** always creates a second project beside the current one. A damaged copy is named, and the one before it is offered.
5. **Permanent removal** lists the backups that may hold the text and offers to delete them in the same step. If they are kept, it says so plainly.

Backups hold everything in a project, deleted words included. The settings and the guide say so. The browser cannot do this by itself, so it keeps **Download backup** and a clearer reminder.

**Approvals that cannot go stale:**

6. Keep the state of the passages, branch or point with each card. If it has changed when the person answers, change nothing, show the new state and ask again. This covers late answers and all tools that change something.

**Failure tests:**

7. Interrupt a save, a backup, a restore and an upgrade at each write. Repeat with a full disk, a removed drive and a project replaced by a synced folder.

**Done when** a project damaged on purpose is restored without help, no test loses a commit or saved words, and an edit made while a card waits is never overwritten.

## M3: Word files that come back intact

“Perfect” needs a test. For every file of the M1 set, in both languages:

| Promise | Test |
|---|---|
| Word opens our copy | No repair message |
| Nothing changes by itself | Import, export, save in Word and import again: no change reported |
| An edit stays local | Change one sentence: every other passage keeps its original XML, apart from IDs that must be renumbered |
| It looks the same | The PDFs that Word makes before and after differ only where the text was edited |
| Changes and comments survive | Accepting or refusing all in Word gives exactly our two versions. Authors, dates and answers are kept |
| Nothing is lost in silence | What cannot be kept is named before the file is written |

### 1. Keep what was not touched

1. Start a copy from the original package of the document the project began with, or from a template that the person picks. Reuse its styles, numbering, headers, sections and settings.
2. Write a passage that has not changed with its original XML. Generate only the changed ones, with the styles of that file.
3. A passage from another source takes the styles of the target document.
4. **Filter what is reused.** Original XML can hold comments, tracked words, hidden text, authors and custom data. Only listed elements pass, and a clean copy is searched for private markers before it is saved.
5. If the original was removed for good, or never existed, use today’s export and say so.

Prove steps 1 to 4 on five difficult files before going further. If untouched passages cannot be kept safely, stop and choose with the owner between a narrower promise and more time.

### 2. Keep it through an edit

An edited passage must keep its properties too. In this order:

1. Named styles, tab stops, “keep with next”, lines and colours around paragraphs, fixed line spacing.
2. Sections: landscape pages, columns, and different first, odd and even headers.
3. Bookmarks and live cross-references.
4. Text boxes, equations, drawings and embedded objects: shown as a marked block that can be moved or deleted whole, and not edited.

DocGit **keeps** these properties. It gets no new tool to edit them, except for choosing among the named styles of the document. The owner decided on 31 December 2026 that 0.2 does not need to read or protect such projects, as the app has no real users yet.

### 3. Review what comes back

1. List changes of formatting, tables and notes in a returned file. Today only the words are compared.
2. Let the person correct an automatic match in the review.
3. Export links in footnotes, which stop the export today.

Writer files must not get worse. They gain the properties of part 2 where the format allows it.

**Done when** every file of the set keeps the six promises, or its exception is agreed by the owner and listed among the [limits](WEB_PROTOTYPE.md#supported-files-and-limits).

## M4: Light and fast

**“Light” is relative**, as the owner said on 31 December 2026. The app has to feel light: it starts fast, types smoothly and uses little memory. The sizes below are guides. Do not remove a function or spend a session to save a few kilobytes.

| Measure | Target for 0.3.0 |
|---|---|
| Mac app | About 30 MB, and never above 40 MB. The owner raised it from 20 MB on 31 December 2026 |
| Page code at the start | About 180 KB compressed. Reached, with 181 KB |
| Core for the browser | No larger than today, with M3 inside |
| Start to an editable page | 1.5 s |
| Typing, 95th percentile | 50 ms, on the reference Mac |
| Opening and comparing | The [budgets of the PRD](PRD.md#proposed-performance-budgets) |
| Memory | The same budgets, and no growth after 20 cycles of opening and closing |

1. **Find the weight first.** List what fills the program by package. The reader of other files is the largest part in the browser. The owner decided on 31 December 2026 that [`anydoc`](HANDOVER.md#built-last) stays, so that DocGit opens almost any file. The size of the Mac app is no longer a reason to remove anything, so put speed and memory first. Optimizing at link time is not enough: a trial made the compressed core only 3% smaller and the reader 4%.
2. **Load later.** The agent, the guide and its animations, the comparison table, reports and settings do not have to load with the first page.
3. **Do less.** Profile the slowest actions of M1. Recompute only what an edit touched in Points, Changes, Tracks and the comparison table.
4. **Stay quiet.** No work in a window that is hidden or idle, apart from saving, watched folders and backups.
5. **Remove.** Delete unused code, styles and settings, and the rest of the older table where old files do not need it.
6. Split [`projects.ts`](../web/projects.ts), 7,105 lines, along the parts that load later. Change no behavior in the same commit.

**Done when** the targets are met on the reference Mac, and a check fails when a size grows by more than 5%. A target that proves wrong is changed with its measurement, not dropped.

## M5: A better agent

All four respect today’s [permissions](AGENT_MODE.md#permissions): the person decides, and nothing is committed or settled without them. Build them in this order.

### 1. Proposals as one set

Under **Ask before changes**, the agent prepares a whole task on a draft and no longer waits at each edit. The person gets one list, by article, with the words that go and come.

- Accept or refuse each item, or all. **Discard all** leaves the project as it was. What is accepted is one step to undo.
- The agent reads its own draft, so that its later edits fit the earlier ones. The document and the room do not change.
- Items that depend on each other are kept together. An item whose passage has changed since is marked, and has to be reviewed again.
- The set stays on this device, beside the conversation, and survives a restart. Removing a text for good removes it there too.
- Commits, merges, branches and decisions keep their own question.

**Test.** Prepare 20 edits, change two of the passages by hand, restart, refuse five and accept the rest. The two are asked again, the five are untouched, and one undo returns to the start.

### 2. The comparison table

- New tools read the rows, columns, statuses and notes in parts, arrange the columns, and propose the final text of a row with a reason.
- A proposal shows in its cell and joins the set above. The person takes it or not, and commits the final text.
- The core already refuses a choice made on another version. The tools use the same check.

**Test.** With three versions of a contract, the agent proposes a compromise for five rows. Changing one version marks only the rows it touches.

### 3. A briefing with sources

- “What changed since the last session?” gives a short text: what changed in substance, who asked for it, what is settled and what is open.
- Each statement links to its passage and version. DocGit checks that the link exists and that quoted words are there. A statement without a source is marked.
- It can be copied or saved as text. It is never added to the document by itself.

**Test.** On a sample with ten known changes, one a reversed amount, every change is found and every link opens the right place, in both languages.

### 4. Contributions put together

- For a received contribution, the agent suggests a place for each passage and points out repeated ones, with a reason.
- The suggestions fill the existing import review. The person can change each place, and confirms before anything is written.
- An unfinished review can be closed and resumed on this device.

**Test.** The [five contributions](PRD.md#third-scenario-a-plan-assembled-from-five-contributions), resumed after closing halfway. Every passage is placed or listed as left out, and none is dropped in silence.

### Real accounts

The owner runs one task in French and one in English with each agent: compare two branches, propose a compromise in the table, review the set and commit. Record the version of the agent, the result and each wrong tool, and never the text.

| Agent | Before 0.3.0 | Known so far |
|---|---|---|
| Mistral Vibe | Must pass | Worked with a real account on a Mac |
| Claude Code, from its own window | Must pass | Only with a scripted model |
| Codex | Must pass | Only with a scripted model |
| Albert API | Must pass | Worked with a real key |
| Antigravity | Not required | Never run |

**Done when** the four tests pass, first with the stand-in, then with these agents. An agent that passes loses the word **Experimental**. One that fails keeps it, and the owner decides whether the release waits.

## M6: Polish

1. **Walk the three main paths** as a new person, in English and in French: from a Word file to a Word file, from three versions to a final text, and from a session to the next. Note each hesitation, extra click and unclear word, then repair the list in order.
2. **One way to do each thing.** Review the menus, the panes and the settings. Merge what is double, remove what nobody needs, and use the same word everywhere.
3. **Details.** Same spacing, icons, focus and motion on every screen, in light and dark. Every wait longer than 0.4 s shows a sign. Every error says what happened and what to do next.
4. **Keyboard and VoiceOver** on the three paths, with zoom at 200%, more contrast and less motion.
5. **PDF for screen readers.** Add the language of the document, tag the links, and list the pictures without a description before export.
6. **The Mac.** Go through the [list to try](DESKTOP.md#to-try-on-a-real-mac): windows, tabs, a second display, printing and the Keychain after an update.
7. **French.** A French speaker reads every text.

**Done when** the three paths work without help and without a mouse, in both languages, and the list of faults has nothing left that loses work, misleads or blocks.

## M7: Release

1. Freeze the code. Only repairs go in after that.
2. Run every [check](HANDOVER.md#build-and-check), the Word set and the measurements on the frozen commit. Open the projects of all earlier versions.
3. Use the app for a week on real work, with copies.
4. Write the notes in both languages, with the known limits. Update the guide, the README and the [handover](HANDOVER.md).
5. Build, sign and publish for the Mac with the [release steps](MAC_RELEASE_HANDOVER.md). Update a 0.2.1 app through the app itself, which was not tried from 0.2.0 to 0.2.1.
6. Add a 0.3.0 project to the fixtures.

Linux must compile and pass its tests throughout. Its package follows from the same commit when it has been tried. Windows needs a builder and someone to try it, and stays on alpha 2 until then.

## If time runs short

Drop in this order, and say so in the notes:

1. In M3, properties of part 2 that only appear in one file of the set. They stay intact in untouched passages.
2. In M6, the tagged links of PDF.
3. In M5, resuming an unfinished review of contributions.

**Never dropped:** verified backups, fresh approvals, untouched Word passages kept as they were, every loss named, and the four agent improvements.

## Not in 0.3.0

- V1 qualification with people, other systems and screen readers other than VoiceOver.
- A returned comparison table put back into its versions, another project as a column, and the table in Writer format.
- A breakdown of disk use, more evidence for the starting version of a file, and [embeddings](PROJECT_CONTEXT.md#embeddings).
- Editing equations, text boxes or sections. Live collaboration, hosted projects and remote Git.

The [older proposals](archive/PLAN_TO_0.2.md#proposed-feature-milestones-after-v1) have the details of some of these. Choose among them after 0.3.0, from what people run into.

## Decisions to make

| When | Question | Recommendation |
|---|---|---|
| M1 | Who provides real Word layouts to imitate, and which matter most? | The owner names five typical documents. Rebuild them with fictional text |
| M3, after the five files | Can untouched passages be kept safely? | Continue only if the filter finds every private marker |
| M4 | Does `anydoc` stay? | **Decided on 31 December 2026: yes**, as the layer that opens almost any file |
| M7 | Does an agent that fails its task delay the release? | No. It keeps the word **Experimental** |

## Rules for each change

- Keep it small, with a test for the new behavior and one for its failure. Use fictional or public text only.
- English and French together, and a way to do it by keyboard.
- Shared logic gives the same result in the desktop apps and in the browser.
- A repair or a function that makes the app larger or slower says by how much.
- Never lose text in silence. Stop the release for one lost commit, one private word disclosed or one change nobody approved.
- Close a milestone only with its evidence recorded: commit, machine, versions and result.
