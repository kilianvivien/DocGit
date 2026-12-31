# DocGit architecture

**Status:** technical decisions for the web prototype and the Mac app, 25 December 2026. The [history store](DEVELOPMENT.md#history-store), its browser storage, the history map, block matching, the [structured editor](DEVELOPMENT.md#the-editor) and the [import of returned Word documents](DEVELOPMENT.md#word-documents) exist as a first version. The rest is not built.
The [PRD](PRD.md) says what DocGit does. This document says how. The [implementation plan](IMPLEMENTATION_PLAN.md) says in what order.

Each choice below is made, not listed as an option. [Section 11](#11-what-is-proven-and-what-is-not) separates what has been tested from what a prototype must still prove.

## 1. Decisions

| Subject | Choice | Main reason |
|---|---|---|
| History model | Git’s objects and commits, in Git’s own encoding, with SHA-256 | Known to work, and `git fsck` can check our output |
| Implementation | A small store of our own. Git itself is used only in tests | We need three object types and no network. A full Git library adds weight in the browser |
| Project container | One SQLite file, `.docgit` | One file to copy and send, with atomic writes |
| Unit of history | The block: a paragraph, heading, list item, table cell, image or footnote | Parties change clauses, not lines |
| Block identity | A random ID given once and never derived from content | Text can change or move and still be the same clause |
| Received files | A commit on the source’s branch, compared with the exact text that was sent | Comparing with anything else invents changes ([section 5](#5-importing-documents)) |
| Open points | Ordinary files in the commit’s tree | They are saved, compared and exported like the text |
| Shared core | Rust, compiled to WebAssembly in the browser and native on desktop | One engine for storage, comparison, merge and file formats |
| Editor | ProseMirror owns the text being typed. The core receives changed blocks | Typing never waits for the core |
| Browser storage | The same SQLite file, in the origin private file system | The same format everywhere, so a project moves by copying it |

Considered and set aside: **gitoxide or libgit2** (more than we need, and the store is a few hundred lines), **a folder of files** (people move one file and forget another), **CRDTs such as Yjs or Automerge** (they merge simultaneous typing automatically, and DocGit must never merge positions by itself). A CRDT can be added inside a working copy if live co-editing comes later.

## 2. Parts

```
 Editor and views (TypeScript)        write, changes, columns, tracks, lens, room
        │  changed blocks ▲ points, comparisons
        ▼                 │
 Core (Rust)   import · match · compare · merge · points · export      no screen, no disk
        │
        ▼
 Store         objects, references, operations, working copies          knows nothing about documents
        │
        ▼
 Host          SQLite, files, windows:  browser worker │ Mac │ Windows, Linux
```

The core is a set of pure functions over immutable inputs. Given the same commits, it returns the same result on every platform. In the browser the core and SQLite run in one worker, so the page stays responsive.

### Desktop host

[One host in Rust](../desktop/src/lib.rs) serves every desktop system. It answers the same JSON requests as the browser’s worker, plus those for files. The [Mac app](../mac/Sources) calls it through a [small C interface](../desktop/src/abi.rs). [One app](../desktop/src/bin/docgit/main.rs) for Linux and Windows links it directly. These shells own windows, dialogs, menus and the room screen, and nothing about documents.

- **The page never names a path.** When it needs one, the host answers with a question, the shell opens the system’s dialog, and the host gets the person’s choice. The page loads nothing from outside the app and has no network access.
- **One window per project, one writer per file.** The host holds SQLite’s exclusive lock while a project is open. The lock and the journal are gone once it is closed.
- **A replaced file is never overwritten.** The host compares the file with the one it opened before each request. If another one took its place, it writes its own version to a new file beside it and tells the page. If it cannot, it stops saving to that project.
- **Ordinary files** are edited in a draft inside the application’s folder. Saving writes a new file, reads it again, compares the text and only then replaces the old one, which is kept beside it the first time. A change made by another program meanwhile is announced before saving.
- **The room** is a separate web view with scripts turned off. It receives a finished copy.
- **An agent** is a program of the person that the host starts for one conversation. It reaches the project only through tools that the page runs, over a local server with a token. [Agent mode](AGENT_MODE.md#how-it-is-connected) has the drawing.
- **Watched folders** are looked at every two seconds. A file is offered once its size and date have stayed the same for two looks.

## 3. What a project file contains

### Tables

```sql
object    (id BLOB PRIMARY KEY, kind TEXT, size INTEGER, data BLOB)   -- Git encoding, zlib
ref       (name TEXT PRIMARY KEY, target BLOB)                        -- branches, tags, side references
operation (id INTEGER PRIMARY KEY, time TEXT, kind TEXT, who TEXT)    -- one row per action of the user
ref_log   (operation INTEGER, name TEXT, before BLOB, after BLOB)
working   (branch TEXT, path TEXT, data BLOB, PRIMARY KEY (branch, path))  -- edits not committed yet. No data: deleted
excluded  (branch TEXT, item TEXT, PRIMARY KEY (branch, item))        -- left out of the next commit
cache     (key TEXT PRIMARY KEY, value BLOB)                          -- can be calculated again, except the key `table`
```

The key `table` of `cache` holds the arrangement of the [comparison table](#the-comparison-table) and the choices not committed yet. It stands there so that the file keeps its schema version and 0.1.0 can still open it.

`object` is a normal rowid table: the same data took twice the space in a `WITHOUT ROWID` table. The file carries an application ID and a schema version. A newer version than the app knows opens read-only or is refused, and is never rewritten.

### The tree of a commit

```
docgit.json               format version, language, title
outline                   section IDs, in order
sections/<id>             heading, level, block IDs in order. Its ID is that of its heading
blocks/<xx>/<id>          one block. xx is the first two characters of its ID
points/<id>.<facet>       starting blocks, alternatives by source and conflicting decisions
points/sources            last commit taken from each source, including withdrawals
page                      paper, margins, header and footer, only when not the usual ones
decisions/<id>.<facet>    state, source, words, who, when, reason
positions/<id>.<facet>    on a source’s branch only: what this source asks for
comments/<id>             one discussion or suggestion
assets/<hash>             images
import/                   on an import commit only: record.json and the original file
```

**A block** is UTF-8 text: a JSON line with its kind, style and properties, then its text. Marks are ranges in the JSON line, counted in characters: `"marks":[[8,16,"strong"]]`. A mark with a value holds it in its name, such as `size:36` in half points, `color:#b3261e`, `highlight:yellow` or `font:Arial`. Alignment, a page break before the block, indentation, spacing, the way a number counts and the cells that a cell covers are properties of the JSON line, written only when they are set, so earlier blocks keep their hashes. A version of DocGit that does not know a mark refuses the block and keeps it. A picture is a block without text whose line names its file in `assets/`, its size and its description. The hash is the file’s own Git blob ID, so the same picture is stored once. A table cell lists its pictures in its own line, and the page setup lists those of the header and footer. Alpha 2 and earlier versions do not know these two, and drop them when they change that cell or the page setup. So are the IDs of its footnotes and, for a table, of its cells, which are blocks too. A footnote holds its place in the text with U+FFFC, and a line break is U+2028. Keys are sorted, line ends are LF, and the user’s characters are kept exactly, without Unicode normalization. The same block always gives the same hash.

**Moving an article** rewrites `outline` and nothing else. The article’s own files do not change, so an ordinary Git client shows one moved line and not a rewritten article.

**Folders by ID prefix matter.** On the PRD’s large fixture, with 500 commits, one flat folder of blocks gives a 144 MB project. Prefix folders give 18 MB. No packing step is planned for V1.

### Commits

An ordinary Git commit. The author is the source of the text, the committer is the person who recorded it, and the message is theirs. Email fields stay empty. Trailers carry what DocGit needs to know:

```
DocGit-Kind: import | session | take-in | pick | restore
DocGit-Taken: <commit>          one line for each source commit taken in
DocGit-Picked: <commit> <block> for a single change
```

### Side references

Three things must not be part of the text, so they are not in its tree:

- `refs/docgit/private` holds private notes, with a history of their own. An exported project can leave them out **without changing one commit hash**. In the main tree, removing them would change every commit.
- `refs/docgit/exports` holds a receipt for each exported file: the commit, the options, the hash of the file, and the text exactly as it was written, block by block. For a copy with tracked changes, it also has the version they start from, their author and their date. Imports depend on it.
- `refs/docgit/context` holds the [context documents](PROJECT_CONTEXT.md) as Markdown, with their index. It is one commit without parents, replaced at each change. The undo log remembers the one before. Older versions ignore the reference, and their cleanup keeps what it points to. A Git export leaves it out.

## 4. Points, positions and decisions

| Term | Meaning |
|---|---|
| Facet | What can differ in a block: `text`, `presence`, `place` or `style` |
| Position | What one source asks for, for one facet of one block. Stored on the source’s branch |
| Point | One facet of one block where at least one source asks for something other than the starting text. Holds the starting text and every alternative |
| Decision | The words kept, as content and not as a reference to a source |

**One point per block and facet.** Two parties who rewrite overlapping words are never mispaired, because each full wording is stored and the interface marks the words that differ. The cost is that two separate disputes in one long paragraph are settled together. The user can split the paragraph. Smaller points can come later without changing old commits.

**While a point is open or parked,** the file in `blocks/` holds the starting text, and the point holds the alternatives. Once a wording is proposed or settled, `blocks/` holds that wording. A commit is therefore complete by itself: a branch started from session 1 has the positions of session 1.

**States.** Open, proposed, parked or settled. “Provisionally agreed” and “Approved” are two labels for *settled*, one for negotiations and one for assembled documents. The model is the same.

**Several alternatives can be kept.** For additions at the same place, a decision holds an ordered list. Contributions to a plan often complete each other.

**Rules that never bend**

1. Importing, comparing and taking in never create, change or remove a decision. Only an action by a person does. Merging a working branch carries its decisions over unchanged. Code that has no reason to write a decision does not receive the means to.
2. A decision holds its own words. When its source asks for something else later, the decision stays and is flagged.
3. An alternative disappears only when its own source withdraws it.
4. Taking sources in gives the same result in any order.

## 5. Importing documents

An import never changes the working text. It creates a commit on the source’s branch. Taking that commit in is a second action.

```
receive → keep the original → read → find the source and starting version → match blocks
        → find what was touched → review → commit on the source’s branch        (later) → take in
```

Everything up to **commit** is a draft. Cancelling leaves no trace, and the final step is one transaction.

### Four kinds of import

| Kind | Example | Result |
|---|---|---|
| Returned copy | The Council sends back the text with its changes | One commit on `council` |
| Separate contribution | The transport department writes its own chapter | Two commits: the document as received, then the same passages placed in the outline |
| Several versions | `v1.docx`, `v2.docx`, `v3-FINAL.docx` | One commit for each file, in an order the user confirms |
| First document | The text that starts the project | The first commit on `main` |

DocGit suggests the kind. The user can change it. A file already imported is recognized by its hash and not imported twice.

### Finding the starting version

Evidence is tried in this order, and the reason is shown:

1. The file is identical to an exported file. Then it brings no change.
2. With its tracked changes rejected, its text is that of an export. This is near certain.
3. Its blocks match one export better than all others.
4. Two exports match equally well, or none does well enough. The user chooses. The commit button stays off until they do.

Our own tracked changes come back with the file. They carry the author and the second written in the receipt, so they are recognized even when their words were edited around them, and are not credited to the reviewer. A suggestion that is still pending in the file was neither accepted nor refused, and counts as unchanged.

Reading is compared with the *text in the receipt*, read back by the same reader. Differences caused by Word or Writer saving the file therefore disappear, because both sides went through the same path.

### What did the author touch?

A returned file contains the whole text, but its author only speaks for the passages they changed.

```
touched   = blocks where the returned text differs from the text that was sent
positions = the source’s earlier positions, replaced for the touched blocks only
```

Suppose the Council had asked for 45 days. It receives the session 2 text, which says “[30] [45] [60] days”, and changes something else. A plain comparison with the Council’s last file reports the brackets as a new demand. Compared with what was sent, there is one change, and the Council still asks for 45.

- **Untouched is not agreement.** The position is unchanged, and the record says the passage was left as sent.
- **Restoring the original wording is a withdrawal,** and is recorded as one.
- **Brackets still present in a touched passage** are not guessed at. The passage waits for an answer.
- **Changes the author did not mark** are found by comparing the file, with its tracked changes rejected, with the text sent. They are flagged in the review.

### Parents of an import commit

The first parent is the source’s previous commit. The second is the version the file started from, unless it is already an ancestor. Tracks draws this link as a dotted line, so everyone sees what the author had in front of them.

Git’s merge base is not used to work out positions. A file based on session 1 that arrives after session 2 gives Git **two** equally good common ancestors. The recorded starting version leaves no doubt.

### Matching blocks

Blocks of a file have no IDs, so they are matched with the version it started from:

1. Identical blocks that occur once on each side.
2. Between those anchors, blocks in the same order that are similar enough.
3. Among the rest, similar blocks elsewhere. These are moves.
4. A block between two neighbours that stood side by side, and that resembles nothing left, is new.
5. Duplicates and weak matches are ambiguous. They are listed for the user, and each gets a new ID if left unanswered.

A wrong match found later is corrected by a new commit that says two IDs are the same block. Old commits are not rewritten.

For a separate contribution, headings and content suggest a chapter for each passage. A passage already in the text, word for word, is recognized. The user confirms the others or leaves them out. What is left out stays in the original file.

### The record

`import/record.json` keeps the file name, its hash, the declared source and date, who imported it, the starting version and the reason for it, the reader’s version, the matches a person made, the unmarked changes, and everything that could not be read. The original file sits beside it, byte for byte. Both belong to the import commit only: the working copy does not show them, and the next commit and a restore leave them out.

## 6. Taking in, merging and picking

**Taking in a source** updates its alternatives from `positions/`, creates or closes points, and leaves decisions alone. The commit has the source’s commit as an extra parent, whatever is accepted afterwards.

**Merging a working branch,** such as `chair-idea`, is a three-way merge for each block and facet against the common ancestor:

| Case | Result |
|---|---|
| Only one side changed | Take it |
| Both made the same change | Take it once, keep both origins |
| Both changed it differently | An open point with both |
| One deleted, one edited | An open point where one alternative is “no text” |
| One moved, one edited | Both apply: they are different facets |
| Both have points on the block | Join the alternatives. For one source, the later commit on its branch wins |
| Different decisions | The point opens again. Both decisions are listed |
| Several common ancestors that disagree on this block | An open point. No attempt to build a virtual ancestor |

**Picking** copies one block from another commit and records where it came from. It adds no parent.

## 7. Comparing words

The comparison works on tokens: words, numbers with their separators and signs, punctuation, and spaces that carry meaning. Punctuation is a token of its own. Without that, adding “, social housing first” also marks the word before the comma as changed.

Words are split by the Unicode rules (UAX #29), with exceptions for French elisions and for numbers such as `1 145 000`, `1,145,000` and `n° 12`. Changes separated only by a space or a very common word are joined, so a rewritten phrase does not become confetti.

To show several versions together, each is compared with the starting text. Changes that touch are grouped, and each group shows every version’s words for that passage. Changes, columns and the lens all use these groups, so they cannot disagree.

### The comparison table

[`src/table.rs`](../src/table.rs) answers four questions and stores no text of its own:

- **Rows.** Each column names a version. Its passages are aligned with those of the first column: first by the person’s own choice, then by identical words that occur once on each side, then by a shared ID when the words are akin, then by the same matching as for a received file. What is left has a row of its own, after the passage it follows.
- **Words** of a passage as changes from another one, with the comparison above.
- **Final text.** It starts from one commit and changes only the passages that were chosen. A choice that no longer fits the version it was made on is refused.
- **Copies** in Word and PDF, from the same rows as the screen.

The arrangement is saved with the project and is never part of a commit, a Git export or the room. Permanent removal reads it too. A file dropped on the table becomes a branch from the source’s commit, with its original kept.

Formatting is compared apart from words. Results are cached by the pair of block hashes and can always be recomputed.

## 8. Working copy and commits

ProseMirror holds the text being typed. Every block node carries its ID. The page uses `content-visibility: auto` on top-level blocks: laying out all 6,000 blocks on each key press takes more than twice the typing budget.

- **Marks on the page.** ProseMirror looks through every mark for each block. With thousands of both, that alone exceeds the budget, so the editor finds the marks of a block by its place.
- **Changes since the last commit** come from the core with every save, so nothing has to be turned on. The page marks the blocks and, when asked, the words.
- **IDs.** When a paragraph is split, the first part keeps the ID and the second gets a new one. When two are joined, the first ID stays. Pasted blocks always get new IDs. A plugin checks after every edit that no ID is missing or used twice.
- **Open points** appear in the text as units that cannot be edited letter by letter. They change through a choice or a new wording.
- **Saving.** Changed blocks go to the core in batches, are converted by one pure function, and are written to `working`. This happens within two seconds of a pause, and at least every ten seconds while typing.
- **Undo** belongs to the editor, for each branch. Undoing an import, a merge or a branch deletion is a new operation that restores the earlier references. The uncommitted text of a deleted branch is kept in `working` under `deleted:<operation>:<branch>`, which cannot be a branch name. Undoing a commit returns its changes to the working copy.

**Committing** builds one candidate tree from the last commit, the working copy and the exclusions. The preview, the count of open points and the commit all come from that tree. Then, in one transaction: write the objects, compare the branch with the value it had when the preview was made, move it, log the operation, and clear what was committed. If the branch has moved, nothing is written.

## 9. The file on disk

- **Browser.** SQLite’s official WebAssembly build with its [`opfs-sahpool` storage](https://sqlite.org/wasm/doc/trunk/persistence.md), in a worker. It needs no special server headers, which suits static hosting. It allows one connection, so one tab writes and other tabs are told so. SQLite documents a locking bug in versions before 3.54: use 3.54 or later.
- **Desktop.** The same file, opened with a rollback journal and full synchronization to disk. Write-ahead logging is faster, but it leaves extra files beside the project and [does not work on network drives](https://www.sqlite.org/wal.html).
- **Synced folders.** Two computers cannot safely write one file through iCloud Drive or Dropbox, and no database setting changes that. DocGit keeps one writer, notices when the file was replaced, and saves its own copy beside it.
- **Conflicting copies** are where this model pays off. [Joining a second copy](../src/store/join.rs) adds its missing objects and shows its branches beside ours, under another name when theirs is taken. Uncommitted text comes along. Nothing is overwritten or merged, and the whole is one operation that can be undone. A branch that has nothing new is left out, so joining twice adds nothing. The records of exports of both copies are kept. The log of actions and the deleted branches of the other copy are not brought. Joining is refused when the two share no commit, when masking records differ (even for drafts) or either copy still holds a rewritten commit, and when the other copy has a newer format.
- **Storage versions.** A newer format opens read-only and is never rewritten. An older one has [steps](../src/store/sql.rs) to the current tables. The desktop apps first write a copy beside the project, “(before upgrade)”, and read it back. All steps then run in one transaction, which ends by checking the tables. Without the copy, or after a failed step, the project opens read-only as it was. There is one format so far, so a [test](../src/store/sqlite.rs) plays a second one. The browser opens an older project read-only, and has to keep a copy the same way before the first real step is added.
- **Integrity.** Every object is checked against its hash when read. A damaged object is reported with the commits that need it.
- **Removing a text or a passage** rewrites commits, working copies, references and the undo log in one SQLite transaction. For a passage, every wording it ever had goes. A random operation ID and a map of old to new commit IDs survive. The preview names what else is deleted: embedded originals and unused objects. SQLite rebuilds the file after the commit and reports a failure separately. See [how it is checked](DEVELOPMENT.md#permanent-removal-experiment).

### Export to Git

Objects are already in Git’s encoding, so export copies them. Branches, tags and hashes stay the same in a SHA-256 repository. Support is recent: [GitHub opened SHA-256 repositories as a public preview in December 2026](https://blog.github.com/changelog/2026-12-03-sha-256-git-repositories-are-now-in-public-preview/). For a host that only accepts SHA-1, export rewrites the hashes and notes each original in its commit. Exchange with a remote repository stays outside V1.

## 10. Document formats

Readers and writers live in the core. Each reader returns blocks, a list of what it could not represent, and two texts when the file has tracked changes: one with them accepted, one with them rejected.

**For DOCX, the steps below are built on `feature/0.3.0`**, in [`reuse.rs`](../src/formats/reuse.rs) and [`export.rs`](../src/formats/export.rs), from the document the project began with. ODT copies are still written from nothing.

**DOCX and ODT are zipped XML, and most of what they hold is not text.** To avoid damaging what DocGit does not understand:

1. Keep the received package. Each block remembers which part of the XML it came from.
2. On export, start from the package of the first document or of a template the user picks. Its styles, headers and page settings are reused.
3. A block that has not changed since that package was read is written back with its original XML. Only changed blocks are generated.
4. A block from another file is generated with the styles of the target. Its own XML may refer to things the target does not have.

**Only listed elements and attributes pass** from the original. Comments, authors, tracked and hidden words, custom data, session IDs and unused styles stay behind. A passage that holds something else, such as an unsupported drawing or an automatic date, is made anew. So is one that reads differently in the finished copy. After three such rounds, the copy is written without the original. `rehearse` in [`project.rs`](../src/project.rs) counts what is kept, for the export dialog.

**Marked objects.** A block of kind `object` has an `object` value of `equation`, `box`, `drawing` or `embedded`. Its words are the block text. Only a supported object has an `xml` field, the Git blob ID of a self-contained fragment under `assets/`. The [filter](../src/formats/objects.rs) reads the fragment again before writing it. Both the filtered bytes and the readable words must agree. XML with external dependencies cannot travel with the block. When a returned line replaces an object with different words, the old XML is detached. A choice between two objects in a review concerns the whole block.

**References stay live while their place is in the copy.** Untouched passages keep `REF`, `PAGEREF` and `NOTEREF` fields, links inside the text and the numbers of figures. Bookmarks get new names, because their own can hold those of people. Only those that a kept reference uses stay. A bookmark around a whole paragraph follows its new words, and one around a part of it goes when that paragraph is edited. The parts of a reference wait in the text until the copy is complete: `settle` then writes them, or only their words when the place is missing. The export dialog names that loss.

**A template lends only its look.** The person picks a Word file in the export dialog. The copy takes its styles, lists, theme, headers, margins and settings, through the same list, and none of its words. Sizes, fonts and spaces set in DocGit are left out, and so are colours and capitals in headings. A header of the project stays when the template has none. Headings follow the numbers of the template when they count as in DocGit, and otherwise keep those of DocGit. The finished copy must read with the same words, structure, links, notes and emphasis, or nothing is written. The template is not stored. The receipt says that there was one, so that the review of the returned file compares words, notes and tables, but not the look.

Every export is read again before it is saved. If the text differs from the intended one, the export fails and the old file stays. The receipt comes from this second reading.

Limits on unzipped size, XML depth and image size apply before parsing. External entities and links are never loaded.

## 11. What is proven and what is not

The [experiments](experiments) can be rerun following the [development guide](DEVELOPMENT.md).

| Claim | Status |
|---|---|
| Git accepts our tree layout | **Tested.** `git fsck --strict` passes on 501 commits, in SHA-256 and SHA-1 |
| The large fixture stays small | **Tested** with synthetic text: 6,000 blocks, 500 commits of 12 edits, 18 MB |
| Commits are fast | **Tested natively:** 2.4 ms at the 95th percentile on an M4 Pro, for storage alone. The browser and slower machines are not measured |
| Comparing with the text sent avoids false changes | **Tested** on a model: the plain comparison reports 2 changes where 1 is real |
| Order does not matter, agreements survive, nothing is lost | **Tested** on a model: 3,000 random cases with six sources |
| Git’s merge base can be ambiguous here | **Tested** with Git: two ancestors for a late file |
| The starting version can be found from content | **Partly.** 400 random files: 288 found, 112 ties, no wrong answer. Real documents will be harder |
| Block matching on real texts, in English and French | **Partly.** [Five published revisions](DEVELOPMENT.md#matching-published-agreements) gave no wrong match without a flag, but heavy rewrites need more than 5% of blocks reviewed. Near-twins can still mislead. The highest remaining risk |
| Word and Writer keep text stable through a save | **Partly.** Writer preserved the checked text in 20 synthetic DOCX files and five edited copies. Word remains untested |
| Rust and SQLite in a browser worker, size and speed | **Partly.** [Storage benchmark](DEVELOPMENT.md#browser-storage-benchmark) passed the initial budgets in Chromium and Firefox on Linux. Safari remains untested |
| ProseMirror with 6,000 blocks and accents | **Partly.** [48 ms at the 95th percentile](DEVELOPMENT.md#typing-benchmark) in the app in Chromium, only when distant blocks are not laid out. Other browsers and real input methods remain untested |
| A text can be removed for good | **Tested** on a [model](DEVELOPMENT.md#permanent-removal-experiment): 40 random projects. [the store](../tests/removal.rs) passes the same search on 10 random projects and their backups |

A failure in a row marked “Partly” changes the plan. [Phase 00](archive/PLAN_TO_0.2.md#phase-00-prove-the-remaining-risks) names the test and the fallback for each.
