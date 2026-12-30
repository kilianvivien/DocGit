# DocGit — Product requirements

**Draft 0.4 · 25 December 2026**  
[Project repository](https://github.com/kilianvivien/DocGit) · Product definition only  
Section 13 lists the decisions, settled and open. Section 14 maps requirements to releases. The [architecture](ARCHITECTURE.md) says how it is built.

## 1. Product promise

DocGit is a document editor for texts with several sources. Some are **negotiated**: parties propose changes to the same text, over many sessions, and one person has to produce the wording they agree on. Others are **assembled**: departments, experts or co-authors each send a contribution, and one person has to make a single document out of them. In both cases DocGit keeps every proposal, shows them side by side, and records what was kept and why.

The two uses share one model and one interface. In a negotiation, proposals usually compete. In an assembled document, they often complete each other, so several can be kept at the same place.

**The first rule: nothing is flattened.** A Word file with tracked changes holds one text and a layer of marks. Accept or reject a change and the other position is gone. Merge a third file and it becomes hard to say who asked for what, and when. DocGit keeps each source’s text, each session’s state and each decision as separate, permanent records. The document on screen is a view of them.

This is what Git does for source code, and DocGit is built on the same model. Each source has a branch. A received file is a commit on it. A compromise is a merge that can stay open for weeks. The user needs no command line and no previous knowledge of Git.

The defining question is **“Who asked for what, what have we settled, and what did this say last time?”** A good answer includes the words, their place, the party, the session and the reason.

Writing should still feel as simple as opening a page. Comparison is one click away, never in the way.

### Product commitments

- Support DOCX, Markdown and LibreOffice Writer documents, with explicit limits on fidelity.
- Build changes and saving on Git’s model: branches, commits, merges and content-addressed storage. Allow a commit while points are still open.
- Import documents as history: returned copies, separate contributions and series of old versions. Never change the working text by importing.
- Offer three forms of comparison over the same changes: traditional tracked changes, a table with one column per source, and a lens that shows another source’s text beside the page.
- Draw the history as tracks: one line per branch, with commits as stations and merges as interchanges.
- Support drafting live in front of an audience. The room sees only what the operator chooses to show.
- Start with a web prototype, then build the macOS app, then Windows and Linux. Set the visual quality bar on macOS, with Apple’s Liquid Glass design.
- Ship English and French together from the first user-facing build. Early macOS builds are distributed without an Apple Developer membership, with first-launch instructions.
- Keep typing responsive and memory use low. Use one shared engine in the browser and on desktop.
- Keep future AI features optional. All core workflows must work without a model.

The milestones, format boundaries, interface terminology and numerical targets below are proposals for validation. **V1** means the first full desktop release. The smaller releases before it are described in section 12.

### Why existing tools leave a gap

Word processors can already track edits and compare two files. They serve one reviewer well. Administrations and international organisations use them for much harder work: long texts, many delegations, sessions spread over months, and four-column tables rebuilt by hand before each meeting. DocGit has to be clearly better at four things: keeping every position distinct, producing the comparison table without manual work, showing what moved since the last session, and drafting live in the room. If tests in section 12 show that people do this just as well with the compare feature they already own, stop and rethink the product.

## 2. Who it serves

| User | Situation | Successful outcome |
|---|---|---|
| Negotiation secretary or legal drafter | Keeps the master text of an agreement across many sessions and delegations | Knows the state of every clause, updates it during the meeting and circulates an exact record the same day |
| Chair or facilitator | Looks for landing zones and proposes compromise wording, often live | Sees all positions on a clause at once, tries a wording privately, then shows it to the room |
| Delegation | Sends amendments and revised mandates as ordinary files | Finds its position recorded word for word, and sees what changed since the last session |
| Coordinator of a joint document | Assembles a plan, report or policy from contributions by several departments | Sees which chapter each contribution touches, combines them, and can say where any sentence comes from |
| Document owner | Receives several edited copies of a proposal or contract | Incorporates selected changes without losing the agreed wording or overwriting another review |
| Reviewer | Needs to explain a change to one sentence or table value | Can return to that exact passage and see how the owner decided |
| Long-form author | Wants to try a different structure for a report or manuscript | Can work on two branches, compare them and keep only the useful parts |
| Occasional recipient | Wants to understand a revision without setting up software | Can read a clean file or a self-contained comparison report |

**Initial focus.** Negotiated and jointly written texts in public administrations and international organisations, with one person or secretariat holding the authoritative project. The same model serves a contract with two reviewers. Other contributors can use their existing editors and exchange ordinary files. A project can hold any number of sources. A comparison shows the starting text, the working text and the sources the user picks. The first releases are tested with two sources at a time, with a target of six by V1. Live co-editing, user accounts, hosted repositories, permissions administration, Git remote operations, spreadsheets, slides and professional page layout are outside V1.

### Reference scenario: a negotiation over three sessions

The [interface mockup](mockups/final.html) uses this scenario and the third one. All names are fictional.

1. A secretariat circulates a *Draft Agreement on Shared Monitoring of the River Marel*. It is the first commit on `main`, tagged `proposal`.
2. The Council returns a DOCX mandate and the Assembly an ODT file with amendments. Each is imported on its own branch from `proposal`. Files and authors are kept.
3. The secretary opens the negotiation on a branch called `compromise`. DocGit finds 11 points: one-sided changes, two real conflicts on numbers, one identical change on both sides, one added table row and one moved article.
4. Session 1 settles two points. The secretary commits with nine still open. Between sessions the Council sends a revised mandate and the chair tries an idea on a separate branch.
5. In session 2 the text shows which positions moved: the Council now asks for 45 days, up from 40. Silence as acceptance is parked, with the reason noted: it waits for the reporting period.
6. In session 3 the room sees one clause in large type with each position below it. The secretary tries “45 calendar days” privately, checks a note, then shows it to the room. The room accepts, and the secretary records the agreement with its condition. During the session the Council sends another mandate. Open points take its new numbers. Points already agreed keep their wording and show that the Council has moved.
7. The session is committed. The four-column table and a clean text with open points in square brackets go out that afternoon.
8. Months later someone asks why Article 5 says “calendar”. The answer is one click from the word: the session, the positions at the time and the note recorded with the commit.

Repeat it with a delegation that withdraws a concession, a file based on the wrong session, and a power cut during session 3.

### Second scenario: one document, two reviewers

A bilingual team agrees on a 30-day payment term in a DOCX proposal. The owner commits it, tags it `sent`, and sends the file to two reviewers. One reviewer moves the payment clause and changes 30 to 45. Another changes 30 to 60 and corrects a price in a table. A comment asks whether the term means calendar days.

1. The owner imports each returned file on its own branch, starting from `sent`. DocGit retains both originals and asks for the base if it cannot establish one.
2. The columns show the price correction with its row and column heading. Tracked changes isolate the changed numbers and link both ends of the moved clause. The tracks show both files leaving from `sent`.
3. The owner accepts the price and the move. DocGit surfaces the conflicting terms together with the original 30. It never silently chooses the most recent file.
4. The owner writes “45 calendar days”, resolves the comment and commits the merge. The history records both sources and the custom decision.
5. The owner exports a clean DOCX and a French comparison report. The recipient sees the approved text without internal notes. The owner can still open `sent` and inspect the discussion.

Repeat this one with a deleted anchor, an ambiguous duplicate clause and a restart halfway through review.

### Third scenario: a plan assembled from five contributions

1. A steering group writes the outline of a *Regional Climate Plan*. It is the first commit.
2. Transport, Housing, Energy, Finance and Nature each send a file. Some edited the outline. Others wrote a chapter of their own, with different headings. Each passage of a separate chapter is placed in the outline, and the coordinator confirms the places DocGit suggests.
3. The coordinator takes all five in. The tracks show five lines meeting in the joint text. The columns show that everyone wrote about buildings and energy, and that one chapter has a single source.
4. Three departments each added a sentence on solar power. The coordinator keeps all three, in order. On the number of homes to renovate, the three figures compete, and the point stays open.
5. Housing sends new figures. Only the points it touched change. The approved text on school yards stays.
6. A two-page version for the press is written on its own branch.
7. The final document goes out with a table that names the source of each passage.

The three scenarios are V1 release tests.

## 3. The writing experience

### Workspace

Open directly into the last workspace or a short welcome screen with **New**, **Open**, **Compare two files** and **Try a sample**. No account or project setup is required to start writing. An ordinary file can be edited directly. On first use of durable history, offer a local project, explain its location and retain the original file. Section 7 defines what Save does in each case.

| Surface | Default behavior |
|---|---|
| Document window | Centered readable column, generous margins, system typography for controls, document fonts for content, compact title bar with branch name and state |
| Toolbar | Styles, common emphasis, insert, comment and review. Put infrequent commands in menus and a searchable command palette |
| Left sidebar | Projects, working branches, received texts and the outline with its open points. Hiding it leaves only the page, with a few floating controls |
| Right inspector | Holds the points and the lens, and later comments. Opens for a selected comment, change or formatting detail. Closing it restores the writing width and caret |
| Comparison | Names the branches or commits compared, shows filters and the points still open, and offers a single view switcher |
| Focus mode | Shows the page alone. Every writing tool stays within reach and leaves while the person types. Escape restores the prior layout |

Use platform conventions for menus, shortcuts, window management, file dialogs, spelling and undo. On macOS, support the system menu bar, standard title-bar controls, light and dark appearances and reduced motion. Windows and Linux use their own conventions. Avoid persistent dashboards, a full ribbon and a visible revision graph during ordinary writing.

### Essential editing in V1

- **Text and styles.** Paragraphs, headings, quotes, code, emphasis, underline, strikethrough, font and size, all and small capitals, links, alignment, indentation, spacing, numbered and bulleted lists, and clear formatting. Prefer named styles in the toolbar.
- **Structure.** Navigate and reorder sections from the outline. Insert page breaks, footnotes, inline images with alternative text and simple tables. Edit rows, columns and cell content, with paragraphs, lists, colours, lines and vertical alignment in cells. Preserve links between footnote references and bodies.
- **Daily work.** Undo and redo, rich or plain paste, find and replace with case and whole-word options, word count, zoom, keyboard navigation, spelling where available, print and PDF output on desktop.
- **Reading.** Continuous view for writing and paginated preview for print. Expose paper size, orientation and margins in page settings. Identify missing fonts and substituted fonts before layout-sensitive export.
- **Recovery.** Distinguish saving, saved locally, unsaved and failed states in text. A failed write keeps the buffer open and offers retry or Save As. Detect external changes before overwriting and offer compare, reload with recovery copy, or save separately.

### Interface direction

Decided on 25 December 2026 ([decision record](decisions/0001-interface-direction.md)). The [final mockup](mockups/final.html) shows it with a negotiation and an assembled document, in English and French, in light and dark. The [four earlier studies](mockups/index.html) are kept for reference.

| Part | Behavior |
|---|---|
| Window | A document window with a sidebar. **Hiding the sidebar gives the writing screen:** the page alone, the branch name and Commit at the top, the views at the bottom. It works in every view |
| Views | Write, Changes, Columns, Tracks. The room screen sits apart, because it is shown to other people |
| Changes | Notes in the margin when the sidebar is shown. One card under the passage when it is hidden |
| Columns | The comparison table. Each version has a column and the last one is the final text. Nothing floats over the text |
| Tracks | The history as a railway map, oldest on the left. One line per branch, commits as stations, merges as interchanges. The selected station’s details sit under the map |
| Lens | A tab of the right inspector, beside the writing page. It shows one whole article as another source wrote it. No color effect, no movement of its own |
| Sources | Each has a letter and a color, used everywhere |

**Liquid Glass.** Follow [Apple’s guidance](https://developer.apple.com/design/human-interface-guidelines/materials): glass belongs to the controls that float above the document, never to the document itself, and glass is not stacked on glass. Respect the system setting for how clear or tinted glass is, and the Reduce Transparency and Increase Contrast settings. Browsers can only approximate the material, so the web prototype sets layout and behavior, and the Mac app sets the final look.

### Working in a session

- **Prepare.** Import the files received and take them in. Show what each source changed since its own last file, not only since the starting text.
- **Draft.** Text typed during a session is tracked against the last commit even when nobody turns tracking on. A session panel lists what was settled, edited and parked, and what remains open.
- **Settle in two steps.** Choosing or writing a wording makes it *proposed*. **Record agreement** makes it *provisionally agreed*, with an optional reason or condition. In an assembled document the same step is called **Approve**. A point can also be parked, with what it is waiting for. Everything short of that stays in square brackets. When several sources add text at the same place, several can be kept, in a chosen order.
- **Never infer consent.** Two parties asking for the same number is a match, not an agreement. A party that changed nothing has proposed no change, and may still object. DocGit says exactly that, and only a person records an agreement.
- **Keep what was agreed.** An agreement stores the exact words accepted and the commit they came from. When the party later sends something else, the agreement stands, the difference is shown, and a person decides whether to reopen the point. Reopening keeps the earlier record.
- **Show the room.** The room screen is a separate window for a second display. It shows one clause in large type, its status and the positions chosen for display. It is a published copy: the operator prepares in private, sees a preview, and nothing changes in the room until they choose **Show this to the room**. Private notes and file names are never part of it. Showing a wording does not record an agreement.
- **Close.** Commit the session with a message. Open points are part of the commit.
- **Circulate.** Export a clean text, a bracketed text, a column table or a report for each session.

A slip in front of a room cannot be taken back. A setting to remember, such as a pause button, is not enough: private is the default. Test the room screen for leaks as strictly as clean exports.

**Acceptance.** A first-time writer can open a file, change a heading, fix a table value, comment and save without opening history. Switching branches or views preserves selection, scroll position and undo history per branch during the session.

### At home on the Mac

The Mac app should feel like it shipped with the system. Each item below replaces something people do by hand today.

| macOS feature | Use in DocGit |
|---|---|
| Menu bar and shortcuts | Every command is in a menu, including **Branch** and **Session**. Save is ⌘S, Commit is ⌘⇧↩. In the text, ⌘↩ starts a new page |
| Windows and tabs | One window per project, tabs or side-by-side windows for two branches, full screen, restored on relaunch |
| Second display | The room screen opens on the projector by itself and never mirrors the operator’s window |
| Notifications | A folder the user chooses can be watched. A new file from a party gives a notification that opens the import sheet |
| Finder and Quick Look | Project files have an icon and a preview of the current text with its open points |
| Share menu and drag and drop | Send an export from the title bar. Drop a returned file on a branch to import it |
| Spotlight and Shortcuts | Off by default, because index entries could expose confidential text. After V1 |

Menus, windows and the second display belong to the Mac preview. The others may follow by V1.

## 4. Changes and saving follow Git

### What the user sees

DocGit uses Git’s words where they carry the idea, and explains each one in place at first use.

| Concept | In DocGit | Example |
|---|---|---|
| Source | A party or contributor whose files are received. Each has a branch | Council, Transport |
| Project | The repository: one document with all its branches, commits, imported files, discussions and settings | The River Marel agreement |
| Working copy | The text as it stands now on a branch. Saved continuously, not yet committed | Session 3 while it is running |
| Commit | A permanent, complete snapshot with author, date, message and parents. Created on purpose | “Session 2” |
| Branch | A named line of commits. Each party’s position is one, and so is any alternative someone wants to try | `council`, `assembly`, `chair-idea` |
| Merge | A commit with more than one parent, combining branches against their common ancestor | “Open the negotiation” |
| Open point | A difference that has not been settled. It is stored in the commit with all its alternatives | [30] [45] [60] days |
| Tag | A fixed name for a commit | `proposal`, `session-2` |
| Change | One difference found by comparing two commits. Computed, never typed by a person | 30 → 45 |
| Decision | What was chosen for a point: the exact words, their source, whether they are proposed or agreed, who recorded it, when, and the reason or condition | “45 calendar days”, agreed in session 3 if the reserve stays open |
| Suggestion | An edit a person proposes inside the text, awaiting a decision | A tracked insertion |

### Rules

1. **Saving and committing are separate.** The working copy is written within two seconds of a pause and at least every ten seconds during typing. **Save** makes sure it is written. **Commit** adds it to history. Nothing ever depends on the user remembering to commit.
2. **Choose what goes into a commit.** By default a commit takes every change. The user can leave some out, clause by clause, as with Git’s staging area. The list, the count of open points and the commit are built from the same candidate snapshot, so the preview is always what is saved. Private attempts that were not chosen never enter a commit.
3. **Each branch keeps its own working copy.** Switching branches never loses, mixes or blocks uncommitted work. Two branches can be open side by side, like Git worktrees. A second window on the same branch follows the first or is read-only.
4. **An imported file is a commit.** It goes on the source’s branch, with the original bytes, the declared author and the person who imported it. It records the version the file started from. Import changes only that branch. Taking the new text in is a second action, recorded as a merge (see Importing and Merging).
5. **Commits never change.** Restoring an old state adds a new commit. Undoing the latest commit or merge moves the branch back, as in Git. The move is logged and can itself be undone. V1 offers no rebase, no forced update and no editing of past commits. The one exception is a deliberate, permanent removal of sensitive text (section 10).
6. **Take one change from another branch** without merging the rest, as with cherry-pick. Its origin is kept.
7. **Ask any sentence where it comes from.** Select words to see the commit, party and session that introduced them, who recorded the agreement, the reason, and the alternatives at the time, as with blame. Show only commits the current text descends from. List the same clause on other branches separately, marked as not part of this text.
8. **A branch starts from the whole commit.** It takes the positions, decisions, parked points and discussion as they were then, not as they are today.
9. **Recover from mistakes.** Every movement of a branch is logged, so a deleted branch or a wrong restore can be undone for at least 90 days.
10. **Keep attribution honest.** Names are descriptive, not verified. Distinguish the author of a text from the person who committed it. Show “Unknown” when evidence is missing.

### How it is stored

This is a summary. The [architecture](ARCHITECTURE.md) gives the format, the rules and the measurements behind them.

The project database follows Git’s object model, because it already solves the hard parts: identical content is stored once, history cannot be altered unnoticed, and a branch costs almost nothing.

- **Objects are named by the hash of their content.** A *blob* holds a block of the document, an image or an original file. A *tree* lists the blocks of a section or of the document, with stable block identities and their order. A *commit* names one tree, its parents, author, committer, date and message.
- **Unchanged parts are shared.** Changing one clause in a 400-page text writes a new block, the trees above it and a commit. Everything else is reused.
- **Branches and tags are pointers.** They live in a small table of references with a log of every movement.
- **The working copy and the selection for the next commit** are stored beside the objects and written often.
- **A project is one file.** On a synthetic 150,000-word text with 500 commits it takes 18 MB, so V1 needs no packing. Objects that nothing refers to are removed only after the recovery period.
- **Reading checks the hash,** so damage is detected and reported.

DocGit departs from Git in three places, on purpose:

| Git | DocGit | Why |
|---|---|---|
| Compares lines of text | Compares sections, paragraphs, table cells, words and formatting | A line has no meaning in a formatted document |
| A conflict blocks the commit | A conflict becomes an open point and is committed with its alternatives | A session must be able to close with points unresolved |
| Treats a move as a deletion and an insertion | Gives each block a stable identity | Articles are moved and renumbered all the time |

Comments and decisions are versioned with the text. A decision holds the words it kept, never just “the Council’s text”. Private notes have a separate history, so a project can be shared without them and keep the same commits. They stay out of every export and out of the room screen.

Objects use Git’s own encoding, so a project can be exported to an ordinary Git repository with the same commits. Working with remote repositories stays outside V1.

- **Stay safe in synced folders.** People will put projects in iCloud Drive, OneDrive, Dropbox or a network share. Allow one writer at a time and detect a copy changed elsewhere. When a sync conflict creates a second copy, treat it as another branch, open both for comparison and never merge silently.
- **Keep projects portable.** Provide a documented backup and restore path including embedded assets. Before a storage upgrade, preserve a recoverable copy. A newer unsupported project opens safely or produces a clear compatibility message.

### Importing

Import is how most text enters DocGit, so it is part of the history model and not a file command.

| What arrives | What DocGit does |
|---|---|
| A returned copy of the document | Finds the version it started from, lists what the author changed, commits it on the source’s branch |
| A contribution written separately | Keeps it as received, then places each passage in the document. The user confirms the places |
| Several versions of one document | Makes one commit per file, in an order the user confirms. Dates found in files are shown as claims |
| The first document | Starts the project |

1. **The original is kept,** byte for byte, whatever DocGit manages to read.
2. **A returned file speaks only for what its author touched.** It is compared with the exact text that was sent. A passage left as it was sent is not a new demand, not a withdrawal and not an agreement.
3. **Changes the author did not mark are flagged.** A file with tracked changes can also contain silent ones.
4. **The starting version is shown with its evidence.** When two versions are equally likely, the user chooses before the import can go on.
5. **Nothing is guessed.** Duplicate clauses, uncertain matches and passages that still hold brackets are listed for an answer.
6. **Importing the same file twice** adds nothing. Importing an unchanged file reports that nothing changed.
7. **An import is all or nothing,** can be cancelled at any moment, and can be undone afterwards.
8. **Several files can wait in a list,** and be handled one by one.

**Acceptance.** Export a text with open points, save it in Word and in Writer without editing, and import it: zero changes. Change one clause with tracking on and another with tracking off: two changes, one flagged. Import a file based on session 1 after session 2: no agreement moves, and no change is reported that the author did not make.

### Merging

A source is taken in from the positions recorded at import. A working branch, such as an idea to try, is compared with the common ancestor in the commit graph. Show every difference as a point, with a preview of the result. A merge can take in more than one branch at once, and the order never changes the result.

Three ways of using a party’s text are recorded differently, and shown differently in the history:

| Action | Recorded as |
|---|---|
| Take a new mandate into the compromise, whatever is then accepted or refused | A merge commit, with the mandate as a second parent |
| Take one change and leave the rest for later | An ordinary commit, with a link to the source commit. The mandate stays listed as not taken in |
| Write a new wording inspired by a proposal | An ordinary commit. The proposals visible at the time are listed as context, not as the source |

Independent changes can be accepted together after a preview of the exact scope. For unrelated files, offer a two-way comparison and manual selection. Never infer a common ancestor solely from filenames or timestamps.

A returned file rarely says which version it came from. DocGit compares it with recorded exports. Do not add a hidden identifier to exported files for this purpose.

| Situation | Expected outcome |
|---|---|
| Identical edit on both sides | Include once, retain both origins |
| Changes to distinct paragraphs or independent cells | Propose both, allow either to be excluded |
| Different replacements of the same words | Record an open point with the base and every alternative. Offer an editable result |
| Delete versus edit, or removed row versus changed cell | Require a decision with the deleted context visible |
| Two parties rewrite overlapping words in different places or number | Group the changes that touch, and show each party’s full wording for that passage. Never pair them by order of appearance |
| Several sources add text at the same place | One point. Any number of the additions can be kept, in a chosen order |
| One side deletes, the other keeps | Show “no text” as an alternative of its own |
| Move plus edit | Apply the edit at the new location only if identity is unambiguous. Otherwise request review |
| Target branch changed during review | Keep decisions against pinned inputs, flag stale results and require revalidation before applying |

A merge can be committed with open points and continued in later commits. When a new mandate is taken in, points still open get its alternatives. Agreed points keep their exact words, and a person decides whether to reopen them. A clean export is refused while points are open, and a bracketed export is offered instead. Commits are atomic: after an interruption, recover either the prior state or the complete commit. Undoing a merge moves the branch back to where it was, and the merged text returns to the working copy. It is refused if the branch has moved on since.

## 5. Precise comments and review

Anchor a thread to a caret, text range, paragraph, image, table cell or specific change. Store the original version, quoted context and structural location so a reader can always inspect what prompted it. Allow replies, resolve, reopen, filter by author or status, and jump between open threads.

- Inserting text before a selection moves the anchor with the selection. Text inserted exactly outside either boundary stays outside. A uniquely identified moved paragraph carries its threads.
- If the subject is partly deleted, retain the surviving range and expose the original quote. If it disappears or matches several passages, put the thread in **Needs placement**, with a link to the original and a manual reattach action.
- A branch inherits the discussion visible at its starting point. Later replies and resolutions stay on that branch until they are merged. Merging preserves thread identity and flags divergent resolutions.
- Accepting an edit does not resolve its discussion. Rejecting a suggestion retains the decision and original context in project history. Internal notes are excluded from shared output by default.

**Acceptance.** Place a comment on the second occurrence of an identical phrase, move its section, edit the first occurrence and reopen the project. The comment follows the intended text or explicitly requests placement. Silent reassignment fails the test.

## 6. Comparison is the primary review tool

Start from two arbitrary files, any two commits, a branch and its last export, or two branches. Capture unsaved inputs as stable snapshots. Always label **From** and **To**. Swapping them reverses the interpretation of insertions and deletions and starts a separate decision set.

### Three forms of comparison

Every release offers all three, on the same set of changes and with the same selection.

1. **Tracked changes.** The convention people know. Insertions underlined, deletions struck, one color and one shape per party, moves linked at both ends. A clause changed by two parties shows both in place.
2. **Columns.** The four-column table used in EU trilogues. [Council documents](https://data.consilium.europa.eu/doc/document/ST-8538-2025-INIT/EN/pdf) show the convention. **The person decides what each column shows**: a branch, any commit, or a file, which becomes a branch. The first column is the source. Each of the others is compared with the source or with the column before it. They can be added, renamed, moved and removed.
   - **Rows.** Every passage of every version has a row, whether it changed or not. A row is a paragraph by default, or a whole article. Rows can be limited to the differences or to what is still to settle. A passage that is aligned badly can be put in another row by hand. An unchanged cell says so instead of repeating the text, and never reads “no objection”.
   - **Final text.** The last column starts from a version that the person chooses. It takes passages from any column, or words typed in it, and is committed on a new branch or on the one it starts from. No point has to be opened first.
   - **Marks.** Colours and strikethrough, or the bold italics of EU documents, chosen in the settings.
   - **Copies.** Word and PDF in landscape, with the columns and rows on screen, because delegations will ask for it.
3. **Lens.** Shows one whole article as another source wrote it, in the right inspector beside the writing page. It answers how a source reads in context, which a table of clauses cannot.

Everything can also be compared over time: any commit with any other, a party’s position with its previous one, or today’s text with the last session.

### Tracks: the history as a railway map

Tracks shows how versions relate, not how their words differ.

- One horizontal line per branch, named on the left, in the color of its source. Time runs from left to right.
- A commit is a station with its title, date, tag and number of open points. A merge is a larger, open station. The lines that meet there stay side by side until they join.
- A line leaves from the exact commit it started from. If the parent branch has moved on since, the line runs beside it.
- A dotted line links an imported file to the version its author had in front of them.
- A received text not yet taken in is marked, with **Take in** next to it. The working copy is a dotted station at the end.
- Selecting a station shows its details and its changes, with **Open this version**, **Compare with today**, **Add to the table** and **New branch**.
- On long histories, quiet stretches fold into one station that opens on request, and lines can be hidden. This is planned and not in the mockup.
- Stations are reachable by keyboard in time order, and the same history is available as a list for screen readers.

### One set of changes, several views

| View | Question it answers | Interaction |
|---|---|---|
| Inline markup | What exactly changed in this sentence? | Underline insertions, strike deletions, mark formatting separately and link both ends of a move. Expand a replacement to character detail |
| Side by side | How does the new wording read in context? | Align corresponding blocks, leave space for missing blocks, synchronize scrolling by section and allow independent scrolling |
| Change table | Which changes need a decision? | One row per logical change with section path, type, before, after, author, discussion and status. Sort, filter, expand context and jump to text |
| Lens | How does this article read in another source’s text? | Show one whole article beside the page, step through articles and switch source |
| Page comparison | Did the layout change? | Show paired page thumbnails and aligned rendered pages with a draggable divider or overlay. Highlight changed regions and distinguish reflow from content edits |

The overview must be useful even for Markdown without pages. Page comparison uses the same DocGit rendering settings on both sides, reports font substitutions and identifies unmatched pages. A paragraph flowing onto a new page must not become a deletion and insertion. Page highlighting navigates to underlying changes when available. Pure rendering differences carry no text acceptance action.

### Comparison behavior

- Match sections, paragraphs, lists, table rows and cells before comparing words. Use stable identities within a project. For unrelated files, use context and expose ambiguous matches. Treat a moved and edited block as a linked move with inspectable edits.
- Preserve meaningful numbers, signs, punctuation, accents, case and whitespace by default. Allow filters for formatting, whitespace, comments, author, section, change type and decision status. Show hidden counts and a one-action reset.
- Identify structural changes such as heading level, list nesting, link destination, image replacement and table shape. For a changed cell show the nearest row label, column heading and coordinates. Never rely on a page number alone.
- Keep the selected change, open discussion, decisions and filters when switching views. Provide previous, next, accept, reject, defer and undo by keyboard. A filtered bulk action previews its exact scope and excludes unresolved conflicts.
- Comparing is read-only until the user chooses **New branch from this review**. Start from the From version and apply selected changes from To. Preview dependencies, such as a cell edit requiring a new row. Preserve both inputs.
- Export a self-contained HTML report with version labels, direction, summary, before/after details and optional discussion. Show active exclusions and distinguish a filtered report from a complete one. Offer print/PDF. Warn that the report may reveal deleted text.

**Acceptance.** A fixture containing one moved section, one edited amount, one formatting change and one inserted row yields consistent logical changes across views. With formatting hidden, accepting all visible changes leaves formatting untouched. Equal inputs produce zero changes. Applying all supported changes to the source reproduces the destination’s supported content and structure.

## 7. Files and interoperability

The project retains richer history than exchange files. A window shows either an ordinary file or a project, and its title bar says which.

| Action | Editing an ordinary file | Working in a project |
|---|---|---|
| Save | Writes to that file after the same loss check as an export | Writes to the project. The original file is never touched |
| Autosave | Keeps recovery data only. The file changes when the user saves | Keeps the working copy durable |
| Comment | Stored as a native comment in DOCX and ODT. Markdown and TXT cannot hold one, so offer a project | Stored in the project |
| Commit, new branch, merge | Offers to create a project first | Available |
| Export | Writes a separate file | Writes a separate file and records the version and options used |

Creating a project copies the file into it. After that, changes reach the file only through Export. Say so when the project is created, and offer **Export to the original location** so the user does not have to find it again.

| V1 format | Read, edit and write commitment | Boundary |
|---|---|---|
| Word DOCX | Core styled text, lists, tables, links, inline images, footnotes, page breaks, basic comments and tracked text insertions/deletions | Complex fields, embedded objects, floating layout, nested revisions, tracked moves, tracked formatting and advanced section settings require preservation checks |
| LibreOffice Writer ODT | Same core editing subset, basic annotations and tracked text insertions/deletions | Validate independently in Writer. Flag unsupported styles, frames and revision constructs |
| Markdown MD | UTF-8, headings, paragraphs, emphasis, links, images, lists, quotes, fenced code and pipe tables. Offer source and rendered editing | Preserve untouched source where feasible, including front matter and line endings. Flag rich formatting that cannot be represented. Keep review history in the project |
| Plain text TXT | UTF-8 text import and export | Confirm formatting loss |
| PDF and HTML | Desktop print/PDF and comparison reports | No PDF editing or general HTML authoring |

**Moves in tracked exports.** V1 writes tracked insertions and deletions only. A section that DocGit shows as moved therefore leaves as a deletion and an insertion. State this in the export summary. On import, show a tracked move as a move when both ends are present, otherwise as a deletion and an insertion.

“LibreOffice formats” initially covers Writer’s ODT. Evaluate flat XML FODT and template OTT after the core round-trip tests pass. Legacy DOC, RTF and macro-enabled files are separate scope decisions.

### Fidelity contract

1. Inspect at import and keep the original bytes in the project. Classify unsupported elements as preserved, approximated or at risk. Link warnings to affected content where possible.
2. Preserve unsupported content unchanged when safe. If an edit would invalidate it, explain the consequence before export and offer a copy or cancellation. Never silently flatten revisions or discard a comment.
3. For tracked files, distinguish existing suggestions from differences introduced after import. A clean export requires a deliberate choice for pending suggestions. A review export may include supported tracked edits and selected comments, with a preflight summary of omissions.
4. Clean output excludes internal discussion, history, hidden deleted text and DocGit author metadata. Inspect generated packages for residual review data. Disclose any embedded content that cannot be inspected and block a guaranteed-clean export until addressed.
5. Keep a bilingual fixture set with native DOCX, ODT and Markdown examples. Test open → save → reopen and edit → export → reopen in the originating application. Compare text, structure, images, metadata and review state separately from pagination. Record tested application versions.

**Release gate.** No silent data loss on the agreed corpus. Every supported construct survives its round trip. Every known lossy conversion is disclosed before writing. A failed export leaves the previous file intact.

## 8. English, French and accessibility

English and French are release requirements for every public surface from the web prototype on, including sample projects, onboarding, menus, errors, recovery, help, download instructions and generated report labels.

- Start with the system language when supported, otherwise English. Offer a persistent language selector. Change interface language without closing a document or losing review state.
- Keep interface, proofing and report languages independent. Never translate user text, historical version names, comments or reviewer identities automatically. Store dates and numbers independently of display locale. Do not reinterpret a literal price in a table.
- Localize complete messages, plural forms, dates, numeric counts, typography and accessibility labels. Support accented input, dead keys, nonbreaking spaces and shortcuts on AZERTY and QWERTY. Provide menu alternatives for every shortcut.
- Meet WCAG 2.2 level AA for the interface, the web prototype and the HTML report. Record exceptions.
- Test full keyboard operation, logical focus return, screen-reader announcements for old and new wording, high contrast, 200% zoom and reduced motion. Pair color with symbols and text. Provide a navigable list equivalent to every visual comparison.

| English | Français |
|---|---|
| Branch | Branche |
| Commit (noun), commit (verb) | Commit, valider |
| Merge | Fusionner |
| Working copy | Copie de travail |
| Source | Source |
| Import documents | Importer des documents |
| Started from | Version de départ |
| Take in | Intégrer |
| Open point | Point ouvert |
| Proposed | Proposé |
| Parked | Réservé |
| Provisionally agreed | Accord provisoire |
| Record agreement | Acter l’accord |
| Approve, approved | Approuver, approuvé |
| Columns | Colonnes |
| Tracks | Pistes |
| Lens | Loupe |
| Track changes | Suivi des modifications |
| Compromise | Compromis |
| Show this to the room | Projeter en salle |
| Needs placement | À repositionner |

**Gate.** Run the same import, branch, comment, compare, merge, recover and export scenarios in both languages. Require complete message coverage and human review of French terminology. No clipped primary actions or untranslated fallback strings in a supported locale.

## 9. Platforms and distribution

### Step 1: web prototype

The first usable build is a web app deployed on Vercel. It is the quickest way to put the comparison views and the session workflow in front of people, on any computer, with nothing to install.

- It is a static site. Documents are opened, compared and stored in the browser and are not uploaded. Vercel serves the app, not the documents. It counts page views of the demo with Web Analytics, which receives nothing from a project. The desktop apps have no analytics.
- Projects persist in the browser’s own storage, using the same object model as the desktop app. Browsers may clear that storage, so say so, ask for persistent storage and offer **Download project** at every commit.
- Test with synthetic or public texts only until the storage and export tests pass. Say this in the prototype.
- Test current Safari, Firefox and Chromium. Publish file size limits and check them before processing.
- Include a bilingual sample negotiation that opens in one click, with a reset.

A hosted account, cloud storage and live collaboration are outside this prototype. It remains available afterwards as the public demo.

### Step 2: macOS

The Mac app follows once the web prototype has settled the workflow. It adds what a browser cannot do well: real Liquid Glass, native menus and shortcuts, a second window on a projector, files opened from the Finder and dependable local storage. It opens projects downloaded from the web prototype.

Start with Apple silicon. Early builds are direct downloads from GitHub Releases, signed ad hoc and not notarized. The download page and the release notes give first-launch instructions in both languages: try to open the app, then choose **Open Anyway** in System Settings, Privacy & Security, with a link to Apple’s guidance in [English](https://support.apple.com/en-us/102445) and [French](https://support.apple.com/fr-fr/102445). List version, architecture, minimum OS, checksum and known limits.

### Step 3: Windows and Linux

V1 includes both, with the same project format, comparison results and offline use. They follow their own platform’s look. Publish a tested OS and architecture matrix for each release.

## 10. Performance, reliability and technical direction

The [architecture](ARCHITECTURE.md) sets the technical choices: a shared Rust core for structure, history, import, comparison and merge, compiled to WebAssembly for the web, over one SQLite file per project. Validate it with actual multilingual files. The web prototype needs the web build first, so start there. Defer the desktop shell until after it. The shell decision weighs reuse of the web interface against real Liquid Glass: a web view can sit on native glass, but controls drawn inside the page only imitate it. Compare a web view shell with a native Swift interface over the same core.

Keep expensive parsing, comparison and pagination away from typing. Render visible content first, reuse unchanged data across branches and load history on demand. A long comparison must be cancellable without losing a review. Bound memory growth from decoded images and old snapshots.

### Proposed performance budgets

Use a release build on an 8 GB Apple silicon Mac as the initial reference. Define equivalent Windows and Linux reference machines before their first builds. Measure 30 runs per operation and report the 95th percentile. Include all application helper processes in memory measurements and record the measurement method per OS.

| Measure | Initial target |
|---|---|
| Cold launch to editable blank document | ≤ 1.5 s |
| Open standard document to first editable page | ≤ 2 s |
| Keystroke to visible text during background comparison | ≤ 50 ms |
| Compare two standard versions with 200 dispersed edits | ≤ 2 s for complete navigable results |
| Switch between branches already open | ≤ 200 ms |
| Desktop memory after settling | ≤ 150 MB blank, ≤ 300 MB standard document, ≤ 500 MB standard comparison |
| Large comparison | Progress within 500 ms, cancellation acknowledged within 250 ms, complete within 15 s |
| Web prototype after assets load | Sample editable within 2 s, standard comparison within 5 s on the reference Mac |

**Standard fixture.** 30,000 words, 100 sections, 20 tables, 10 inline images totaling 5 megapixels, 100 comments and 50 commits. **Large fixture.** 150,000 words, 100 tables, 1,000 comments, 500 commits, six positions and 2,000 edits. Pin identical inputs and fonts across benchmark runs. Test text-heavy and image-heavy variants separately.

Treat budgets as hypotheses until measured. The memory targets are the least certain: an app that uses the system web view pays for its helper processes before a document opens. Measure an empty shell first and reset the targets if they cannot be met. Track peak memory, settled memory and growth after 20 open/compare/close cycles. Investigate sustained growth even when a single run meets budget.

### Privacy and failure handling

- Desktop editing, history, comparison and merging work offline. No document text, filenames, comments or paths in analytics or crash reports by default. No automatic document upload.
- Treat files as untrusted. Bound decompression and resource use, block active content and external resource loading by default, and keep exported reports free of executable document content.
- Exercise interrupted writes, full disks, corrupted projects, missing assets and forced termination. Recover the most recent durable state and clearly identify anything that could not be restored.
- Projects are not encrypted by DocGit in V1. Say so in the help and point to the operating system’s disk encryption. Any update check is optional and sends no document or project information.
- Explain that history may retain deleted or sensitive material. Provide a clean copy workflow and a way to inspect what will leave the project. A person must also be able to remove a text from history for good. This is one operation, all or nothing. It covers commits, working copies, original files, the reference log, recovery copies and search indexes. Every later commit gets a new identity, so branches, tags and decisions that point to them are rewritten too, and a table of old and new identities is kept without the removed text. Show what will change first. Keep a visible record that something was removed, and say that exported files, backups and copies elsewhere are not affected.

## 11. Optional AI

Start with summaries linked to individual changes, lists of unresolved questions and proposed wording for a selected conflict. Keep deterministic comparison and manual review available throughout.

**Commit messages.** Propose a message for a commit or an import, written from the changes about to be committed, in the language of the document. The person can edit or ignore it. Nothing is committed without their action. The simple version needs no model and comes first: a message composed from the list of changes, such as “Moved Article 2, edited 1 passage”. It stays the default, and the fallback when no model is enabled.

Support separately enabled local models and remote APIs. Before remote use, show provider, scope and exact material to be sent. Never fall back from local to remote automatically. Keep credentials outside project files. What a model does is signed with its name, and changes nothing without the permission a person gave. Decisions on points and the deletion of a branch are confirmed each time. It can never remove history. Evaluate factual accuracy, source links, resource use and French quality before release.

**Bring your own agent, in V1.** The owner moved this forward on 26 December 2026. It is a conversation in the right pane with an agent that the person already has: Mistral Vibe, Codex or Antigravity. It can do what the person can do in the open project, from editing to merging, under one of three permissions: read only, ask before changes (the default) or make changes. It is off until a person agrees, and experimental until it is qualified. On 27 December 2026 the owner added Claude Code, which connects from its own window, and services with an API key such as Albert API, which also work on the web where the service accepts it. Correcting, rephrasing and defining from the right-click menu use Apple’s model on a Mac that has it, and otherwise the service, which the menu names. See [agent mode](AGENT_MODE.md). Proposals reviewed as one set, work in the comparison table, a briefing with sources and help with contributions are planned for [0.3.0](IMPLEMENTATION_PLAN.md#m5-a-better-agent). The rest of this section comes after V1.

**Project context.** Asked for by the owner on 28 December 2026 and built. A project holds documents to consult beside the text, converted to Markdown, which travel in its file and stay out of every version and export. People and agents search them. An agent, or Apple’s model on a Mac, writes an index with a summary of each one. Embeddings are left out for now, with the reasons in [project context](PROJECT_CONTEXT.md#embeddings).

## 12. Delivery and validation

| Milestone | Required outcome | Exit test |
|---|---|---|
| Feasibility | Validate block matching and comparison on real public texts, an unchanged round trip through Word and Writer, DOCX fidelity, and the core’s speed in the browser. Test the chosen interface with six sources and 200 points | Publish a fixture scorecard, measured budgets and unsupported cases. Five people, including a secretary, a chair and a delegate, complete the session task on a clickable mockup without coaching |
| Web prototype | Deployed on Vercel, bilingual. Writing, branches, commits, import of returned copies and separate contributions, merge with open points, the three forms of comparison, room screen. DOCX and Markdown import, DOCX and column table export within a declared subset | A tester who drafts for a living runs a mock session with two delegations, commits with open points, and resumes the next day. Another assembles a short plan from three files |
| Mac preview | The same scope as a Mac app, with native glass, second display and local projects | The same session runs offline on a projector. Projects move from the web prototype without loss |
| Review beta | ODT, comments and tracked exchange, up to six positions, reports, portable projects, Windows and Linux previews | The three scenarios pass in both languages |
| V1 | Complete desktop scope, accessible review, format matrix and performance checks | All release gates pass on declared platforms. Publish known limitations in both languages |
| Later | Shared projects and live collaboration, exchange with Git repositories, additional formats, local models | Prioritize using observed review failures and demand |

### How success will be measured

Use moderated tests with at least five English-speaking and five French-speaking participants per round, including people who have never used Git. Use consented test sessions and synthetic documents. Production telemetry is unnecessary for these measures. Five people per language will reveal common failures. They cannot prove a success rate, so read the thresholds below as release checks and not as statistics.

- In the first round on the web prototype, participants prepare and run the same mock session once in DocGit and once with their usual tool. Compare missed changes, time and confidence. Recruit people who draft or negotiate texts professionally.
- At least four of five participants in each language import two positions, settle a conflict, commit and find the earlier wording again.
- Given a clause, at least four of five can say who asked for each alternative and what changed since the previous session, within 30 seconds.
- Count wrong decisions as well as time: a point recorded as agreed that was not, or a party’s position misreported.
- During a mock session, an operator puts a new wording on the room screen within 20 seconds, with nothing private shown.
- At least four of five in each language find a changed amount in a 30,000-word document within 60 seconds and identify its prior value.
- Every participant can tell which version will be exported and whether internal comments are included before confirming.
- Automated fixtures show zero silent anchor misplacements, zero lost commits after interruption, zero changes attributed to a source that did not make them and zero undisclosed content loss.
- Reviewers can account for every seeded substantive edit, including changed numbers, moved clauses and deleted rows. Record missed changes separately from extra or incorrectly grouped changes.

### Decisions to revisit before V1

| Decision | Starting assumption | Evidence needed |
|---|---|---|
| Format priority | DOCX and ODT get the same core fidelity commitment | Representative files from intended users and independent round-trip results |
| History storage | One portable file per project, with explicit exports | Restore tests, project size over time, and whether people can tell Save, Commit and Export apart |
| Visual comparison | The lens first, rendered page comparison second | Whether people find changed wording, moves and layout defects faster in each view |
| Platform coverage | Web prototype, then Apple silicon, then Windows and Linux | Tester hardware, installation outcomes and measured performance |
| Web version after the Mac app | Stays as the public demo, with downloadable projects | Whether people keep using it for real work |

**Definition of done.** A writer can return from several conflicting files to one explainable final document, inspect any decision in context, reopen the project offline and share a clean result in the recipient’s format. The same workflow is understandable in English and French without learning Git.

## 13. Decisions needed from the owner

### Settled

| ID | Question | Answer |
|---|---|---|
| D1 | Which interface direction? | Folio, with the writing screen of Lens when the sidebar is hidden, the railway map of the history as Tracks in place of Flow, and a calmer lens. Decided by the owner on 25 December 2026 ([record](decisions/0001-interface-direction.md)) |
| D5 | What is a project, technically? | One SQLite file holding objects in Git’s encoding, with SHA-256 ([architecture](ARCHITECTURE.md)). A technical choice, reopened only if the browser tests in phase 00 fail |

### Open

The “until decided” column says what the documents assume meanwhile. D2 should be answered before phase 01 of the [first plan](archive/PLAN_TO_0.2.md).

| ID | Question | Recommendation | Until decided |
|---|---|---|---|
| D2 | Do users see the words *branch* and *commit*? | Yes. They are precise, short and close to the French usage. Explain them in place, and test this in the first session with people who do not know Git | The mockup uses them |
| D3 | How many sources must one comparison hold? | Two in the prototype, six by V1. The mockup shows five, with a column picker | Two, then six |
| D4 | Must V1 include page comparison? It needs a page layout engine that behaves alike on three systems | Release V1 without it if it is the last item open. Keep print and PDF | V1 includes it |
| D6 | Native Swift interface or a web view on the Mac? | Decide after the web prototype, with one screen built both ways. The core serves both | [A native window around the web view](decisions/0002-mac-shell.md). The trial of a native screen was removed before 0.1.0 |

## 14. Requirements by release

Use these IDs in issues, tests and release checklists. The section text defines the requirement. “Part” means a declared subset.

| ID | Requirement | Section | Web | Mac | Beta | V1 |
|---|---|---|---|---|---|---|
| R01 | Branches, commits, tags and history | 4 | Yes | Yes | Yes | Yes |
| R02 | Content-addressed storage with integrity checks | 4 | Yes | Yes | Yes | Yes |
| R03 | Merge with open points kept across commits | 4 | Yes | Yes | Yes | Yes |
| R04 | Working copy, autosave and recovery | 3, 4 | Part | Yes | Yes | Yes |
| R05 | Choose changes for a commit, take one change from a branch | 4 | No | Part | Yes | Yes |
| R06 | Origin of any sentence | 4 | Part | Yes | Yes | Yes |
| R07 | Tracked changes view | 6 | Yes | Yes | Yes | Yes |
| R08 | Columns view | 6 | Yes | Yes | Yes | Yes |
| R09 | Tracks view (railway map of the history), and the lens beside the writing page | 3, 6 | Yes | Yes | Yes | Yes |
| R10 | What moved since a session | 3, 6 | Yes | Yes | Yes | Yes |
| R11 | Session panel, and points proposed, parked or agreed with a reason | 3 | Yes | Yes | Yes | Yes |
| R12 | Room screen that shows only published wording | 3 | Yes | Yes | Yes | Yes |
| R13 | Up to six sources (D3) | 2, 6 | No | No | Yes | Yes |
| R14 | Essential editing checklist | 3 | Part | Part | Yes | Yes |
| R15 | Edit and save an ordinary file safely | 3, 7 | No | Yes | Yes | Yes |
| R16 | Anchored comments and Needs placement | 5 | No | Part | Yes | Yes |
| R17 | Markdown exchange | 7 | Part | Part | Yes | Yes |
| R18 | DOCX exchange, reading tracked insertions and deletions | 7 | Part | Part | Yes | Yes |
| R19 | ODT exchange | 7 | No | No | Yes | Yes |
| R20 | Export of clean, bracketed and column texts | 3, 6, 7 | Part | Yes | Yes | Yes |
| R21 | Suggestions inside the text | 4 | No | No | Yes | Yes |
| R22 | Page comparison (D4) | 6 | No | No | Part | Yes |
| R23 | English and French throughout | 8 | Yes | Yes | Yes | Yes |
| R24 | Keyboard, screen reader and WCAG 2.2 AA | 8 | Part | Part | Part | Yes |
| R25 | macOS on Apple silicon, with native integration | 3, 9 | No | Yes | Yes | Yes |
| R26 | Windows and Linux | 9 | No | No | Part | Yes |
| R27 | Portable projects, backup and safe synced folders | 4 | Part | Yes | Yes | Yes |
| R28 | Performance budgets | 10 | Part | Part | Part | Yes |
| R29 | Local processing and hostile file handling | 10 | Yes | Yes | Yes | Yes |
| R30 | Permanent removal of a text from history | 10 | No | No | Yes | Yes |
| R31 | Import a returned copy: starting version with evidence, only touched passages, unmarked changes flagged | 4 | Yes | Yes | Yes | Yes |
| R32 | Import a separate contribution and place its passages | 4 | Yes | Yes | Yes | Yes |
| R33 | Import a series of versions as history | 4 | No | No | Yes | Yes |
| R34 | Keep several additions at one place, in order | 3, 4 | Yes | Yes | Yes | Yes |
| R35 | Export the project to an ordinary Git repository | 4 | No | No | Yes | Yes |
