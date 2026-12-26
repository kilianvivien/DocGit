# Handover

## Start here

Follow the [repository instructions](../AGENTS.md) to fetch and verify main before starting a new task. [Phase 13](IMPLEMENTATION_PLAN.md#phase-13-qualify-and-release-v1) qualification started on top of `d494583`, which combines the Phase 11 join and compatibility work with page comparison. Earlier gates remain open. The latest published desktop build at the start of this work was [alpha 2](https://github.com/kilianvivien/DocGit/releases/tag/v0.1.0-alpha.2).

See the [qualification record](QUALIFICATION.md) for all 35 requirements, the three scenario checks, remaining evidence and a bilingual tester notice. No candidate is frozen. Verify four downloaded packages with `npm run verify:release -- DIRECTORY` using a trusted checksum manifest. All four published alpha 2 packages matched their checksums. Neither the installers nor the apps were run.

The Linux run passed 158 Rust tests, 92 Chromium tests, Clippy, the web build and the Writer ODT round trip. Six sources and 200 points worked across all views. After caching numbering and avoiding unnecessary heading scans, the typing 95th percentile fell from 191.8 ms to 45.4 ms in one cloud run on the 150,000-word fixture. See [measurements](QUALIFICATION.md#performance-observations).

**The GitHub workflows are turned off.** The owner asked for it on 26 December 2026. GitHub was not starting their jobs for this account, and marked every one as failed after two seconds. The red marks on earlier commits say nothing about the code. Checks, Desktop and Release are disabled in the Actions settings of the repository, and their files are unchanged. Until they are back, run the [checks](#build-and-check) by hand. To turn them on again, use **Enable workflow** on the page of each one, or:

```bash
for name in checks desktop release; do gh api -X PUT "repos/kilianvivien/DocGit/actions/workflows/$name.yml/enable"; done
```

**What to do next.** Without a Mac, Word or a decision from the owner:

1. Run the keyboard checks on available platforms and record the results against R24.
2. Test the wider [Phase 10](#phase-10) removal model against the application, including multiple historical wordings and raw backup inspection.
3. Test several suggestions at once and edited returns, in both languages, for the gate of [Phase 09](#phase-09).
4. Build the recoverable copy that must precede a storage upgrade, before the format first changes.
5. Repeat tracked typing and measure the [performance budgets](PRD.md#proposed-performance-budgets) on the large fixture. Results from a cloud machine do not close the gate.

With the owner:

1. Decide who holds the key that signs desktop updates, and where. A secret in GitHub Actions is simple, but whoever can change the release workflow can sign a build. A key on the owner’s computer is safer, and each release is then signed by hand. Updates cannot be built before this.
2. Build on the Mac and go through the [trial list](DESKTOP.md#to-try-on-a-real-mac). Fix what does not compile.
3. Open a Word copy with comments and one with tracked changes in Microsoft Word.
4. Once the account can run them, enable the workflows, check that they pass on `main`, then publish alpha 3 and add [its project](../fixtures/projects/README.md) to the fixtures.

## Phase 11 and Phase 12

- Browser and desktop exports now suggest names that avoid Windows device names and leave room for extensions on disks with byte limits. The project title stays intact. Desktop recovery stops on filename lookup errors and leaves a failed copy attempt alone. Check the destination for incomplete files after disk errors.
- In Tracks, select two versions under Changes and choose **Compare pages**. The [page viewer](../web/pages.ts) pairs pages by number at the same scale. Orange and blue mark differing drawing items, including text moved by reflow. A new page can shift all following pairs. The overlay has a keyboard-adjustable opacity slider. Page setup changes alone offer no text decision.
- Browser print requests the document’s paper and orientation. Chromium printed a landscape Letter fixture with the expected dimensions and page count. The Linux workspace tests, Clippy, web build and nine focused Chromium cases passed, including a French wording change, a margin-only commit and a project transfer through native SQLite.
- Neither gate is closed. Test actual systems, removable media, assistive technology and keyboard layouts. Desktop printing now uses the page view through the system print dialog, with a WKWebView print operation on macOS. Verify native output on each platform. Signed desktop updates and pre-upgrade backups remain open. Compare approved print and PDF fixtures with pinned fonts, including missing-font cases.

## Phase 09

- The editor supports fonts, colours, spacing, numbered clauses, contents, signature blocks, tables, pictures, headers, footers, page numbers and side-by-side pages. Unequal column widths pass through DOCX. New documents can have default paper and text sizes. An optional setting adds a short version ID to exported filenames.
- The guide includes a worked negotiation. Browser printing uses the page view. The PDF has basic tags for text and figures. Check semantic structure, reading order and screen readers. Native print verification, pictures inside cells and headers, richer export preferences and another usability pass remain on [the owner’s list](IMPLEMENTATION_PLAN.md#asked-for-by-the-owner).
- Public comments and suggestions follow the text through commits and merges. Uncertain anchors need placement. Session can attach a discussion to an uncommitted passage edit. Deleted passages and structural changes still need anchors. Private notes have separate history in local storage on this device. They stay out of copies, Git and the room. Clearing site data loses these notes.
- Export one or all eligible suggestions as tracked changes in DOCX or ODT. Overlaps require separate exports. Tests check repeated wording, authors and unchanged returns. Check edited returns in both languages before closing the gate.
- [ODT](../src/formats/odt.rs) supports paragraphs, headings, basic lists, simple tables, annotations and tracked text changes within corresponding paragraphs. The reference negotiation uses a Writer contribution. LibreOfficeDev 26.8 reopened and saved a bilingual tracked sample and DocGit recovered both readings. See [Development](DEVELOPMENT.md). Formatting and layout can change. Complex tables, pictures, footnotes, contents and structural revisions need further work. Keep originals.

## Phase 10

- Review and reorder files before importing them as successive commits. Use partial commits to choose what to keep, or take an individual change from Compare. The six-source test with 200 open points passed in the core and in Chromium across all views. Run the [browser check](DEVELOPMENT.md#six-source-negotiation) after building. Exercise every view on the large fixture and measure the [performance budgets](PRD.md#proposed-performance-budgets) on reference hardware.
- [HTML reports](../src/report.rs) cover committed session points, a comparison and the last first-parent change to each passage. Reports can disclose deleted text. [Git export](../src/store/git.rs) creates a zipped bare SHA-256 repository with reachable branch and tag history, including any committed originals. Private notes are always excluded. The store test checks the graph with Git and runs `git fsck --strict`.
- [Cleanup](../src/store/maintenance.rs) counts at least 90 days from first observing an unused object. Exact masking previews occurrences in history and working copies. It stops on pictures or unused objects. Embedded originals require separate consent to remove all of them. A stale preview or failed rewrite leaves history intact. Rebuilding the SQLite file happens after commit and can fail independently. **Do not rely on this to sanitize a project.** The [removal model](DEVELOPMENT.md#permanent-removal-experiment) covers more historical variants. Older backups and private notes remain separate.

## Phase 11

- **Join another copy…** in the project menu brings the branches of a second copy of the project beside ours, with their uncommitted text. It shows a preview, merges nothing and is undone in one step. The rules are in [`src/store/join.rs`](../src/store/join.rs) and the [architecture](ARCHITECTURE.md#9-the-file-on-disk). Deleted branches and the undo log of the other copy are not brought. The message about a sync conflict points to it.
- [Projects written by alpha 1 and alpha 2](../fixtures/projects/README.md) are fixtures. Add one for each release. Both have the same storage version as today, so upgrades and the recoverable copy before them remain to be built with the first new version.
- Still to do: signed desktop updates, real moves between systems, removable disks, screen readers on each system, and a review by a French speaker. Updates need a signing key. The owner has to decide where it is kept.

## Updates

The [web demo](WEB_PROTOTYPE.md) checks a same-origin build ID on startup, return to the tab and every five minutes while visible. Reload saves pending document edits and warns about discussion drafts. Later dismisses that build for the tab. Settings can turn checks off. Tabs running older code need a manual refresh once. Desktop updates through signed GitHub Releases are [planned for Phase 11](IMPLEMENTATION_PLAN.md#phase-11-windows-linux-and-portable-projects).

## Not checked

- **The Mac app.** Its Swift code changed since alpha 2 and has not been compiled. It also uses the shared core, which changed since.
- **Microsoft Word.** Files were checked in DocGit and LibreOffice Writer only.
- **Join another copy…** in a real synced folder, and through the system dialogs of the three apps. Tests play the dialogs.
- Windows, Firefox and WebKit since alpha 2, and **Paste** from the right-click menu in the Mac and Linux windows.
- Check the overflow menu with a physical keyboard. In Chromium, switching to a narrow screen let the sidebar and pane animations move tools during arrow-key navigation. “The tools stay on one line” failed twice in five runs. With width transitions disabled at narrow sizes, eight repeat runs passed.
- GitHub reported four [dependency alerts](https://github.com/kilianvivien/DocGit/security/dependabot) on `main` at `d494583`, including one critical and one high. The integration received HTTP 403 for alert details. `npm audit --omit=optional` found none in its scope. Review all four before release.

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

[Development](DEVELOPMENT.md) has the rest, such as the check in Writer. Where to look: [`src/comments.rs`](../src/comments.rs) for discussions, [`src/formats/`](../src/formats) for files, [`src/store/join.rs`](../src/store/join.rs) for joining copies, [`web/projects.ts`](../web/projects.ts) for the project menu, [`web/toolbar.ts`](../web/toolbar.ts) and [`web/context.ts`](../web/context.ts) for the tools and menus.
