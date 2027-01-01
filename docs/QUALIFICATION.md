# V1 qualification

**Release blocked.** This is a working record for [Phase 13](archive/PLAN_TO_0.2.md#phase-13-qualify-and-release-v1). The baseline is `d494583`, including both the copy-joining and page-comparison changes. No candidate has been tagged. Keep release drafts outside `docs/releases` because that directory triggers publication when the workflow is enabled.

## Linux qualification run

- Rust 1.90, Node 22 and Chromium 159 on Linux x86-64. The workspace passed 182 Rust tests, including SQLite rollback and retry after a simulated full database. The process-kill test invokes its own ignored child helper. Clippy passed with warnings denied.
- All 109 Chromium tests passed. The offline case edited, committed and downloaded a backup after loading the app, recorded no HTTP or WebSocket requests during that work, found no seeded identifiers in console messages or browser errors and restored into a fresh profile.
- LibreOffice 24.2 opened and saved the Writer sample with every feature, and accepted and refused every change of 38 tracked copies in both formats with no difference in their words. Microsoft Word was unavailable.
- The verifier accepted the four published [alpha 2 downloads](https://github.com/kilianvivien/DocGit/releases/tag/v0.1.0-alpha.2). Both ZIP archives passed decompression checks and the Debian package listed the amd64 binary. Synthetic missing, duplicate, malformed-path and corrupted packages were rejected. No packages were installed. GTK and WebKitGTK development files were unavailable for a fresh Linux build.
- `npm audit` found nothing. `cargo audit` found six advisories in `zip` 2.6, which the app no longer contains, and three notices with no fix within reach (`ttf-parser`, `proc-macro-error`, `glib` 0.18). GitHub reported four alerts on the baseline and refused their details. Compare them before freezing a candidate.

## Performance observations

One Chromium run on the Linux cloud machine with the optimized WebAssembly build, two CPUs of quota and 8 GiB of memory. Run each benchmark separately after the browser suite.

- `node bench/negotiation.js` completed all views with six sources and 200 points. Write took 1,138 ms, Points 300 ms, Lens 254 ms, Changes 1,525 ms, Table 416 ms, Session 553 ms and Tracks 114 ms. These timings include browser interaction and rendering.
- `node bench/typing.js` initially measured 191.8 ms at the 95th percentile. After the numbering and heading optimizations the 150,000-word fixture opened in 909 ms. Across 576 samples the 95th percentile was 45.4 ms (start 38.9, middle 42.6, end 48.9, table cell 47.1). The slowest sample was 58.5 ms. Input checks and three saves passed. This single cloud run met the 50 ms target.
- A later run on another cloud machine, slower and shared: views from 130 ms (Tracks) to 899 ms (Changes). Typing took 58.0 and 62.0 ms at the 95th percentile, where the `c3c5927` baseline took 82.9 and 85.7 ms in the same minutes. **The 50 ms budget was missed there**, for both. Repeat on the reference hardware.
- Comparing two Markdown files of 150,000 words, with 1,140 passages edited and 20 moved, took 5.5 s from the button to the list. A sign appears after 0.4 s, and **Cancel** answers at once. The budget is 15 s.
- The [PRD budgets](PRD.md#proposed-performance-budgets) still require repeated measurements, the complete fixtures, memory, cancellation and native startup checks.

## Evidence by requirement

The [PRD](PRD.md#14-requirements-by-release) defines the acceptance criteria. These checks cover selected cases on Linux. Each row still needs evidence on the supported systems for the frozen candidate. Test names and fixtures identify what to rerun. Record the candidate commit, operating system, hardware, language, application versions and results with each run. Use only synthetic or public documents.

| ID  | Evidence available                                                                        | Still to qualify                                                    |
| --- | ----------------------------------------------------------------------------------------- | ------------------------------------------------------------------- |
| R01 | [Branch, tag, restore and undo tests](../tests/projects.spec.js)                          | Reopen the same history on each platform                            |
| R02 | [Store verification, corruption and process termination](../tests/store.rs)               | Repeat on removable media                                           |
| R03 | [Merge with open decisions](../tests/points.rs)                                           | Review conflicting sessions with users                              |
| R04 | [SQLite full database rollback and retry](../src/store/sqlite.rs) and browser quota tests | Power loss and physical disk exhaustion                             |
| R05 | [Partial commit and taking one change](../tests/points.rs)                                | Check source attribution with reviewers                             |
| R06 | [Origins and stale previews](../tests/points.rs)                                          | Sentence-level attribution across splits and joins                  |
| R07 | [Tracked wording and marks](../tests/editor.spec.js)                                      | Identify every seeded change in real review tasks                   |
| R08 | [Shared word groups and table export](../tests/points.rs)                                 | Wide tables on the projector                                        |
| R09 | [Tracks and lens](../tests/projects.spec.js)                                              | Navigation with assistive technology                                |
| R10 | [Session checkpoints](../tests/points.rs)                                                 | Timed recall of changes since the prior session                     |
| R11 | [Park, agree, revise and withdraw](../tests/points.rs)                                    | Rehearse resuming a session the next day                            |
| R12 | [Frozen room preview and clearing](../tests/projects.spec.js)                             | Physical second display, disconnect and reconnect                   |
| R13 | [Six sources and 200 points](../bench/negotiation.js)                                     | Full large fixture and reference machines                           |
| R14 | [Structured editing and page setup](../tests/editor.spec.js)                              | Complete the essential editing checklist manually                   |
| R15 | [Ordinary files, save and recovery](../desktop/tests/desk.rs)                             | Native dialogs and permissions                                      |
| R16 | [Comments and uncertain anchors](../tests/comments.spec.js) | Placement of uncertain anchors with users |
| R17 | [Markdown subset, plain text, inert input](../tests/documents.rs) and [listed losses](../tests/tools.spec.js) | Independent editor round trips |
| R18 | [Word revisions and tables](../tests/tracked.rs)                                          | Microsoft Word acceptance and rejection                             |
| R19 | [Writer keeps what Word keeps](../tests/writer.rs), [opened in LibreOffice](DEVELOPMENT.md#writer-exchange) | Files from other versions of Writer |
| R20 | [Copies and column export](../tests/projects.spec.js)                                     | Inspect recipients’ files in Word and Writer                        |
| R21 | [Suggestion acceptance and undo](../tests/comments.spec.js), [several authors and edited returns](../tests/comments.rs) | Returns from Microsoft Word |
| R22 | [Margin reflow, paired pages, overlay and print](../tests/editor.spec.js), [approved pages](../fixtures/pages/README.md) | Native printing                                                     |
| R23 | [English and French scenarios](../tests/release.spec.js)                                  | French speaker review of every surface                              |
| R24 | [Keyboard and toolbar](../tests/editor.spec.js), [every command by keyboard](../tests/tools.spec.js), PDF tags | WCAG 2.2 AA audit, screen readers and both key layouts |
| R25 | [Mac trial list](DESKTOP.md#to-try-on-a-real-mac)                                         | Fresh install on Apple silicon                                      |
| R26 | [Desktop bridge tests](../tests/desktop.spec.js)                                          | Install and launch Windows and Linux packages                       |
| R27 | [Old projects](../tests/versions.rs), [joins](../tests/join.spec.js), backup restore and the copy before an upgrade | Actual sync conflicts and cross-device transfer |
| R28 | [Typing](../bench/typing.js), six-source timings and one large comparison | Reference hardware, 30 runs and memory |
| R29 | [Hostile inputs](../tests/documents.rs) and [offline recovery](../tests/release.spec.js)  | Native network and crash-log inspection                             |
| R30 | [Every wording, pictures, raw inspection](../tests/removal.rs) | Physical disks, and old backups people keep |
| R31 | [Receipts and unmarked changes](../tests/documents.rs)                                    | Edited files from Microsoft Word                                    |
| R32 | [Separate contribution](../tests/documents.rs)                                            | Timed chapter assembly in both languages                            |
| R33 | [Ordered series](../tests/documents.spec.js)                                              | Check manual ordering with users                                    |
| R34 | [Five departments and ordered additions](../tests/points.rs)                              | Review ordering after further revisions                             |
| R35 | [Git graph and strict verification](../tests/store.rs)                                    | Recipient inspection for originals and sensitive history            |

## Scenario coverage

The [core scenarios](../tests/points.rs) exercise three sessions with a late mandate, two reviewers changing a payment deadline and five departments contributing to a plan. The reviewer test reopens the store before resolving the conflict, checks each part of the clean DOCX for a private marker, generates a French comparison and re-exports the original terms. The [browser release suite](../tests/release.spec.js) covers shorter versions of the negotiation and assembly tasks. Run the full scenarios manually, including the wrong base, restart, duplicate clause and late revision variants.

## Rehearsal

1. Resolve the open gates and review outstanding dependency alerts. Freeze one commit. Follow [Development](DEVELOPMENT.md) for checks, large fixtures and Writer. Keep the original projects unchanged.
2. Build all packages from that commit. Collect the four files and a trusted copy of `SHA256SUMS.txt` in a clean directory. Run `npm run verify:release -- DIRECTORY`. Checksums detect damaged downloads. They cannot establish who published the manifest.
3. On each supported system install into a fresh profile, open [each earlier project](../fixtures/projects/README.md), compare its reference hashes, edit a copy, back up, restore into another fresh profile and verify the graph. The two current fixtures use the same schema. Record a separate migration result when the schema changes.
4. Run all three [PRD scenarios](PRD.md#reference-scenario-a-negotiation-over-three-sessions) in both languages. With networking disabled, exercise a session on a second screen. Inspect logs, exports and the audience screen for synthetic private markers. Keep identifiers and document contents out of the evidence.
5. Obtain consent for [moderated sessions](PRD.md#how-success-will-be-measured) with at least five participants per language, including newcomers to Git. Record counts separately by language. Require four of five to complete the negotiation, four of five to explain changes in 30 seconds and four of five to find the changed amount in 60 seconds. Time room publication against 20 seconds. Everyone must predict the exported version and comment inclusion. Record wrong decisions and missed edits separately.
6. Only after sign-off, publish approved bilingual notes. Download the published packages into an empty directory and repeat verification, installation and the scenarios. Stop distribution and withdraw the affected build for any data loss or privacy defect.

## Draft tester notice

**English.** Use public or fictional documents and keep your originals. Projects are unencrypted and may include deleted wording, comments and original files. Protect backups with device encryption. Before sharing, export a clean document and open it in the recipient’s editor. Check comments, tracked changes, layout and missing fonts. Keep private notes separately. Masking cannot guarantee permanent removal.

**Français.** Utilisez des documents publics ou fictifs et conservez les originaux. Les projets ne sont pas chiffrés et peuvent contenir du texte supprimé, des commentaires et les fichiers d’origine. Protégez les sauvegardes en chiffrant le disque. Avant tout envoi, exportez une copie propre et ouvrez-la dans le logiciel du destinataire. Vérifiez les commentaires, le suivi des modifications, la mise en page et les polices manquantes. Conservez les notes privées séparément. Le masquage ne garantit pas la suppression définitive.

## 0.3.0 checks in progress

Run `npm run bench:measure` for the compressed sizes and the two Chromium measurements in sequence. A size over 105% of the rounded baseline or typing over budget fails the command. These are browser observations only. The Mac measurements still need 30 runs on the reference machine.

On a Mac with Word closed, run `python3 bench/word.py FOLDER` on a folder of fictional DOCX files. It records the version of Word, then saves each file, and accepts and refuses all changes where there are some, always on copies. Word asks once for access to the working file. `--no-pdf` takes about a second for each file. With PDF, Word needs about 20 seconds, and it may use the online service of Microsoft, so never use private files. Do not stop the script while Word makes a PDF: the conversion can stay open there.

### Microsoft Word, 1 January 2027

Word 16.118.1 for Mac, macOS 27.3, with the 14 [fictional files](../fixtures/documents) and, for each, our clean copy, a copy with comments, one with an edit and one with that edit tracked.

| Promise | Result |
|---|---|
| Word opens our copy | All 56 copies opened, were saved and closed without an error |
| Nothing changes by itself | The words stayed the same in 69 of 70 files. In `en-mixed`, Word brought an automatic date up to date in the original |
| Changes survive | In all 14, accepting all gave our new version and refusing all gave the earlier one |
| It looks the same | In PDFs made by Word, 11 of 14 clean copies had not one different pixel. `en-mixed` shows its hidden text and an ordinary date, and `en-objects` rebuilds a drawing: DocGit warns of these. `fr-library-returned` differs by the marks of its tracked changes |
| Comments survive | In two more files, in English and French, two comments each kept their words, author and date. Answers to comments were not tried. The clean copies had none |
| An edit stays local | The 14 originals, saved again by Word, came back with the same lines, with one edit too |

**Not proven by this.** The files are short, and none was written in Word from the start: the 20 of the [plan](IMPLEMENTATION_PLAN.md#m1-measure-first) do not exist. The owner decided on 1 January 2027 to release 0.3.0 with these checks. Word was driven by a script, which may hide a message that a person would see. Word for Windows was not tried.

For a local, in-memory check, run `cargo run --locked --example word_check -- FOLDER/*.docx`. Output uses input order and reports counts and categories only: `plan`, `edit_plan` and `tracked_plan` count the passages kept, shaped and made anew. `--save FOLDER` before the files writes the clean copies, to open them in Word or compare their PDFs. On Linux, three privately supplied files reopened with matching imported lines and page settings in clean and commented exports. The commented export of the tracked specimen kept 32 comments. Clean copies contained no comments or revisions. Existing revisions are flattened in both modes. The reader flagged numbering, cells, flow, frames, headers, bookmarks, inline objects and styles across these files. Input files are deliberately excluded from the repository. This check compares DocGit’s interpretation on each side. It cannot verify pagination or losses at import.
