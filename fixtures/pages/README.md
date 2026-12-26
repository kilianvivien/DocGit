# Reference pages

Three fictional documents and the pages expected for them. They hold what print and PDF have to get right.

**Still to do:** Claude looked at this first set on 26 December 2026. The owner has not approved it yet.

| Source                             | What it holds                                                                                                                           |
| ---------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| [`en-ferry.json`](en-ferry.json)   | A4. Contents, articles, clauses, lists, marks, footnotes, a table over two pages, and pictures in the text, in a cell and in the header |
| [`fr-marche.json`](fr-marche.json) | US Letter on its side. French spaces and accents, justified text, spacing, joined cells and Arial                                       |
| [`fonts.json`](fonts.json)         | A font that no computer has, and a sign that no font of DocGit has                                                                      |

[`approved`](approved) has, for each of them, the place of every word (`.json`, one item on a line), the PDF, and a picture of each page drawn from the PDF at 72 pixels per inch.

Only the [fonts of DocGit](../../fonts) take part, so the pages are the same on every computer.

- `cargo test --test reference` makes the pages and the PDF, and compares them exactly.
- `npx playwright test reference` does the same in the browser, then compares what it would print with the pictures. Letters are smoothed differently there, so this comparison leaves some room.

## Renew them

When a change of the pages is intended, write them again. This needs `pdftoppm`, from Poppler:

```bash
DOCGIT_APPROVE=1 cargo test --test reference
```

Look at every page that changed before you commit it. An approved page that nobody has looked at checks nothing.
