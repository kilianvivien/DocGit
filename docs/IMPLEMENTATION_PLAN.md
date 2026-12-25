# DocGit core implementation plan

**Scope** — [PRD 0.1](PRD.md) through desktop V1 and the browser demo
**Status** — Proposed delivery sequence. No implementation phase has started.

The first useful build should let a writer open a short document, create an alternative, change one sentence, compare the two and recover both after restarting. Build that path before expanding the toolbar or tackling pagination. The hardest product promise is that the writer can trust the history, even after edits, external file exchanges and interrupted merges.

## Delivery map

Each numbered phase ends with a demonstrable result. The order below works for one team. The dependency column shows where work can overlap. A release requires all earlier release gates, including the work on parallel paths.

| Phase | Deliverable | Requires | Milestone |
|---|---|---|---|
| 00 | Reference documents, expected outcomes and engineering decisions | PRD | Feasibility |
| 01 | Bilingual app shells and build pipeline | 00 | Internal |
| 02 | Durable two-draft editing and comparison | 01 | Internal |
| 03 | Structured editor and precise discussions | 02 | Internal |
| 04 | DOCX, ODT and Markdown preview exchange | 03 | Internal |
| 05 | Selective review and recovery | 03, then 04 for file tests | Internal |
| 06 | Installable Mac build and browser sample | 04, 05 | **First preview** |
| 07 | Tracked editing and full file exchange | 06 | Internal |
| 08 | Three-way merge and decision history | 06, then 07 for tracked inputs | Internal |
| 09 | Side-by-side review, visual maps and reports | 06, then 08 for conflict navigation | Internal |
| 10 | Pagination, print and page comparison | 07, 09 | Internal |
| 11 | Portable projects and desktop platform qualification | Start after 02, finish after 07–10 | **Review beta** |
| 12 | Reliability, performance and release qualification | 11 | **Core V1** |

Phases 07–09 can proceed together once the change and review contracts are stable. Prototype layout in 00 and test all desktop targets from 01. Waiting until the beta to discover a platform or font limitation would put the entire release at risk. Estimate calendar dates after 00 using measured prototype results and available staffing.

## Engineering boundaries

Use these as the starting design for phase 00. Record the selected stack and any deviations in short architecture decision records before depending on them.

| Component | Responsibility and boundary |
|---|---|
| Rust document core | Own the structured document, stable identities, selections, transactions and validation. Accept commands and return affected regions, selection mappings and undo information |
| History and review | Own the version graph, draft heads, anchors, suggestions, comparisons, decisions and merge plans. Operate on immutable inputs without UI or filesystem dependencies |
| Format adapters | Read and write exchange files through the document model. Return explicit capability and fidelity diagnostics. Retain source-specific data outside the editable tree |
| Storage | Provide atomic project operations, recovery, migration and backup. Start by evaluating SQLite with shared immutable document blocks and assets on desktop. Use an in-memory implementation for the demo |
| Editor and layout | Translate input into core transactions, render visible content, map coordinates to document positions and provide accessibility semantics. Isolate pagination from editing |
| Platform hosts | Evaluate Tauri with a shared TypeScript UI on desktop and a browser build using Rust/WASM in a worker. Hosts own dialogs, permissions, native integration and cancellation |

**Critical design decision.** Choose one authority for edits. If an editor framework maintains a local projection, tag transactions with the document generation, reconcile acknowledgments and rebuild from the core on mismatch. Never derive version history by scraping rendered HTML. Benchmark the cost of crossing the host boundary per edit before committing to this design.

**Persistent relationships.** A project owns assets and sources. A draft points to a saved version plus recoverable working changes. A version points to immutable content and zero, one or two parents. A review names ordered input snapshots, an optional base, the comparison options and engine version, and a set of decisions. Comments retain their source version and quote. Exports record their source snapshot and options. Distinguish imported author labels from the local operator.

## Phase 00 — Retire the highest risks

