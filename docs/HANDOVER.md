# Handover

Updated during [Phase 11](IMPLEMENTATION_PLAN.md#phase-11-windows-linux-and-portable-projects). The gates of [Phase 09](IMPLEMENTATION_PLAN.md#phase-09-comments-suggestions-and-full-exchange), [Phase 10](IMPLEMENTATION_PLAN.md#phase-10-larger-negotiations) and Phase 11 are open. Update this file at the end of each stretch. The latest published desktop build at the start of this work was [alpha 2](https://github.com/kilianvivien/DocGit/releases/tag/v0.1.0-alpha.2).

## Phase 09

- The editor supports fonts, colours, spacing, numbered clauses, contents, signature blocks, tables, pictures, headers, footers, page numbers and side-by-side pages. Unequal column widths pass through DOCX. New documents can have default paper and text sizes. An optional setting adds a short version ID to exported filenames.
- The guide includes a worked negotiation. Browser printing uses the page view. The PDF has basic tags for text and figures. Check semantic structure, reading order and screen readers. Desktop printing, pictures inside cells and headers, richer export preferences and another usability pass remain on [the owner’s list](IMPLEMENTATION_PLAN.md#asked-for-by-the-owner).
- Public comments and suggestions follow the text through commits and merges. Uncertain anchors need placement. Session can attach a discussion to an uncommitted passage edit. Deleted passages and structural changes still need anchors. Private notes have separate history in local storage on this device. They stay out of copies, Git and the room. Clearing site data loses these notes.
- Export one eligible suggestion as a tracked change, or send open comments. Check multiple simultaneous suggestions and edited returns in both languages before closing the gate.
- [ODT](../src/formats/odt.rs) supports paragraphs, headings, basic lists, simple tables, annotations and tracked text changes within corresponding paragraphs. The reference negotiation uses a Writer contribution. LibreOfficeDev 26.8 reopened and saved a bilingual tracked sample and DocGit recovered both readings. See [Development](DEVELOPMENT.md). Formatting and layout can change. Complex tables, pictures, footnotes, contents and structural revisions need further work. Keep originals.

## Phase 10

- Review and reorder files before importing them as successive commits. Use partial commits to choose what to keep, or take an individual change from Compare. The six-source test with 200 open points passed in the core and in Chromium across all views. Run the [browser check](DEVELOPMENT.md#six-source-negotiation) after building. Exercise every view on the large fixture and measure the [performance budgets](PRD.md#proposed-performance-budgets) on reference hardware.
- [HTML reports](../src/report.rs) cover committed session points, a comparison and the last first-parent change to each passage. Reports can disclose deleted text. [Git export](../src/store/git.rs) creates a zipped bare SHA-256 repository with reachable branch and tag history, including any committed originals. Private notes are always excluded. The store test checks the graph with Git and runs `git fsck --strict`.
- [Cleanup](../src/store/maintenance.rs) counts at least 90 days from first observing an unused object. Exact masking previews changed files and commit IDs before rewriting a fully committed project. It refuses embedded originals, pictures and unused objects awaiting cleanup. A store test checks a later backup. **Do not rely on this to sanitize a project.** Finish the [removal model](DEVELOPMENT.md#permanent-removal-experiment), including a fresh replacement file, original-file handling, occurrence review, interruption tests and checks for text split across formatting. Older backups and private notes remain separate.

## Phase 11

- **Join another copy…** in the project menu brings the branches of a second copy of the project beside ours, with their uncommitted text. It shows a preview, merges nothing and is undone in one step. The rules are in [`src/store/join.rs`](../src/store/join.rs) and the [architecture](ARCHITECTURE.md#9-the-file-on-disk). Deleted branches and the undo log of the other copy are not brought. The message about a sync conflict points to it.
- [Projects written by alpha 1 and alpha 2](../fixtures/projects/README.md) are fixtures. Add one for each release. Both have the same storage version as today, so upgrades and the recoverable copy before them remain to be built with the first new version.
- Still to do: signed desktop updates, real moves between systems, removable disks, screen readers on each system, and a review by a French speaker. Updates need a signing key. The owner has to decide where it is kept.

## Updates

The [web demo](WEB_PROTOTYPE.md) checks a same-origin build ID on startup, return to the tab and every five minutes while visible. Reload saves pending document edits and warns about discussion drafts. Later dismisses that build for the tab. Settings can turn checks off. Tabs running older code need a manual refresh once. Desktop updates through signed GitHub Releases are [planned for Phase 11](IMPLEMENTATION_PLAN.md#phase-11-windows-linux-and-portable-projects).

## Not checked

- **The Mac app.** Its Swift code changed since alpha 2 and has not been compiled. GitHub’s runners are out of reach until early January 2027.
- **Microsoft Word.** Files were checked in DocGit and LibreOffice Writer only.
- **Join another copy…** in a real synced folder, and through the system dialogs of the three apps. Tests play the dialogs.
- Windows, Firefox and WebKit since alpha 2, and **Paste** from the right-click menu in the Mac and Linux windows.
- One browser test is unstable: “the tools stay on one line” in [`editor.spec.js`](../tests/editor.spec.js) lost the focus of the toolbar menu in about half of the runs, in the Chromium of the cloud machine. It did so before Phase 11 as well. The cause was not looked for.
- GitHub reports four [vulnerable dependencies](https://github.com/kilianvivien/DocGit/security/dependabot) on `main`, seen before this push. `npm audit` finds none now. The Rust ones were not looked at.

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

[Development](DEVELOPMENT.md) has the rest, such as the check in Writer. Where to look: [`src/comments.rs`](../src/comments.rs) for discussions, [`src/formats/`](../src/formats) for files, [`web/toolbar.ts`](../web/toolbar.ts) and [`web/context.ts`](../web/context.ts) for the tools and menus.

## First next time

1. Build on the Mac and go through the [trial list](DESKTOP.md). Fix what does not compile.
2. Open a Word copy with comments and one with tracked changes in Microsoft Word.
3. Once the runners are back, check that `checks.yml` and `desktop.yml` pass on `main`, then publish alpha 3.
4. Decide who holds the key that signs desktop updates, then build them.
5. Finish the exchange and removal cases above and record the large-fixture results before closing the gates.
