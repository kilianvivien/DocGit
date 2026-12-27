# Session handover

Read [AGENTS.md](../AGENTS.md) first and sync main. This session started from `439c48e`. See the [roadmap](IMPLEMENTATION_PLAN.md) and [build instructions](HANDOVER.md#build-and-check).

## Where work stopped

- Tracks now has one Explore action for history search (F1), following a clause (F2) and preparing minutes (F8). See `web/explore.ts`, the snapshot request in `src/project.rs` and `src/points.rs`. Search includes reachable merge parents. Clause history and minutes follow the first parent. Ambiguous successors require a choice.
- Figure filters (F3) are in `web/figures.ts`. Check before sending (F11) is in `web/preflight.ts`. Remember filename choices by format. Always ask again about omissions and comments.
- Guide and onboarding share the tour. The glossary uses “Glossary” and “Glossaire”. The demo build copies the desktop SVG and ICO into dist.
- In the positions table, Word and PDF export the visible columns in landscape. The DOCX has a coloured header, alternating rows, a distinct compromise column and a narrow reference column. Preserve reference IDs for returned edits. See `web/points.ts`, `web/projects.ts`, `src/project.rs` and `src/formats/export.rs`.

## Resume with Settings

The user wants calm, intuitive screens and control of local storage. The new storage action in `web/projects-worker.ts` and `desktop/src/lib.rs` returns project IDs and sizes. The settings UI is unfinished. No placeholder controls are shown.

1. In `web/app.ts`, load sizes only when the Storage category opens. Keep the existing usage and persistence message. In `web/projects.ts`, match entries by file ID. Show unknown sizes gracefully and test reading inactive projects without disturbing the current connection.
2. Use collapsed project rows. Reuse open, backup, maintenance and confirmed deletion flows. Distinguish desktop file removal from removing a recent entry. Test cancellation, unsaved edits, storage denial and damaged projects. Never clear unrelated site data.
3. Consider zoom and reduced motion in Appearance, then text format and per-format filename defaults in Documents. Reuse magnify and the existing export preferences. The tour already listens for motion changes. Keep both languages and keyboard navigation in sync.
4. Verify the guide on small screens, favicon delivery, and long multipage tables in Word and a PDF reader. Check French labels, wide tables and importing an edited Word copy. Native desktop UI and installed Office applications were not exercised here.

## Test record

Earlier in the session the focused Rust suites for points, comments, map and removal passed, as did a separate 500-commit search and removal test. The first Chromium run passed 142 of 143 tests before the final guide and export edits. The agent comparison at `tests/agent.spec.js:43` showed “No change to the text” under parallel load. Recheck under load even if a serial rerun passes. Run the full suite and workspace Clippy again after Settings work.

At wrap-up the web build, Rust formatting, relative documentation links and diff checks passed. The agent test passed alone. Both focused Chromium checks passed for bilingual keyboard help and the table workflow including Word and PDF downloads. The focused Rust landscape receipt test passed before the final wide-table width adjustment.