1. **Build the test corpus.** Author English and French examples in Word, Writer and Markdown. Include the PRD payment-term scenario, duplicate paragraphs, accented text, merged cells, nested lists, moved headings, image replacements, footnotes, existing revisions, unsupported objects and missing fonts. Keep original files immutable. Record expected edits, anchors, warnings and clean output independently of the implementation.
2. **Probe editing.** In a narrow prototype, type with dead keys and composition, edit a table, undo, paste rich text and move a paragraph while a comparison runs. Measure caret latency, native selection behavior, accessibility and idle memory on the reference Mac and in Safari.
3. **Probe fidelity and layout.** Round-trip one difficult DOCX and ODT, inspect package contents and reopen in Word and Writer. Render a multipage bilingual sample twice with pinned fonts. Identify where unchanged markup can survive and which edits invalidate it.
4. **Probe scale and portability.** Generate both PRD benchmark fixtures. Compare the same edits in native Rust and WASM. Measure draft creation, storage growth across versions, cancellation, peak memory and first editable page. Try a downloaded unnotarized Mac artifact on a clean machine.
5. **Decide.** Record the shell, input framework, canonical text coordinate system, storage and migration strategy, format libraries, pagination approach, supported OS candidates and dependency licenses. Document rejected options and reproducible measurements.

**Exit gate.** Produce a scorecard per prototype, a preview format matrix and a named mitigation for each failed budget. Repeat a failed input, data preservation or installation experiment with a revised approach before committing to that dependency.

## Phase 01 — Make every build bilingual and testable

1. Establish the Rust workspace, desktop host, browser host, shared UI, language catalogs, fixtures and test harness. Pin toolchains and document local build, test and package commands.
2. Run formatting, static checks, unit tests, native desktop builds, WASM builds and language-key checks in CI. Separate quick change checks from scheduled corpus and performance runs.
3. Build the welcome window, sample picker, document window, command routing, theme tokens, focus return and keyboard navigation. Provide localized loading, failure and retry states.
4. Use the OS locale with English fallback. Persist the interface choice independently of document and report language. Include pluralization, accessible names and a test for French text expansion.

**Exit gate.** Launch the same sample on macOS, Windows, Linux and a browser. Switch language in place, invoke a command by keyboard and recover from an injected load error. CI rejects a missing translation or a native/WASM fixture mismatch.

## Phase 02 — Prove the entire revision loop on plain text

1. Define paragraphs, text runs, stable block IDs and versioned positions. Implement insert, delete, split, join and move as transactions. Test Unicode boundaries and conversion to host selection offsets.
2. Implement New, Open TXT, Save, Save As and explicit conversion to a project. Retain original bytes. Detect a changed source before replacement. Offer comparison, reload with recovery or a separate save.
3. Persist draft heads, immutable checkpoints and working changes. Add save indicators, retry, per-draft undo/redo and autosave within two idle seconds or ten seconds of continuous typing. Simulate failed writes.
4. Add create, switch, rename, archive and restore. Offer the current or last saved content when branching from a dirty draft. Keep a second window on the same draft read-only initially.
5. Compare two snapshots with a minimal paragraph and word diff. Render read-only inline changes and open the old version without moving the active draft head.

**Exit gate.** Change “30 days” to “45 days” in one draft. Switch windows, force termination, reopen and inspect both drafts. Restore the original as a new checkpoint. Assert the earlier version still exists, undo stays scoped to its draft and a failed save never damages the source.

## Phase 03 — Build structured editing and anchored discussion

1. Extend the schema to styles, marks, headings, lists, quotes, code, links, tables, inline images, footnotes and page breaks. Define invariants for valid nesting, asset references and footnote pairs. Specify identity behavior on copy, split, join, deletion and move.
2. Deliver the preview editor with styles, emphasis, links, lists, headings, simple table editing, find, paste, outline navigation and section moves. Add the compact toolbar, command palette, hidden sidebars, focus mode and independent view state per draft.
3. Map anchors through transactions with explicit boundary affinity. Support caret, range, block, image and cell targets. Store version, original quote and nearby context. Keep partial deletions inspectable and route uncertain matches to **Needs placement**.
4. Add reply, resolve, reopen, manual reattachment, author/status filters and next/previous thread. Snapshot discussion state at the branch point and retain subsequent changes per draft.

