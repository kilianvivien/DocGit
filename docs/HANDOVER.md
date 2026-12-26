# Handover

Written on 26 December 2026, at the end of the first stretch of [Phase 09](IMPLEMENTATION_PLAN.md#phase-09-comments-suggestions-and-full-exchange). Bring it up to date, or replace it, at the end of each stretch.

## Where things stand

Everything below is on `main`. The last release, [alpha 2](https://github.com/kilianvivien/DocGit/releases/tag/v0.1.0-alpha.2), was made before it.

- **Editor:** fonts, size, colours, spacing, clause numbers, contents, signature blocks, merged cells, pictures, headers and footers, page numbers.
- **Pages:** page view, two pages side by side, zoom, PDF export.
- **Compare:** a table without any preparation, and compromises written in their cell.
- **Comments and suggestions:** they follow their words, need a place when those are gone, and are committed and merged with the text. Open comments go to Word and come back once.
- **Window:** one line of tools with the others behind **⋯**, a menu on the right mouse button in the text, a guide with drawings, a name and shortcuts in the settings.

## Not built yet

1. **ODT**, reading and writing, with the reference scenario. This is the largest part left of Phase 09.
2. Private notes, and comments on a change.
3. A suggestion as a tracked change in Word. It goes as a comment with the proposed words.
4. Column widths, pictures in tables and headers, printing, tagged PDF.
5. A deeper guide, more settings, and a second pass over each screen. See [the owner’s list](IMPLEMENTATION_PLAN.md#asked-for-by-the-owner).

## Not checked

- **The Mac app.** Its Swift code changed since alpha 2 and has not been compiled. GitHub’s runners are out of reach until early January 2027.
- **Microsoft Word.** Files were checked in DocGit and LibreOffice Writer only.
- Windows, Firefox and WebKit since alpha 2, and **Paste** from the right-click menu in the Mac and Linux windows.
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
4. Start ODT.
