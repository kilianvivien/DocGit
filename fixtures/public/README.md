# Published agreements

Nine published licence texts, used as real drafts with real revisions. They contain no private data and are not the licence of DocGit, which is in [LICENSE](../../LICENSE).

| Files | Text | Copied from |
|---|---|---|
| `cecill-1.0-fr`, `cecill-1.1-en`, `cecill-2.0-en`, `cecill-2.1-en` | CeCILL, by CEA, CNRS and Inria | npm package `spdx-license-list` 6.12.0 |
| `cecill-2.0-fr` | CeCILL, French version | Ubuntu 24.04 package `tralics` |
| `eupl-1.1-en`, `eupl-1.2-en` | European Union Public Licence | npm package `spdx-license-list` 6.12.0 |
| `liliq-p-1.1-fr`, `liliq-r-1.1-fr` | Licence Libre du Québec | npm package `spdx-license-list` 6.12.0 |

Each line is one block. Wrapped lines were joined, repeated spaces reduced to one, and lines of dashes dropped. Four paragraphs of `cecill-1.0-fr` that were broken in the middle were joined again. No word was changed. `cecill-1.1-en` keeps two paragraphs joined, as in its source.

[expected.json](expected.json) gives the matches. Each run is `[returned line, original line, count]`, counted from zero. `null` is an addition. A list gives every answer a careful reader could accept, for a paragraph that was split or joined.

The matches were written by Claude from reading the texts, before the matcher ran on them. A drafter has not checked them. The last pair was matched only after the thresholds were fixed.