**Exit gate.** Run the PRD duplicate-phrase test, including inserts just outside both boundaries, a split, a move, partial deletion and total deletion. Reopen after each case. Assert exact placement or explicit uncertainty and verify that resolving a thread in one draft leaves its sibling unchanged.

## Phase 04 — Open and return real documents safely

1. Define an adapter contract for import, capability inspection, edit invalidation, export preflight and write. Classify each feature as editable, safely preserved, approximated or at risk. Keep the original file available for recovery.
2. Implement UTF-8 Markdown first. Preserve line endings, front matter and untouched source spans. Add source and rendered modes with selection mapping. Warn before unsupported rich formatting is lost.
3. Implement separate DOCX and ODT adapters against the preview matrix. Start with paragraphs, headings, emphasis, lists, links and simple tables. For unsupported tracked or embedded content, provide a safe read-only path when preservation is uncertain.
4. Bound package expansion, XML parsing and image decoding. Prevent external resource loads and execution of embedded content. Write to a temporary destination, validate output and replace only after success.
5. Export a clean copy of supported content. Inspect package parts and relationships for comments, deleted material and internal metadata. Block a clean claim when content cannot be verified.

**Exit gate.** For each preview format, open, edit one sentence and one supported structural element, export, then reopen in its originating editor. Verify expected content and warnings. Cancel a lossy conversion and interrupt a write. Both leave the prior file byte-for-byte intact.

## Phase 05 — Make comparison actionable

1. Pin files, versions and dirty drafts as ordered snapshots. Match by identity within a project and by structure and context across unrelated files. Represent insertions, deletions, replacements, formatting, moves and cell edits with stable change IDs within the review.
2. Refine differences from blocks to words to characters. Preserve punctuation, accents, numbers and whitespace by default. Link moved and edited blocks. Surface ambiguous matches without inventing provenance.
3. Build inline markup and the change table on the same result. Support change comments, synchronized selection, context expansion, filter counts, direction labels and keyboard navigation.
4. Create a reviewed draft from the source snapshot. Implement accept, reject, defer, undo, dependency previews and scoped bulk actions. Persist decisions and filters. Swapping direction creates a separate review.
5. Invalidate outdated background results and check the target generation before applying decisions. Keep both inputs immutable.

**Exit gate.** Equal inputs produce no changes. Applying all supported changes reproduces the destination. Rejecting all preserves the source. Hidden formatting stays untouched during a filtered bulk action. Restart mid-review and confirm that the selected change and every decision survive.

## Phase 06 — Ship the first preview

1. Package an Apple silicon build as an unnotarized direct download. Prepare bilingual release notes, minimum OS, architecture, checksum, limitations, manual upgrade instructions and links to Apple’s first-launch guidance. Test the downloaded artifact with default protections and provide the demo when installation is blocked.
2. Bundle a bilingual sample with two drafts in the browser. Enable edit, comment, compare, decide, download and reset. Run processing locally in a worker. Preflight format and size limits, mark temporary state and warn before leaving with unsaved edits.
3. Test the sample in Safari, Firefox and Chromium. Compare serialized outcomes with desktop fixtures. Check that no document data leaves the device and that reset clears session state.
4. Run a first usability round in both languages. Log failed tasks against the phase that owns the behavior. Publish the exact supported file subset and known limitations with the build.

**First preview gate.** A tester unfamiliar with Git completes the full two-draft review independently in both hosts, downloads a readable result and recovers the Mac project after restart. A fresh Mac installation and an upgrade from an earlier test build preserve existing projects.

## Phase 07 — Complete authoring and tracked exchange

