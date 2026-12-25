# DocGit — Product requirements

**Draft 0.1 · 25 December 2026**  
[Project repository](https://github.com/kilianvivien/DocGit) · Product definition only

## 1. Product promise

DocGit is a quiet desktop editor for documents that go through many hands. A writer can explore two versions of a clause, bring back a reviewer’s file, see exactly what changed, and build a final draft while keeping every earlier decision recoverable.

The defining question is **“What changed since the version we agreed on, and which changes do I want to keep?”** A good answer includes the words, their location, the surrounding structure, the author when known, and the discussion that explains the decision.

Writing should feel as simple as opening a page. Revision tools appear when the writer asks for them. A person unfamiliar with Git should be able to use the whole product.

### Product commitments

- Support DOCX, Markdown and LibreOffice Writer documents, with explicit limits on fidelity.
- Provide independent working drafts, precise comments, durable history, selective merging and multiple comparison views.
- Deliver macOS, Windows and Linux desktop apps and a browser experience initially focused on demos. Set the visual quality bar on macOS.
- Ship English and French together from the first user-facing build. Early macOS distribution must work without an Apple Developer membership or notarization.
- Keep typing responsive and memory use low. Evaluate Rust for the shared engine and WebAssembly for the browser.
- Keep future AI features optional. All core workflows must work without a model.

The milestones, format boundaries, interface terminology and numerical targets below are proposals for validation. **V1** means the first full desktop release. **Preview** means the smaller end-to-end release described in section 12.

## 2. Who it serves

| User | Situation | Successful outcome |
|---|---|---|
| Document owner | Receives several edited copies of a proposal or contract | Incorporates selected changes without losing the agreed wording or overwriting another review |
| Reviewer | Needs to explain a change to one sentence or table value | Can return to that exact passage and see how the owner decided |
| Long-form author | Wants to try a different structure for a report or manuscript | Can work in both drafts, compare them and keep only the useful parts |
| Occasional recipient | Wants to understand a revision without setting up software | Can read a clean file or a self-contained comparison report |

**Initial focus.** One person manages the authoritative project locally. Other contributors can use their existing editors and exchange ordinary files. Live co-editing, user accounts, hosted repositories, permissions administration, Git remote operations, spreadsheets, slides and professional page layout are outside V1.

### Reference acceptance scenario

A bilingual team agrees on a 30-day payment term in a DOCX proposal. The owner saves a version called *Sent to reviewers* and creates two drafts from it. One reviewer moves the payment clause and changes 30 to 45. Another changes 30 to 60 and corrects a price in a table. A comment asks whether the term means calendar days.

1. The owner imports each returned file against the sent version. DocGit retains both originals and asks for the base if it cannot establish one.
2. The table view shows the price correction with row and column context. The visual view shows where the clause went. Inline review isolates the changed numbers.
3. The owner accepts the price and the move. DocGit surfaces the conflicting terms together with the original 30. It never silently chooses the most recent file.
4. The owner writes “45 calendar days”, resolves the comment and saves the result. The history records both sources and the custom decision.
5. The owner exports a clean DOCX and a French comparison report. The recipient sees the approved text without internal notes. The owner can still open the sent version and inspect the discussion.

This scenario is the V1 release test. Repeat it with a deleted anchor, an ambiguous duplicate clause and a restart halfway through review.

## 3. The writing experience

### Workspace

Open directly into the last workspace or a short welcome screen with **New**, **Open**, **Compare two files** and **Try a sample**. No account or project setup is required to start writing. An ordinary file can be edited directly. On first use of durable history, offer a local project, explain its location and retain the original file.

| Surface | Default behavior |
|---|---|
| Document window | Centered readable column, generous margins, system typography for controls, document fonts for content, compact title bar with draft name and save state |
| Toolbar | Styles, common emphasis, insert, comment and review. Put infrequent commands in menus and a searchable command palette |
| Left sidebar | Hidden on first write. Switch between outline, drafts and version history |
| Right inspector | Opens for a selected comment, change or formatting detail. Closing it restores the writing width and caret |
| Review workspace | Names both versions and direction, shows filters and remaining decisions, and offers a single view switcher |
| Focus mode | Hides sidebars and nonessential controls. Escape restores the prior layout |

Use platform conventions for menus, shortcuts, window management, file dialogs, spelling and undo. On macOS, support the system menu bar, standard title-bar controls, light and dark appearances and reduced motion. Windows and Linux use their own conventions. Avoid persistent dashboards, a full ribbon and a visible revision graph during ordinary writing.

### Essential editing in V1

- **Text and styles.** Paragraphs, headings, quotes, code, emphasis, underline, strikethrough, font and size, links, alignment, indentation, spacing, numbered and bulleted lists, and clear formatting. Prefer named styles in the toolbar.
- **Structure.** Navigate and reorder sections from the outline. Insert page breaks, footnotes, inline images with alternative text and simple tables. Edit rows, columns and cell content. Preserve links between footnote references and bodies.
- **Daily work.** Undo and redo, rich or plain paste, find and replace with case and whole-word options, word count, zoom, keyboard navigation, spelling where available, print and PDF output on desktop.
- **Reading.** Continuous view for writing and paginated preview for print. Expose paper size, orientation and margins in page settings. Identify missing fonts and substituted fonts before layout-sensitive export.
- **Recovery.** Distinguish saving, saved locally, unsaved and failed states in text. A failed write keeps the buffer open and offers retry or Save As. Detect external changes before overwriting and offer compare, reload with recovery copy, or save separately.

**Acceptance.** A first-time writer can open a file, change a heading, fix a table value, comment and save without opening history. Switching drafts or views preserves selection, scroll position and undo history per draft during the session.

## 4. Revision model

### User-visible concepts

| Concept | Meaning | Required behavior |
|---|---|---|
| Project | Local record of one document and its alternatives | Contains source originals, assets, drafts, saved versions, discussions and review decisions. Can be backed up and reopened on another supported desktop |
| Draft | An independent editable working copy, analogous to a Git worktree | Starts from any saved version. Has its own unsaved state, recovery data and current version. Two drafts can be open side by side |
| Saved version | Named, immutable checkpoint | Records parent or parents, author label, timestamp, summary and document state. Can be compared or used as a new starting point |
| Suggestion | Proposed edit awaiting a decision | Can be inspected, accepted or rejected separately from unrelated edits |
| Review | A set of decisions about a particular pair of versions | Pins inputs, filters, decisions and discussion so a session can be resumed |
| Merge | A new saved result combining drafts | Preserves source versions, common base when known, decisions and ancestry |

Git supplies the mental model. V1 requires no command line, installed Git, public repository or Git-compatible on-disk format.

### History and safety rules

1. **Autosave and intentional history are separate.** Persist recovery data within two seconds of idle time and at least every ten seconds during continuous edits on healthy storage. A named version is created explicitly or at a meaningful boundary such as an import or merge. Avoid one timeline entry per keystroke.
2. **History works with suggestion mode off.** Direct edits still appear when comparing versions. Suggestion mode adds pending decisions and authorship. Show Original, Markup and Proposed views with an explicit indication of which content will be exported.
3. **Branch without disturbing work.** Creating a draft from a dirty working copy offers the current content or its last saved version. Opening the same draft twice must synchronize edits or make the second window read-only.
4. **Restore safely.** Restoring creates a new version after preserving current work. Archiving a draft removes it from the active list while keeping reachable history and comments. Permanent deletion requires explicit scope and confirmation.
5. **Keep attribution honest.** Local display names and imported author fields are descriptive, unverified metadata. Distinguish the person who imported a file from the author of its contents. Show “Unknown” when evidence is missing.
6. **Keep projects portable.** Provide a documented backup and restore path including embedded assets. Validate integrity on open. Before a storage upgrade, preserve a recoverable copy. A newer unsupported project opens safely or produces a clear compatibility message.

### Combining drafts

Compare each side to its common ancestor. Stage independent edits for inspection and show a result preview before applying. For unrelated files, offer a two-way comparison and manual selection. Never infer a common ancestor solely from filenames or timestamps.

| Situation | Expected outcome |
|---|---|
| Identical edit on both sides | Include once, retain both origins |
| Changes to distinct paragraphs or independent cells | Propose both, allow either to be excluded |
| Different replacements of the same words | Show base, both alternatives and editable result |
| Delete versus edit, or removed row versus changed cell | Require a decision with the deleted context visible |
| Move plus edit | Apply the edit at the new location only if identity is unambiguous. Otherwise request review |
| Target draft changed during review | Keep decisions against pinned inputs, flag stale results and require revalidation before applying |

A merge can be paused or cancelled without modifying either source. Block completion while conflicts remain unresolved. Commit the result atomically. After interruption, recover either the prior state or the complete merge. Undoing a completed merge creates a new version.

## 5. Precise comments and review

Anchor a thread to a caret, text range, paragraph, image, table cell or specific change. Store the original version, quoted context and structural location so a reader can always inspect what prompted it. Allow replies, resolve, reopen, filter by author or status, and jump between open threads.

- Inserting text before a selection moves the anchor with the selection. Text inserted exactly outside either boundary stays outside. A uniquely identified moved paragraph carries its threads.
- If the subject is partly deleted, retain the surviving range and expose the original quote. If it disappears or matches several passages, put the thread in **Needs placement**, with a link to the original and a manual reattach action.
- A draft inherits the discussion visible at its starting point. Later replies and resolutions stay scoped to that draft until explicitly brought across. Merging preserves thread identity and flags divergent resolutions.
- Accepting an edit does not resolve its discussion. Rejecting a suggestion retains the decision and original context in project history. Internal notes are excluded from shared output by default.

**Acceptance.** Place a comment on the second occurrence of an identical phrase, move its section, edit the first occurrence and reopen the project. The comment follows the intended text or explicitly requests placement. Silent reassignment fails the test.

## 6. Comparison is the primary review tool

Start from two arbitrary files, any two saved versions, a draft and its last export, or two drafts with a common base. Capture unsaved inputs as stable snapshots. Always label **From** and **To**. Swapping them reverses the interpretation of insertions and deletions and starts a separate decision set.

### One set of changes, several views

| View | Question it answers | Interaction |
|---|---|---|
| Inline markup | What exactly changed in this sentence? | Underline insertions, strike deletions, mark formatting separately and link both ends of a move. Expand a replacement to character detail |
| Side by side | How does the new wording read in context? | Align corresponding blocks, leave space for missing blocks, synchronize scrolling by section and allow independent scrolling |
| Change table | Which changes need a decision? | One row per logical change with section path, type, before, after, author, discussion and status. Sort, filter, expand context and jump to text |
| Visual overview | Where was the document reorganized? | Show two vertical section maps with sizes proportional to content, change density, and connectors for moves on selection. Select a region to zoom into its changes |
| Page comparison | Did the layout change? | Show paired page thumbnails and aligned rendered pages with a draggable divider or overlay. Highlight changed regions and distinguish reflow from content edits |

The overview must be useful even for Markdown without pages. Page comparison uses the same DocGit rendering settings on both sides, reports font substitutions and identifies unmatched pages. A paragraph flowing onto a new page must not become a deletion and insertion. Page highlighting navigates to underlying changes when available. Pure rendering differences carry no text acceptance action.

### Comparison behavior

- Match sections, paragraphs, lists, table rows and cells before comparing words. Use stable identities within a project. For unrelated files, use context and expose ambiguous matches. Treat a moved and edited block as a linked move with inspectable edits.
- Preserve meaningful numbers, signs, punctuation, accents, case and whitespace by default. Allow filters for formatting, whitespace, comments, author, section, change type and decision status. Show hidden counts and a one-action reset.
- Identify structural changes such as heading level, list nesting, link destination, image replacement and table shape. For a changed cell show the nearest row label, column heading and coordinates. Never rely on a page number alone.
- Keep the selected change, open discussion, decisions and filters when switching views. Provide previous, next, accept, reject, defer and undo by keyboard. A filtered bulk action previews its exact scope and excludes unresolved conflicts.
- Comparing is read-only until the user chooses **Create reviewed draft**. Start from the From version and apply selected changes from To. Preview dependencies, such as a cell edit requiring a new row. Preserve both inputs.
- Export a self-contained HTML report with version labels, direction, summary, before/after details and optional discussion. Show active exclusions and distinguish a filtered report from a complete one. Offer print/PDF. Warn that the report may reveal deleted text.

**Acceptance.** A fixture containing one moved section, one edited amount, one formatting change and one inserted row yields consistent logical changes across views. With formatting hidden, accepting all visible changes leaves formatting untouched. Equal inputs produce zero changes. Applying all supported changes to the source reproduces the destination’s supported content and structure.

## 7. Files and interoperability

The project retains richer history than exchange files. **Save** persists the current working document or project. **Save version** adds a checkpoint. **Export** produces a separate deliverable and records which version and options created it. Explain these distinctions at first use.

| V1 format | Read, edit and write commitment | Boundary |
|---|---|---|
| Word DOCX | Core styled text, lists, tables, links, inline images, footnotes, page breaks, basic comments and tracked text insertions/deletions | Complex fields, embedded objects, floating layout, nested revisions and advanced section settings require preservation checks |
| LibreOffice Writer ODT | Same core editing subset, basic annotations and tracked text insertions/deletions | Validate independently in Writer. Flag unsupported styles, frames and revision constructs |
| Markdown MD | UTF-8, headings, paragraphs, emphasis, links, images, lists, quotes, fenced code and pipe tables. Offer source and rendered editing | Preserve untouched source where feasible, including front matter and line endings. Flag rich formatting that cannot be represented. Keep review history in the project |
| Plain text TXT | UTF-8 text import and export | Confirm formatting loss |
| PDF and HTML | Desktop print/PDF and comparison reports | No PDF editing or general HTML authoring |

“LibreOffice formats” initially covers Writer’s ODT. Evaluate flat XML FODT and template OTT after the core round-trip tests pass. Legacy DOC, RTF and macro-enabled files are separate scope decisions.

### Fidelity contract

1. Inspect at import and keep the original bytes in the project. Classify unsupported elements as preserved, approximated or at risk. Link warnings to affected content where possible.
2. Preserve unsupported content unchanged when safe. If an edit would invalidate it, explain the consequence before export and offer a copy or cancellation. Never silently flatten revisions or discard a comment.
3. For tracked files, distinguish existing suggestions from differences introduced after import. A clean export requires a deliberate choice for pending suggestions. A review export may include supported tracked edits and selected comments, with a preflight summary of omissions.
4. Clean output excludes internal discussion, history, hidden deleted text and DocGit author metadata. Inspect generated packages for residual review data. Disclose any embedded content that cannot be inspected and block a guaranteed-clean export until addressed.
5. Keep a bilingual fixture set with native DOCX, ODT and Markdown examples. Test open → save → reopen and edit → export → reopen in the originating application. Compare text, structure, images, metadata and review state separately from pagination. Record tested application versions.

**Release gate.** No silent data loss on the agreed corpus. Every supported construct survives its round trip. Every known lossy conversion is disclosed before writing. A failed export leaves the previous file intact.

## 8. English, French and accessibility

English and French are release requirements for every public surface from the first preview, including the demo, sample projects, onboarding, menus, errors, recovery, help, download instructions and generated report labels.

- Start with the system language when supported, otherwise English. Offer a persistent language selector. Change interface language without closing a document or losing review state.
- Keep interface, proofing and report languages independent. Never translate user text, historical version names, comments or reviewer identities automatically. Store dates and numbers independently of display locale. Do not reinterpret a literal price in a table.
- Localize complete messages, plural forms, dates, numeric counts, typography and accessibility labels. Support accented input, dead keys, nonbreaking spaces and shortcuts on AZERTY and QWERTY. Provide menu alternatives for every shortcut.
- Test full keyboard operation, logical focus return, screen-reader announcements for old and new wording, high contrast, 200% zoom and reduced motion. Pair color with symbols and text. Provide a navigable list equivalent to every visual comparison.

| English | Français |
|---|---|
| Draft | Brouillon |
| Save version | Enregistrer une version |
| Compare versions | Comparer les versions |
| Track changes | Suivi des modifications |
| Accept change | Accepter la modification |
| Needs placement | À repositionner |
| Merge drafts | Fusionner les brouillons |

**Gate.** Run the same import, branch, comment, compare, merge, recover and export scenarios in both languages. Require complete message coverage and human review of French terminology. No clipped primary actions or untranslated fallback strings in a supported locale.

## 9. Platforms and distribution

### Desktop

The first preview targets macOS on Apple silicon. Confirm Intel demand and supported OS versions before public packaging. V1 includes Windows and Linux with the same project format, comparison semantics and offline capabilities. Publish a tested OS and architecture matrix for each release.

**Early macOS builds are unnotarized.** Plan for direct downloads from the project’s GitHub Releases without a paid Apple Developer account, Developer ID distribution or Mac App Store dependency. Label each preview before download, include version, architecture, minimum OS, checksum, limitations and bilingual first-launch guidance. Explain what the checksum verifies and its limits.

Test the actual downloaded artifact on a clean Mac with default security settings. Record the observed Gatekeeper behavior. Link to Apple’s guidance in [English](https://support.apple.com/en-us/102445) and [French](https://support.apple.com/fr-fr/102445). Never instruct users to disable system protections or override malware warnings. Offer the web demo when installation is blocked. Use manual preview updates and preserve projects across upgrades. Reassess signing and notarization when an account becomes available.

### Browser demo

Open a bilingual sample in one click. Let visitors create a draft, edit a passage, add a comment, compare versions, make decisions and download a result. Offer local file import for supported formats within published limits. Process documents locally by default. Clearly mark session-only state and warn before leaving with unsaved work. Provide reset and download actions.

A hosted account, cloud persistence and desktop-scale files are outside the demo. Demonstrate the same revision logic on shared fixtures. Test current Safari, Firefox and Chromium-based browsers. If a browser cannot handle a file, explain the limit before processing and preserve the original.

## 10. Performance, reliability and technical direction

Favor a shared Rust core for document structure, history, anchoring, comparison and merge, compiled to WebAssembly for the web where practical. Validate the choice with actual multilingual files. Defer the desktop shell, UI stack, storage engine and conversion libraries until prototypes demonstrate native interaction quality, reliable file handling and acceptable memory use.

Keep expensive parsing, comparison and pagination away from typing. Render visible content first, reuse unchanged data across drafts and load history on demand. A long comparison must be cancellable without losing a review. Bound memory growth from decoded images and old snapshots.

### Proposed performance budgets

Use a release build on an 8 GB Apple silicon Mac as the initial reference. Define equivalent Windows and Linux reference machines before their previews. Measure 30 runs per operation and report the 95th percentile. Include all application helper processes in memory measurements and record the measurement method per OS.

| Measure | Initial target |
|---|---|
| Cold launch to editable blank document | ≤ 1.5 s |
| Open standard document to first editable page | ≤ 2 s |
| Keystroke to visible text during background comparison | ≤ 50 ms |
| Compare two standard versions with 200 dispersed edits | ≤ 2 s for complete navigable results |
| Switch between already open drafts | ≤ 200 ms |
| Desktop memory after settling | ≤ 150 MB blank, ≤ 300 MB standard document, ≤ 500 MB standard comparison |
| Large comparison | Progress within 500 ms, cancellation acknowledged within 250 ms, complete within 15 s |
| Browser demo after assets load | Sample editable within 2 s, standard comparison within 5 s on the reference Mac |

**Standard fixture.** 30,000 words, 100 sections, 20 tables, 10 inline images totaling 5 megapixels, 100 comments and 50 saved versions. **Large fixture.** 150,000 words, 100 tables, 1,000 comments, 500 versions and 2,000 edits. Pin identical inputs and fonts across benchmark runs. Test text-heavy and image-heavy variants separately.

Treat budgets as hypotheses until measured. Track peak memory, settled memory and growth after 20 open/compare/close cycles. Investigate sustained growth even when a single run meets budget.

### Privacy and failure handling

- Desktop editing, history, comparison and merging work offline. No document text, filenames, comments or paths in analytics or crash reports by default. No automatic document upload.
- Treat files as untrusted. Bound decompression and resource use, block active content and external resource loading by default, and keep exported reports free of executable document content.
- Exercise interrupted writes, full disks, corrupted projects, missing assets and forced termination. Recover the most recent durable state and clearly identify anything that could not be restored.
- Explain that history may retain deleted or sensitive material. Provide a clean copy workflow and a way to inspect what will leave the project.

## 11. Optional AI after V1

Start with summaries linked to individual changes, lists of unresolved questions and proposed wording for a selected conflict. Keep deterministic comparison and manual review available throughout.

Support separately enabled local models and remote APIs. Before remote use, show provider, scope and exact material to be sent. Never fall back from local to remote automatically. Keep credentials outside project files. Model output is a labeled suggestion requiring human action. It cannot approve changes, resolve threads or rewrite history. Evaluate factual accuracy, source links, resource use and French quality before release.

## 12. Delivery and validation

| Milestone | Required outcome | Exit test |
|---|---|---|
| Feasibility | Validate format fidelity, stable anchors, Rust/WASM comparison parity, macOS distribution and memory assumptions | Publish an internal fixture scorecard, measured budgets and explicit unsupported cases |
| First preview | Bilingual unnotarized Mac build and browser sample. Basic editing for MD, DOCX and ODT, local drafts, saved versions, comments, inline and table comparison, selective application and clean export within a declared subset | A tester completes a two-draft review, recovers after restart on desktop and exports a readable copy. Browser visitors can finish the sample without installation |
| Review beta | Add side-by-side, visual overview, page comparison, three-way merge, tracked exchange, portable projects and Windows/Linux previews | Reference scenario passes in both languages. Ambiguous changes and orphaned comments are surfaced |
| V1 | Complete desktop scope, accessible review, format matrix, performance checks and documented browser limits | All release gates pass on declared platforms. Publish known limitations in both languages |
| Later | Additional Writer formats, larger web workspaces, optional AI and possible collaboration | Prioritize using observed review failures and demand |

### How success will be measured

Use moderated tests with at least five English-speaking and five French-speaking participants per round, including people who have never used Git. Use consented test sessions and synthetic documents. Production telemetry is unnecessary for these measures.

- At least four of five participants in each language independently create an alternative draft, compare it and recover the original.
- At least four of five in each language find a changed amount in a 30,000-word document within 60 seconds and identify its prior value.
- Every participant can tell which version will be exported and whether internal comments are included before confirming.
- Automated fixtures show zero silent anchor misplacements, zero lost saved versions after interruption and zero undisclosed content loss.
- Reviewers can account for every seeded substantive edit, including changed numbers, moved clauses and deleted rows. Record missed changes separately from extra or incorrectly grouped changes.

### Decisions to revisit before V1

| Decision | Starting assumption | Evidence needed |
|---|---|---|
| Format priority | DOCX and ODT get the same core fidelity commitment | Representative files from intended users and independent round-trip results |
| History storage | Portable local project with explicit exports | Restore tests, project size over time and user understanding of Save versus Export |
| Visual comparison | Structural overview first, rendered page comparison second | Observe whether reviewers find relocations and layout defects faster in each view |
| Platform coverage | Apple silicon first, then Windows and Linux | Tester hardware, installation outcomes and measured performance |
| Browser scope | Ephemeral local demo with downloadable results | Whether users repeatedly need durable projects or full desktop workflows |

**Definition of done.** A writer can return from several conflicting files to one explainable final document, inspect any decision in context, reopen the project offline and share a clean result in the recipient’s format. The same workflow is understandable in English and French without learning Git.