1. Finish the [V1 editing checklist](PRD.md#essential-editing-in-v1), including remaining typography and paragraph controls, rich and plain paste, replace options, word count, zoom, spelling, accessible images, table operations, page breaks and linked footnotes. Test every command with undo and redo.
2. Add pending suggestions as explicit records with author, scope and status. Implement Original, Markup and Proposed views. Keep direct edits visible in version comparisons. Keep discussion resolution independent of suggestion acceptance.
3. Extend DOCX and ODT independently to the V1 matrix. Import and export basic comments and tracked text insertions/deletions. Preserve known author metadata and distinguish imported suggestions from newly detected edits. Label unknown authors.
4. Add clean and review export options, an explicit choice for pending suggestions, selected shared comments, a preflight summary and an export record. Confirm TXT formatting loss and Markdown limitations.

**Exit gate.** Exchange a tracked document with both Word and Writer in each language. Accept one change externally, add another, reimport and verify that no suggestion is counted twice. Inspect the clean package for deleted text and private review material. Record application versions and unsupported constructs.

## Phase 08 — Merge independent reviews

1. Resolve the common ancestor from recorded ancestry. Allow the owner to identify the sent version for returned files. When the base is absent or ambiguous, offer explicit selection or a two-way review.
2. Compare each side to the base. Deduplicate identical changes while retaining origins. Stage independent edits. Detect overlapping replacements, delete/edit, row removal versus cell edit and ambiguous move/edit conflicts.
3. Show base, both alternatives and an editable result. Allow selecting either side, retaining the original or writing replacement text. Reconcile discussion identity and divergent resolutions separately.
4. Persist the plan, pause, cancel and resume. Revalidate changed targets, block unresolved conflicts and atomically save a two-parent version with decision provenance. Undo through a new version.

**Exit gate.** Run the [payment-term scenario](PRD.md#reference-acceptance-scenario). Keep the price correction and move, resolve 30/45/60 as “45 calendar days” and inspect both sources. Repeat with a stale target, deleted anchor and duplicated clause. Interrupt each persistence boundary and verify either the complete merge or the prior state.

## Phase 09 — Explain changes visually

1. Add aligned side-by-side blocks with gaps, linked section scrolling and independent navigation. Keep the active change visible when switching views.
2. Build section maps with proportional heights, change density, selected move connectors and drill-down. Provide an equivalent keyboard-navigable list. Make Markdown useful here without pagination.
3. Share selection, decisions, filters and conflict navigation across inline, table, side-by-side and map views. Include cell coordinates, headings and row context.
4. Produce a self-contained, script-free HTML report with direction, versions, exclusions, counts, before/after content and optional selected discussion. Escape document content. Warn that deleted text may be exposed. Allow a French report from an English workspace and vice versa.

**Exit gate.** Locate the same moved clause and price change in every view. Verify stable IDs, counts, selection and decisions. Open the report offline, test hostile markup as inert text and confirm filtered reports identify their omissions.

## Phase 10 — Render and compare pages

1. Add paper size, orientation, margins and font substitution diagnostics. Lay out lists, tables, footnotes, images and explicit breaks. Cache unaffected pages and invalidate from the earliest changed layout dependency.
2. Reuse pagination for preview, desktop print and PDF. Support printing comparison reports. Test page boundaries, long cells, oversized images, accented glyphs and unavailable fonts.
3. Pair pages by corresponding content, show unmatched pages and provide thumbnails, a draggable divider or overlay, highlighted regions and links to semantic changes. Label layout-only differences separately.

**Exit gate.** Change margins without changing text. Page comparison shows reflow and offers no text acceptance action. Insert a paragraph near the start of a long document and verify that later page shifts do not create spurious edits. Compare printed and PDF output with approved fixtures under pinned fonts.

## Phase 11 — Qualify desktop releases and portable projects

1. Starting in 02, test storage against old project fixtures. By beta, support backup, integrity checks, asset restoration, pre-migration copies and safe rejection of unknown newer schemas. Explain retained history and require explicit scope confirmation for permanent deletion.
2. Move projects across macOS, Windows and Linux in both directions. Exercise Unicode filenames, path differences, removable storage, file locking, external changes and missing assets.
3. Finalize the supported OS and architecture matrix. Package each target. Test install, update, uninstall without losing user data, file associations, native dialogs, menu commands, shortcuts, clipboard, spelling and offline startup.
4. Test keyboard-only and screen-reader review on each desktop target. Verify focus restoration, 200% zoom, contrast, reduced motion, AZERTY and QWERTY. Have a French speaker review each user-facing surface.

**Review beta gate.** Complete the reference scenario in both languages on each supported desktop platform. Reopen the result on another platform and verify content, history, discussion and decisions. Publish the tested matrix and remaining fidelity limitations with the beta.

## Phase 12 — Qualify and release core V1

1. **Integrity.** Run every supported round trip and lossy conversion case. Inject disk-full, corrupt package, interrupted write, forced termination, unavailable asset and unsupported schema failures. Require zero lost saved versions, silent anchor misplacements or undisclosed content losses.
2. **Performance.** Run the [PRD budgets](PRD.md#proposed-performance-budgets) on release builds with pinned fixtures and fonts. Record 30 runs per operation, p95 latency, helper-process memory, peak usage and growth over 20 cycles. Include background comparison while typing, cancellation and browser startup. Fix misses or document an explicit product decision revising a target before sign-off.
3. **Privacy.** Verify offline editing, no implicit uploads, no private paths or content in diagnostics, bounded malformed input handling and no residual review data in clean exports. Inspect browser network traffic during local processing.
4. **Usability.** Recruit at least five participants per language, including non-Git users. In each group require at least four to branch, compare and restore independently and at least four to find the previous amount within 60 seconds. Everyone must correctly predict export version and comment inclusion. Investigate every missed substantive edit.
5. **Release rehearsal.** Freeze a candidate, record its revision, rerun the gates on packaged artifacts and rehearse upgrade and recovery. Prepare bilingual help, release notes, checksums, format and platform matrices, demo limits and known issues. Keep the earlier compatible installer and pre-upgrade backup available.
6. **Release and verify.** Publish qualified desktop artifacts and the matching demo. Download them fresh, complete the reference workflow and verify report and clean export. Withdraw affected builds if release checks reveal data loss or privacy defects. Restore from a compatible backup before any downgrade that cannot read the newer schema.

**Core V1 gate.** All PRD commitments have recorded evidence. No unresolved data-integrity, privacy or workflow blocker remains. A reviewer can explain every decision in the final document and recover any earlier version offline.

## Working rules and traceability

For each phase, split numbered items into reviewable tasks. Attach the relevant fixture, expected result and affected platforms to each task. Keep tests with the behavior they protect. A phase closes only after its gate is demonstrated on a recorded build. Track failures by fixture, OS, locale, expected outcome and observed result.

| PRD area | Primary phases | Evidence to retain |
|---|---|---|
| Product and user scenario (§§1–2) | 02, 06, 08, 12 | Recorded walkthrough and usability results |
| Writing and revision (§§3–5) | 02, 03, 07, 08 | Transaction, recovery, anchor and merge fixtures |
| Comparison (§6) | 05, 09, 10 | Expected changes, navigation tests and rendered examples |
| Interoperability (§7) | 00, 04, 07, 10 | Per-format matrix and independent reopen results |
| Languages and distribution (§§8–9) | 01, 06, 11, 12 | Catalog checks, human review and installation records |
| Performance and safety (§10) | 00, 02, 04, 12 | Benchmark trends and fault-injection results |
| Milestones and validation (§12) | 06, 11, 12 | Release checklists and sign-off |

**After core V1.** Keep AI (§11), cloud synchronization, real-time collaboration, Git remotes, additional Writer formats and durable browser workspaces outside this delivery plan. Revisit them using evidence from real reviews.
