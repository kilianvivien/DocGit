# Local prototype

Use Git, Python 3.9+, Node 24.22.3 and rustup. The [toolchain file](../rust-toolchain.toml) selects Rust 1.92.0, Clippy, rustfmt and the WebAssembly target. From the repository root run

```sh
npm ci --ignore-scripts
# Skip this line when /usr/bin/chromium is installed.
npx playwright install chromium
npm test
npm start
```

GitHub Actions uses Chrome preinstalled on the Ubuntu 24.04 runner. To choose another installed Chromium executable locally, set `DOCGIT_BROWSER` to its absolute path.

Open the local server on port 4173. Run `npm run build` after source changes. The server serves only `dist/`. The standalone browser tests use port 4174. The build checks both language catalogs with TypeScript and fails on missing keys. The test command also checks formatting, Clippy, native tests and Chromium behavior.

Choose **Start from a document** and pick a `.docx`, `.odt`, `.md` or `.txt` file. Its text and structure become the first commit, with the file beside it. To try it without a document of your own, use the [fictional ones](../fixtures/documents): start from `en-ferry-original.docx`, then import `en-ferry-returned.docx`.

To try a round trip, open [terms.md](../fixtures/documents/terms.md). Choose **Export > Export Word copy…** in the ⋯ menu and download the file. Import it again to see the receipt and an empty change list. Commit edits before exporting, or open a past version in Tracks to export that version. **Show the changes since** makes a copy with Word’s tracked changes.

**Import documents**, at the bottom of the sidebar, opens a review. Dropping the file on the window does the same. The review shows the version the file started from and why, the changes, and what the file holds that is not read. Choose another version if DocGit is wrong. The commit button stays off while no version is chosen. When a passage cannot be matched with certainty, **Which passage was it?** links it to an original or confirms that it is new. **Commit to** puts the document on the branch of its source. The branch on screen does not change. **Undo import**, in the ⋯ menu, takes it back. In **Tracks**, a received document is compared with the version it started from, and **Save a copy** returns the original file.

Select or drop several Word or Markdown files into an open project to review them in any order. Closing the list clears the waiting files. Cancelling a review discards that review. The waiting list stays in memory.

Choose **Separate contribution** for an independent chapter. Check the target version. Choose the beginning, a section end or **Leave out** for each passage. Commit creates a new branch with two commits in one transaction. The first preserves the original and the second places the selected blocks in source order. The current branch stays as it was. A review closed halfway goes on when you choose the same file again on this device.

The two arrows beside DocGit undo and redo project actions. Hover or focus to identify the action. The ⋯ menu provides the same commands. Repeated clicks go back or forward in order. A new history action clears redo. Undoing a commit keeps edits on the page. Undoing an import removes its effect in one step. The editor’s own undo applies to typing.

A change made only of spaces or tabs of one kind has a visible label. The characters themselves are kept.

Choose **New project** to start from an empty page or a pasted text. The toolbar has styles, bold, italic, underline, strikethrough, links, footnotes, tables and search. It stays on one line: the tools of a table come with the table, and what does not fit is behind **⋯**. The right mouse button offers what fits the place. With Shift, it gives the menu of the system, with its spelling. The **Aa** button hides or shows it. A bar in the margin marks what was written since the last commit, and **Show changes** adds the words. The outline in the sidebar leads to each heading. Its arrows move an article with everything under it.

| Keys                      | Action                                                                 |
| ------------------------- | ---------------------------------------------------------------------- |
| Ctrl or ⌘ + B, I, U, K, F | Bold, italic, underline, link, find and replace                        |
| Ctrl or ⌘ + Shift + P, F1 | Every command, by name                                                 |
| Ctrl or ⌘ + Alt + 0 to 4  | Text, headings 1 to 3, numbered article                                |
| Ctrl or ⌘ + Alt + F       | Footnote. Enter goes back to the text                                  |
| Alt + ↑ or ↓              | Move the paragraph, or the article from its heading                    |
| Tab, Shift + Tab          | Level of a list item, next or previous cell. Elsewhere, leave the text |
| Shift + Enter             | Line break                                                             |

Projects are saved in this browser. The text is saved 0.8 s after a pause and every 8 s during typing. **Commit** shows the changes before adding them to the history. The ⋯ menu holds branches, undo, the Word export and project deletion. The icons at the bottom of the sidebar import documents, download the project, and open the guide and the settings. Without the sidebar, the menu has them. The right mouse button, or the menu key, gives the actions of a project, a branch or a station. **Tracks** shows the history as a railway map. Choose a station to see its changes, read it, compare it with any other version, tag it, restore it, or start a branch from it. Hide the sidebar to write on a plain page. **Download project** gives a `.docgit` file, and **Open project** adds a copy of one. Browsers may clear their storage, so keep a downloaded copy. Settings shows how much is used.

The last button of the toolbar shows the pane on the right, with **Points** and **Lens**. The page and the pane follow each other. Open **Points** on the receiving branch after committing any edits. Under **Add positions from other branches**, choose one or more branches. **Take in positions** keeps their alternatives for review. **Merge branches** applies independent edits and opens points for conflicts. Check the preview, then commit it or choose **Back**. Expand a point to propose wording, then record agreement or approval separately. **Clause history** shows the commits behind a passage.

Choose **Compare** beside **Tracks**, then **Table**, to compare positions. Before anyone makes points, the table shows how the branches differ from their common version, with one button for the next step. Open **Filter** to reorder or hide them. Click a compromise to write it in its cell: Enter keeps it and Escape forgets it. **Review changes** then proposes everything that was written in one commit. A settled point has to be reopened first, and the columns of the sources stay as they were sent. Expand a point in the compromise column to settle it. In **Room preview**, prepare the public wording, select any positions to include and check the preview. Only **Show this to the room** updates the separate display. **Clear room** blanks it. In **Session**, compare with the last session and close with a commit.

## Essai en français

Exécutez les commandes ci-dessus à la racine du dépôt. Ouvrez le serveur local sur le port 4173. Si nécessaire, choisissez **Français** dans **Réglages** (en bas du volet latéral). Choisissez **Partir d’un document**, puis un fichier `.docx`, `.odt`, `.md` ou `.txt`. Son texte et sa structure deviennent le premier commit, accompagné du fichier. Pour un essai, prenez les [documents fictifs](../fixtures/documents) : partez de `fr-library-original.docx`, puis importez `fr-library-returned.docx`.

Pour essayer un aller-retour, ouvrez [terms.md](../fixtures/documents/terms.md). Dans le menu ⋯, choisissez **Exporter une copie Word…**. Réimportez le fichier téléchargé pour vérifier que DocGit le reconnaît et ne signale aucun changement. Validez vos modifications avant l’export ou ouvrez une ancienne version dans Pistes pour exporter celle-ci. **Montrer les modifications depuis** produit une copie avec le suivi des modifications de Word.

**Importer des documents**, en bas du volet latéral, ouvre une vérification. Vous pouvez aussi déposer le fichier sur la fenêtre. Elle indique la version de départ et la raison de ce choix, les changements, et ce que le fichier contient sans que DocGit le lise. Choisissez une autre version si nécessaire. Quand un passage n’est pas reconnu avec certitude, **Quel passage était-ce ?** permet de le relier à l’original ou de confirmer qu’il est nouveau. **Valider sur** place le document sur la branche de sa source. La branche affichée ne change pas. **Annuler l’import**, dans le menu ⋯, revient en arrière. Dans **Pistes**, **Enregistrer une copie** rend le fichier d’origine.

Sélectionnez ou déposez plusieurs fichiers Word ou Markdown dans un projet ouvert. Vous pouvez les examiner dans l’ordre souhaité. Fermer la liste retire les fichiers en attente. Pour un chapitre indépendant, choisissez **Contribution distincte** et vérifiez la version de destination. Placez chaque passage au début ou en fin de section, ou choisissez **Écarter**. La validation crée une branche avec deux commits, le document reçu puis le texte assemblé. La branche active reste intacte. Si vous fermez l’examen en cours de route, choisissez de nouveau le même fichier sur cet appareil pour continuer.

Les flèches à côté de DocGit et le menu ⋯ permettent d’annuler et de rétablir les actions du projet dans l’ordre. Une nouvelle action sur l’historique efface la liste des actions à rétablir. Annuler un commit conserve le texte sur la page. Une annulation suffit pour revenir sur un import entier. L’éditeur garde sa propre commande d’annulation pour la saisie.

Une étiquette signale les changements portant uniquement sur des espaces de même type ou des tabulations. Les caractères sont conservés.

Choisissez **Nouveau projet** pour partir d’une page vide ou d’un texte collé. La barre d’outils propose les styles, le gras, l’italique, le souligné, le barré, les liens, les notes, les tableaux et la recherche. Elle tient sur une ligne : les outils d’un tableau viennent avec lui, et ce qui ne tient pas se trouve derrière **⋯**. Le bouton droit de la souris propose ce qui convient à l’endroit. Avec Maj, il ouvre le menu du système et son orthographe. Le bouton **Aa** la masque ou l’affiche. Un trait dans la marge signale ce qui a été écrit depuis le dernier commit, et **Afficher les changements** montre les mots. Le plan, dans le volet latéral, mène à chaque titre. Ses flèches déplacent un article avec tout son contenu. Les raccourcis sont ceux du tableau ci-dessus. Les projets sont enregistrés dans ce navigateur. **Valider** affiche les changements avant de les ajouter à l’historique. Le menu ⋯ permet de créer, de renommer ou de supprimer une branche, d’annuler la dernière action et de supprimer le projet. **Pistes** montre l’historique en plan de métro. Choisissez une station pour voir ses changements, la relire, la comparer à une autre version, l’étiqueter, la restaurer ou créer une branche à partir d’elle. Masquez le volet latéral pour écrire sur une page nue. **Télécharger le projet** produit un fichier `.docgit`, et **Ouvrir un projet** en ajoute une copie. Le navigateur peut effacer ses données : gardez une copie téléchargée.

Le dernier bouton de la barre d’outils affiche le volet de droite, avec **Points** et **Loupe**. La page et le volet se suivent. Ouvrez **Points** sur la branche de destination après avoir validé vos modifications. Sous **Ajouter les positions d’autres branches**, sélectionnez une ou plusieurs branches. **Intégrer les positions** conserve les variantes pour examen. **Fusionner les branches** applique les modifications indépendantes et ouvre un point pour chaque conflit. Vérifiez le résultat, puis validez ou choisissez **Retour**. Dépliez un point pour proposer une formulation, puis enregistrez l’accord ou l’approbation séparément.

À côté de **Pistes**, choisissez **Comparer**, puis **Colonnes**. **Filtrer** permet de déplacer ou masquer les colonnes. Dépliez un point dans la colonne du compromis pour le régler. Dans **Aperçu en salle**, préparez le texte public, choisissez les positions et vérifiez le résultat. Seul **Projeter en salle** met à jour la seconde fenêtre. **Effacer la projection** la vide. Dans **Session**, comparez avec la séance précédente avant de clore la séance.

## Deploying on Vercel

The site is static: Vercel serves the files of `dist/`, and documents stay in the browser. Import the repository in Vercel and keep the settings it reads from [`vercel.json`](../vercel.json). Vercel then builds `main` and gives every other branch a preview.

- [`vercel-build.sh`](../vercel-build.sh) installs the pinned Rust version, because Vercel’s build machines have none, then runs `npm run build` and adds [Vercel Web Analytics](../scripts/add-analytics.js) to the built page.
- **Analytics** must also be turned on for the project in Vercel, under **Analytics**, followed by a new deployment. Until then the script answers 404 and the app works as usual. Only page views are counted: do not add custom events that carry anything from a project. `npm run build` leaves the script out, so the desktop apps and local builds never have it.
- `vercel.json` sends the security rules. Scripts come only from the site itself, which blocks Vercel’s toolbar. The analytics script and its reports use the site’s own address, so they need no exception.
- `npm start` and the browser tests serve `dist/` with the same rules.
- Projects belong to one address. A preview and the main site do not share them. Move a project with **Download backup** and **Open project**.

The production address is [docgit-demo.vercel.app](https://docgit-demo.vercel.app). The [prototype guide](WEB_PROTOTYPE.md) lists supported formats, limits and recovery steps in both languages.

### Automated release checks

The [samples](../web/samples.ts) are built locally with the same import, placement, negotiation and commit requests used by the interface. Reset opens a fresh project so earlier work is recoverable. Only built-in samples have a reset action.

After `npm run build`, run `npx playwright test tests/release.spec.js`. The two language editions exercise the same workflow. The network check records HTTP requests and WebSockets after startup while importing, editing, committing, downloading and reading history. It expects no such traffic. It then opens the downloaded project in a clean browser context and verifies the text and station count. The size test intercepts file reads to check rejection before allocation.

The default suite uses Chromium. To run the compatibility jobs locally, install the Playwright engines with `npx playwright install --with-deps firefox webkit`, then prefix the release test command with `DOCGIT_ENGINE=firefox` or `DOCGIT_ENGINE=webkit`. CI runs Firefox on Linux and WebKit on macOS. Playwright WebKit on Ubuntu 24.04 failed to initialize project storage, including with a fresh persistent profile. Native Safari remains unverified.

## Six-source negotiation

After `npm run build`, run `node bench/negotiation.js`. It creates a disposable Chromium profile, commits six alternative versions of 200 passages, and checks writing, points, lens, changes, table, session and history. Times include Playwright interaction and two animation frames. This single run is a smoke test. The [reference benchmark](PRD.md#proposed-performance-budgets) requires larger fixtures, 30 runs and memory measurements.

## Writer exchange

[OpenDocument text](../src/formats/odt/mod.rs) has its own [reader](../src/formats/odt/read.rs) and [writer](../src/formats/odt/write.rs). Numbering, notes, comments and the comparison behind tracked changes are the ones used for Word, so both formats keep the same things: styles, numbered clauses, notes, pictures, tables with joined cells and column widths, contents, page setup, comments with their answers, and tracked words, paragraphs, rows and tables. A file written here is read again before it is offered, and refused if anything differs.

The tests write files, read them back and name what is not kept. To check them in LibreOffice Writer too, which must be on the path as `soffice`:

```bash
export DOCGIT_ODT="$(mktemp -d)"
mkdir "$DOCGIT_ODT/returned"
cargo test --locked --test writer --test cells
soffice "-env:UserInstallation=file://$DOCGIT_ODT/profile" --headless --convert-to odt --outdir "$DOCGIT_ODT/returned" "$DOCGIT_ODT/everything.odt" "$DOCGIT_ODT/cells.odt"
test -s "$DOCGIT_ODT/returned/everything.odt" && cargo test --locked --test writer --test cells
```

The [tracked check](#markdown-and-word-copies) below accepts and refuses every change of each copy, in both formats. On 26 December 2026, Writer 24.2 read 97 copies that way without a difference in their words. In 13 of them an empty line was added or missing: Writer needs a paragraph around a table, and drops a paragraph it has emptied.

## Markdown and Word copies

[Markdown import](../src/formats/markdown.rs) accepts UTF-8 up to 2 MB, with limits on nesting, events and expanded marks. Headings use three levels and lists four. Paragraphs, quotes, emphasis, links and pipe tables become editor blocks. Code becomes ordinary text. Image descriptions remain as text. Raw HTML, horizontal rules and YAML front matter stay in the original file. The preview reports simplifications. Only HTTP, HTTPS and email links can be active.

[Markdown and text export](../src/formats/text.rs) names what the copy leaves out before it is written, such as footnotes, page setup or colours.

[Word export](../src/formats/export.rs) starts from the [first Word file of the project](ARCHITECTURE.md#10-document-formats), or builds a fresh package when there is none. It includes visible text, links, footnotes and the page setup. Check the content before sharing, especially hidden text that became visible on import. Only listed parts of the original XML pass. Revision history and author metadata are omitted. `cargo test --test word` checks what is kept and what must not leave. Open comments are written only when the dialog says so, with their answers. A suggestion becomes a comment with the proposed words. A comment that comes back is known by its author, minute and text, so it is not added twice, and two branches that receive it agree on its name. Word does not say who settled a comment. `DOCGIT_COMMENTS=folder cargo test --test comments` writes a copy to look at. Passages that are made anew can look simpler. The app reads the package again and refuses a mismatch in text, structure, footnote text or page setup. Test in Microsoft Word and Writer before relying on fidelity.

A copy with tracked changes compares two committed versions block by block. A moved passage is removed in one place and added in the other. New styles and formatting are written as they are now, and listed in the dialog because Word cannot track them here. When the last paragraph is added or removed, refusing the changes can leave it with the style of its neighbour. The text is exact. `cargo test --test tracked` checks both readings. Each case also writes an ODT copy. To check them in LibreOffice Writer too, which accepts and refuses every change of each copy:

```bash
mkdir -p /tmp/tracked && DOCGIT_TRACKED=/tmp/tracked cargo test --test tracked && python3 tests/writer.py /tmp/tracked
```

The project records generated copies under `refs/docgit/exports`, independently of branch history. Each receipt holds the commit, format, clean option, SHA-256 digest and block text with IDs. The receipt records generation, even if the browser download is cancelled. There is no project identifier in the Word file.

## Pages and PDF

[`src/pages.rs`](../src/pages.rs) cuts a document into pages: paper, margins, header, footer and page numbers, justified lines, tables whose titles come again on each page, and footnotes that go on with the next page when they are long. No heading, and no first or last line of a paragraph, stands alone. The [PDF writer](../src/formats/pdf.rs) and the [page view](../web/pages.ts) both draw that one layout, so the screen and the file agree on every system. The PDF has its fonts inside, its text can be searched, and headings become bookmarks. The PDF now tags text spans and figures with alternate text and marks decorative rules as artifacts. Semantic headings, table structure and screen-reader testing are still needed.

- The page setup is the file `page` of a version, written only when it is not the usual one (A4, 2.5 cm). It is saved, compared, committed or left out, restored, and merged part by part. Where two branches change the same part, the branch that takes the other in keeps its own, and the preview says so.
- Word copies carry it, and a Word file brings it when it starts a project. A header is one line in three places, without formatting. One document has one page size. Anything else is reported. A returned copy never changes the setup.
- [Three fonts](../fonts/build.py) come with DocGit, made from Liberation: a serif as wide as Times New Roman, a sans as wide as Arial and a mono as wide as Courier New, with the characters of European languages. A character that no font has shows as � and is named in the page view and before the export.
- The desktop apps also offer [every font of the computer](../desktop/src/fonts.rs). Pages are measured with the real font, and the PDF holds the letters it uses. A font that is absent, or whose licence flags forbid that, is replaced and named. The document always keeps the name that was chosen, and so does its Word copy.
- [Numbers](../src/numbers.rs) are never part of the text: `Article 1`, `1.1`, `a)`, `i)`. The page counts them again in [`web/numbers.ts`](../web/numbers.ts), and a browser test compares the two. A table of contents is a block without text, drawn from the headings, with page numbers in the page view, the PDF and Word.
- Word breaks lines and pages by its own rules, so its page numbers can differ from those here. Words are not hyphenated.

`cargo test --test pages` covers the layout, the merge and the Word round trip. To look at a PDF with every kind of block:

```bash
DOCGIT_PDF=/tmp/pages.pdf cargo test --test pages
```

The [reference pages](../fixtures/pages/README.md) are the pages expected for three documents. `cargo test --test reference` compares the layout and the PDF with them exactly, and `npx playwright test reference` does so in the browser, print included. When a change is intended, renew them as their page says.

## Word documents

[`src/formats`](../src/formats/docx.rs) reads a `.docx`, and [`src/received.rs`](../src/received.rs) compares it with the version it started from. This is the first part of [Phase 04](archive/PLAN_TO_0.2.md#phase-04-import-and-export).

**Marked Word objects on the 0.3 branch.** A main-text object is read-only. You can move it with Alt and an up or down arrow, drag it or delete it. Search selects the whole object. Text in a table cell or note stays part of that cell or note.

- Supported equations include literal runs, fractions, subscripts and superscripts. For example, a fraction reads as `(12)/(5)`. Complex expressions may lose their meaning when reduced to words.
- Simple WordprocessingShape drawings and text boxes can retain position, dimensions, basic geometry, plain text and solid RGB colours. Old VML boxes and unsupported shapes keep only the literal words the reader can identify. An embedded file is never opened or copied into a Word export.
- The export dialog names losses. Writer, PDF, Markdown and plain text use the readable words. A project retains the original file until it is explicitly removed. Removing a whole passage from history removes its XML asset everywhere it occurs. Exact masking refuses a partial change that would leave the original words inside an XML asset.

In the editor a picture stands on its own line. A Word copy made from the original can put it back among the words or beside them, with its crop. The [drawing filter](../src/formats/reuse/drawing.rs) accepts embedded PNG and JPEG pictures with rectangular geometry and common wrapping options. It drops private names and extension data. The [writer](../src/formats/export.rs) checks the whole group of blocks, including the picture descriptions, before putting the paragraph back together. The export preview warns even when only some pictures lose their placement.

| What                    | How                                                                                                                                                                                                                                                                                                                                                                                                               |
| ----------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Structure               | Headings, from styles or outline levels, with numbered articles. Clauses such as 1.1, lists with four levels, counted 1, a or i, quotes, tables with merged cells or without lines, a table of contents, footnotes, links, marks, fonts, sizes, colours, alignment, indentation and spacing. Table cells keep their paragraphs, lists, colour, lines and vertical place. Letters keep capitals and small capitals |
| Simplified, and said so | Nested tables become text. Endnotes become footnotes. A fixed line height follows the size of the text. A list whose numbers would come out differently is reported                                                                                                                                                                                                                                               |
| Tracked changes         | Insertions, deletions, moves, joined and split paragraphs, table rows and cells. The file is read twice, with them accepted and rejected                                                                                                                                                                                                                                                                          |
| Pictures                | PNG and JPEG in the text, table cells, headers and footers, with their size and description. One that stood in a line, floated or was cropped gets its own line, whole, and the review says so                                                                                                                                                                                                                    |
| Comments                | With their answers, authors, dates and state. One whose words were deleted needs a place                                                                                                                                                                                                                                                                                                                          |
| Not read, and said so   | Pictures of other formats or in footnotes, tables in headers, embedded file contents, lines and colours around paragraphs, tab stops, “keep with next”, bookmarks, names of styles, columns                                                                                                                                                                                                                       |
| Refused                 | Passwords, the old `.doc` format, damaged packages, repeated part names, document types and entities, more than 20 MB, a text above 32 MB of XML or 2 MB of text                                                                                                                                                                                                                                                  |

- **The original file** is kept byte for byte in `import/`, with a record of its hash, its starting version and the reason for it, the answers given and the unmarked changes. It belongs to its own commit: later commits do not repeat it.
- **The starting version** is checked against receipts by file digest, then by exact text with tracked changes rejected. Multiple matching commits require a choice. Without a matching receipt, DocGit checks all reachable versions for the same text. Otherwise it is the one that shares the most lines, apart from their numbers. When two versions tie, or none shares half, the person chooses.
- **Unmarked changes** are flagged when the file has tracked changes. A file without any says so once.
- **A second file from a source** follows the first on its branch. A passage that source had already added keeps its identity.
- The same file is not imported twice. An import changes one branch, and undo takes all of it back.
- **A field can change by itself.** LibreOffice Writer updates a date when it saves. DocGit then reports a change its author did not make. The review says that dates and references may have been updated.
- **Only the text of a returned copy is compared.** Its passages take the style they had in the starting version. Changes to formatting, tables and footnotes are not listed, and the review says so.
- **Projects imported before the editor existed** hold plain paragraphs. Their original file is still inside. Start a new project from it to get the structure.
- **An automatic match cannot be corrected yet** in the review. Only doubtful and new passages can.
- [Separate contributions](../src/contribution.rs) use words unique to one heading to suggest a section. A matched heading guides the following paragraphs. Identical visible text is flagged and initially omitted. The comparison ignores styling and footnotes, so check such passages before committing. Each table moves as a whole. A section ends at the next heading, regardless of level.

### Unfinished reviews of received files

Closing the review of a received file keeps the answers given so far, and choosing the same file again brings them back. [`web/local.ts`](../web/local.ts) keeps them on this device only, for the last 10 files of a project. It holds the SHA-256 of the file, the starting version, the places and answers as numbers, and the source and branch names that the person typed. The name of the file, its words and the reasons of an agent are not kept, so the file has to be chosen again. **Start again** drops the answers. They also go when the file is committed or the project is deleted. If the starting version is gone, or the file is now read in another number of passages, the review starts afresh.

- Chronological version series and reuse of original Word XML on export are still planned.

`cargo test --test documents` covers reading, hostile files, the starting version, identities, answers and undo. It also cuts a file at every byte and changes every byte in turn. [`fixtures/import.json`](../fixtures/import.json) lists requests and answers that memory, native SQLite and the browser must all give. `tests/documents.spec.js` covers the review itself.

Writer also opened and saved `fr-styled.docx`. DocGit read the same blocks, marks, table and footnote from both files. Earlier, Writer 24.2 opened and saved the nine fictional documents and the 25 of the experiment below. DocGit then read the same text in both forms from 33 of them. The other one holds a date, which Writer updated. One of the saved files is [a fixture](../fixtures/documents/en-ferry-writer.docx). **No file saved by Microsoft Word has been tested.**

In Chromium on the Linux cloud machine, a project with 21 versions of 6,000 paragraphs received a file with 200 edits and a moved part in 0.6 s, compared it in 0.5 s and committed it in 0.4 s. This was a single measurement.

### Fictional documents

Run `python3 fixtures/generate.py` to recreate the [fictional Word documents](../fixtures/documents), except the one saved by Writer. The ferry, garden, library and market agreements cover reordered articles, edited numbers and words, omitted clauses and additions. In the French library, one edit is tracked and another is not. `fr-styled.docx` holds each kind of structure. `en-mixed.docx` holds one of each thing that is read in its own way. The [expected results](../fixtures/documents/expected.json) are written by hand. Indexes are zero-based and include the final empty line. A [separate duplicate example](../fixtures/review.json) has answers as pairs: a returned line, and its original or `null` for a new passage. `npm test` checks that the files are current.

## DOCX round-trip experiment

The [generator](experiments/docx_cases.py) creates ten synthetic cases in English and French. The [probe](experiments/docx_roundtrip.py) checks 20 originals and five copies with a single payment deadline edited from 30 to 45 days. It only operates on synthetic fixtures.

- `npm test` runs the [offline regression tests](experiments/test_docx_roundtrip.py) with Python's standard library. They cover missing output, active header changes, ambiguous edits, text loss and read-back of the edited packages.
- `python3 -B docs/experiments/docx_roundtrip.py --writer` requires LibreOffice Writer. It creates a temporary profile, resaves all 25 DOCX files into a fresh directory, checks them and discards the temporary files.
- For a Word run, use `python3 -B docs/experiments/docx_roundtrip.py --generate target/word-inputs` after building. The output folder must be new. Open and save each file as a DOCX in Microsoft Word into a separate empty directory named `target/word-outputs`, retaining filenames. Run `python3 -B docs/experiments/docx_roundtrip.py --check target/word-outputs`. The checker rebuilds the expected corpus in a temporary directory. It cannot certify which editor produced the copies.

The probe compares paragraph boundaries and text, including tabs, line breaks, significant spaces, table cell text, active headers, footnotes and both readings of simple tracked replacements. Writer generated extra first-page and even-page headers during testing. The checker reads section and document flags to decide which headers are active. It ignores run splits and generated relationship IDs.

The edit experiment only changes one unique text node in the generated XML. It checks all uncompressed package parts before opening the copy in Writer. After the office save it checks the text projections above. This does not verify visual layout, formatting, list numbering, bookmark targets or general DOCX editing. No Microsoft Word run has been verified.

## History store

[`src/store`](../src/store/mod.rs) holds the first part of [Phase 02](archive/PLAN_TO_0.2.md#phase-02-history): Git objects, references, the operation log, transactions, working copies and the `.docgit` file. It runs in memory for tests, natively on SQLite 3.55.0, which needs a C compiler to build, and in the browser on the official WebAssembly build of the same version. The [SQL](../src/store/sql.rs) is shared.

| Action             | What happens                                                                                                                                                                                                     |
| ------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Save               | Edits are stored for one branch. An edit that returns to the committed text is forgotten                                                                                                                         |
| Preview and commit | Both use the same prepared tree. Text saved after the preview stays uncommitted. If the branch has moved, nothing is written                                                                                     |
| Restore            | The text of an old commit comes back as a new commit. Refused while there is uncommitted text                                                                                                                    |
| Delete a branch    | Its commits and its uncommitted text are kept, and come back with undo                                                                                                                                           |
| Undo               | A new action that puts the references back, and can itself be undone. Undoing a commit returns its changes to the working copy. Text typed since a restore stays as it is. Refused if the branch has moved since |

`cargo test --test store` checks invariants I1 to I4 of the plan:

- 12 random histories of 60 actions give the same result in memory and in SQLite, and every commit reads back unchanged after reopening.
- A failure at each write, in 120 random actions, leaves the project as it was. So does opening a copy of the file and its journal taken at that moment.
- A process killed 12 times while committing never loses a commit. Neither test can show what a disk does when power fails during SQLite’s own final write.
- `git fsck --strict` accepts an exported random history. Git lists the same commits, parents, authors, dates and files.
- Damaging an object names exactly the commits that need it. The others still open.
- A project with a newer format opens read-only and its file is not modified.

`cargo test --test versions` opens [one project from each published release](../fixtures/projects/README.md), written by that release, and carries on in it. The [browser test](../tests/join.spec.js) opens the same files and finds the same commit IDs. The storage format has had one version so far, so no real upgrade has been written. The steps are tested with an invented next version.

### Interruptions

On Linux with `strace`, these tests do one thing again and again, with a fault at each call that writes, syncs, renames or removes:

```bash
cargo test --locked -p docgit-core --lib -- --ignored
cargo test --locked -p docgit-desktop --test interrupted -- --ignored
```

- The faults are a program stopped just before the call, a disk that is full from then on, and a drive that is gone from then on, for reading too.
- The core test covers a storage upgrade and the copy made before it. The desktop tests cover a save, a commit with its backup, a restored backup and the save of an ordinary file.
- After each fault, the project opens, all its objects are checked, and the text is the old or the new one. An action that said it worked did work. Every backup in the list opens. The same action then succeeds.
- A stopped program can leave a hidden `.docgit-…` file. `sweep` in `desktop/src/files.rs` removes it after a day, from the folders of the app at the start and from the folder of a project when it opens. A project replaced by a synced folder is in `desktop/tests/desk.rs`. Loss of power during a write of the disk itself is not covered.

The shared part is [`tests/strace/mod.rs`](../tests/strace/mod.rs). The tests are ignored by default, because other systems do not have `strace`.

`cargo test --test join` checks how two copies of a project come together:

- In 25 random pairs of histories, every branch, tag and uncommitted text of the other copy arrives, nothing here moves, a second join adds nothing, and undo puts everything back.
- Joined branches merge like others. A passage that both copies changed becomes an open point with both texts.
- A Word file exported from the other copy is recognized when it comes back.
- Unrelated projects, damaged or newer copies, and copies made before a text was masked are refused, and nothing is written.

The store test stops a join at each write and finds the project unchanged. The [desktop test](../desktop/tests/desk.rs) goes through a sync conflict with two computers.

On the Linux cloud machine, with 6,000 blocks and 300 commits of 12 edits, a release build took 6.2 ms to prepare and commit (95th percentile), 3.6 ms to save, 66 ms to open and read, and 0.35 s to verify every object. This was a single measurement, not a repeatable benchmark.

### In the browser

A [worker](../web/projects-worker.ts) keeps each project as one SQLite file in the browser’s private storage. [`src/project.rs`](../src/project.rs) answers the requests of the screens, and [`src/document.rs`](../src/document.rs) turns the document into files and lists what differs between two.

- One tab uses the projects. Another tab says so and takes over when the first closes.
- If a save fails, the text stays on screen, the status says **Not saved**, and leaving the branch is refused. Saving is tried again every 8 s.
- A project that cannot be read stays in the list and can be downloaded. A file that cannot be opened is refused.
- [`fixtures/project.json`](../fixtures/project.json) lists requests and answers. Memory, native SQLite and the browser must all agree with it, commit IDs included.
- `tests/projects.spec.js` also covers the scenario of the Phase 02 gate, a worker stopped 25 times during saves and commits, a full disk, and project files exchanged with native code in both directions.

In Chromium on the Linux cloud machine, one run with 6,000 lines took 0.4 s to save one edit, 0.5 s to prepare a commit, 0.2 s to commit and 0.5 s to reopen, all outside the typing thread. Only Chromium was tested. Firefox and Safari remain to be checked.

### The map

[`src/map.rs`](../src/map.rs) places each commit on the line of the branch it was made on, which only the operation log knows. A line is an unbroken run of first parents. A line that leaves or joins starts at the exact station it came from, even when that branch has moved on. `cargo test --test map` checks this at every step of 60 generated histories with merges, renames, deletions and undo. [`web/tracks.ts`](../web/tracks.ts) draws the lines and an ordered list of stations that says the same thing in words.

A merge joins the selected branches at the new commit. Long histories are not folded.

## Points and working branches

The [negotiation rules](../src/points.rs) run in the same Rust core in native tests and WebAssembly. A preview pins all participating commits. Leaving the preview writes nothing. A commit records one action in the project log. Undoing a merge keeps the merged text as uncommitted edits. Undoing a decision restores the previous wording and point state together. Redo uses the same saved commits.

- A source position covers text, presence, place or style. Each point stores the whole alternative, including overlapping rewrites. Select additions in the order to keep them. A table layout change is handled as a whole table.
- A proposal can have a reason and a condition. Agreement and approval save the chosen wording and the positions at that moment. Taking in a later mandate flags changes. Reopen to reconsider a decision. Parking a point restores its starting wording.
- A clean Word copy requires all points to be settled. The bracketed copy shows wording only. Check placement, formatting and notes in the project. During import, passages containing square brackets are excluded from position updates, including literal brackets. Returned files still have the text-only comparison limits above.
- Source names follow the branch names used at the time of taking in. Keep a consistent source branch name between mandates. Use working branches for experiments and merge them separately.

Run `cargo test --test points` for decision snapshots, revised mandates, independent edits, conflicting decisions, ordered additions, stale previews, withdrawals, generated six-source projects and exact document reconstruction. [Browser tests](../tests/projects.spec.js) exercise preview, cancellation, agreement, reload, French reopening, export and undo/redo. These cover the negotiation steps of the reference scenarios. Comparison reports remain planned.

## Review views and sessions

[Points](../web/points.ts) keeps one selection and one set of decisions when switching views. [Word groups](../src/words.rs) align touching edits against the starting wording. Row numbers derive from the stable block and facet key. [The pane](decisions/0003-inspector.md) and the Compare view are the same component in two places. It reads the points again when the branch, its last commit or its uncommitted state changes. Unfinished wordings are kept per point until the page closes. The lens reads an article at the commit taken in from a source, and stands beside the page. A missing heading is reported. The lens is read-only. On histories longer than 20 stations, Tracks folds quiet runs while keeping tags, selected stations and junctions visible.

- **Commit** lets you leave edits on the page. Structural edits are grouped to keep moves and dependencies together. The [suggested message](../web/message.ts) names the articles that moved, came or went, and counts the rest, in the language of the text. It uses no model. It is editable and follows the selection until you write your own.
- **Session** shows current decisions and uncommitted edits. Commit text edits before closing a session. Each recorded decision remains independently reversible. Closing creates a checkpoint even with unresolved points. Comparisons use the previous checkpoint along the first parent, or the initial version before there is one. Each source can be compared with its first parent.
- **Room preview** starts with no source selected. Published copies contain status, wording and the selected positions with numbered labels. The room has no application script or opener. Editing the preview or hiding the pane leaves the published copy unchanged. Clear the display before changing audiences. A browser may require pop-up permission.
- **Export visible columns** creates a landscape DOCX from the committed version and records a receipt. The table contains visible point rows and source names in display order. Check that the names can be shared. Wording is plain text. Formatting and placement should be reviewed in the project. Keep headers and row numbers intact on return. A recognized return supports one changed wording cell per text row. Competing edits in one row and structural revisions require a separate review. A table with altered identifiers may be treated as an ordinary document. Check the starting version before importing.
- Tests exercise three sessions with two Word mandates, a late withdrawal against an older version, an edited French column table, three independent contributions, and a failure at each write when closing a session. Browser checks cover selection, room isolation, partial commits and folding. Physical projectors, real power loss and round trips through external word processors for the landscape layout remain unverified.

## Desktop apps

[DocGit on your computer](DESKTOP.md) explains use, building and what is left to try by hand. `npm test` covers the host with [tests on real files](../desktop/tests/desk.rs) and [the page over the real host](../tests/desktop.spec.js), with the dialogs played by the test. The apps themselves are built by their own scripts, because they need the libraries of each system.

Checked by running the Linux app on a virtual display: opening a file by argument, the notice before the first save, the original kept beside it, a second start that hands over its file, windows restored, the system’s file dialog, the trash, the installed package, and the room on a second display that was switched off and on again.

The Mac app runs its own checks on GitHub’s macOS 26 machine: a sample, the toolbar, the sidebar, the menus in both languages, an ordinary file, closing, and a room where no script can run. That machine has one display and nobody looks at it, so glass, a projector and typing by hand are not covered. It showed the first page 2.5 s after starting and used 230 to 430 MB blank, counting shared memory once per process. The [budgets](PRD.md#proposed-performance-budgets) are 1.5 s and 150 MB. Only a measurement on the reference Mac can tell whether they need revising. The host’s tests also pass on Windows.

## The window

The page follows the [mockup](mockups/final.html): sidebar, view switcher, paper page, sheets, menus, and a bare page when the sidebar is hidden. Sheets, menus, the sidebar, notices and moved articles are animated, briefly. Nothing moves when the system asks for less motion. Only Chromium has been tested.

The ⋯ menu renames and deletes branches, and deletes the project. Tracks tags a commit or restores it, after showing what would change. Undo reverses each of these except deleting a project, which erases it from the browser at once. The sheet offers a download first.

Unused objects are kept until the cleanup planned for Phase 10.

## The editor

[`web/editor.ts`](../web/editor.ts) is the writing surface, on ProseMirror. [`web/toolbar.ts`](../web/toolbar.ts) holds the tools, the search and the outline. This is [Phase 03](archive/PLAN_TO_0.2.md#phase-03-the-structured-editor).

- **One block, one ID**, by the [rules of the architecture](ARCHITECTURE.md#8-working-copy-and-commits). An empty line made above a paragraph is the new block, not the paragraph. A paragraph deleted and typed again is a new one. Undo gives the old one back.
- **A save sends changed blocks only.** The core checks them, and refuses an ID used twice, an unknown mark or an unsafe link.
- **A move is listed once**, for all the passages that moved together, with the edits inside it. Changes of style, of marks, and of the size of a table are listed too.
- **Comments and suggestions** are files of the branch, one for each discussion ([`src/comments.rs`](../src/comments.rs)). They are committed, compared and merged with the text. Each keeps the text its place was in, and the place now is worked out from it. Where two answers are possible, or the words are gone, the discussion **needs placement** and waits for a person. A suggestion changes the text only when it is accepted.
- **Pasted pages** keep headings, lists, tables, emphasis and web or email links. Pictures inside a copied text are left out and a notice says so. One picture copied or dropped alone is put in. Merged cells become single cells.
- **Undo** belongs to a branch, while the page is open.

`cargo test --test structure` checks the gate, and 150 random documents whose edits must be listed exactly, each once. `tests/editor.spec.js` covers the gate on the page, identities, undo, tables, footnotes, paste, search, the keyboard and French.

- **A picture** is a block of its own, up to 10 MB. PNG and JPEG files are kept byte for byte, with any hidden details they carry, such as the place where a photo was taken. Other formats are turned into PNG by the browser, and photos held sideways are written upright. The corner resizes it. A double click, or Space on the selected picture, opens its description and width.

- **In tables, headers and footers** too. A cell holds up to 20 pictures above its words, never cut by a page. A header or footer has a place for one at the left, in the middle and at the right, in **Page setup**. A picture too large for its place is drawn smaller.

Screen readers get headings, lists, tables, footnotes and marked insertions as such, but none has been tried.

## The agent

[`tests/agent/vibe-acp`](../tests/agent/vibe-acp) stands in for an agent. The desktop tests put it on the `PATH`, so the real host starts it and the real tools run. Its messages are its script:

```bash
npx playwright test agent
```

To add a tool, describe it in [`web/agent/tools.ts`](../web/agent/tools.ts) with a label in both languages, a preview for the card, and the kind that decides when it asks. Name it in the [skills](../web/agent/skills) if the agent needs a hint. Then add a line to the table in [agent mode](AGENT_MODE.md#tools).

## Browser storage benchmark

Run `npm run bench:storage` for Chromium or `npm run bench:storage -- firefox` for Firefox. The runner uses Playwright browsers by default and detects Debian Chromium. Set `DOCGIT_BROWSER` for another Chromium executable or `DOCGIT_FIREFOX` for stock Firefox. The optional `webkit` argument runs Playwright WebKit. Safari still needs independent validation on macOS. The benchmark requires Git with SHA-256 support, the pinned toolchains and a browser with OPFS synchronous access handles.

The [Rust workload](../examples/storage.rs) builds a deterministic 150,000-word document in 6,000 blocks. A metadata blob represents 100 four-cell tables, 1,000 comments and six positions. The initial snapshot is followed by 500 commits of four dispersed edits each. Rust builds Git objects, compresses them with zlib and updates trees grouped by block ID prefix. A [Git check](../bench/check-git.js) exports the same workload to a temporary bare repository, runs `git fsck --strict` and verifies the commit count and final ID.

The [worker](../bench/worker.js) uses SQLite 3.55.0 and its OPFS access handle pool. It writes each revision, reference and log entry in one transaction with full synchronization. A forced rollback, SQLite integrity check, revision count and final hash guard against incomplete runs. Every reopen uses a fresh worker, verifies the hashes of all objects reachable from the current tree, loads metadata and counts the words. The database lives in a random directory in a disposable profile.

The [runner](../bench/run.js) reports nearest-rank p95 for 500 commits, excluding the initial load, and 30 reopens. Reopen timings include worker creation, module loading with browser caching, one read transaction with a 16 MiB cache allowance, decompression, verification and close. They exclude editor layout and paint. The download estimate sums the uncompressed app assets and each fetched benchmark asset once. A budget miss or correctness failure exits nonzero. Timing checks run separately from `npm test` to avoid treating shared CI hardware as a reference machine.

| Linux cloud run, four CPU quota | Commit p95 | Reopen p95 |   Combined assets |
| ------------------------------- | ---------: | ---------: | ----------------: |
| Chromium 156                    |     9.2 ms |   462.4 ms |   2,140,871 bytes |
| Firefox ESR 153                 |      33 ms |     602 ms |   2,140,871 bytes |
| Phase 00 budget                 |   < 200 ms | ≤ 2,000 ms | < 5,000,000 bytes |

Both runs produced a 9,461,760-byte database. This experiment uses synthetic text, simplified metadata and a single branch. Production storage, crash recovery, the image-heavy variant and the reference Mac remain unverified.

## Matching published agreements

`cargo test --test public` compares five published revisions of licence agreements, three in English and two in French. The [sources and annotations](../fixtures/public/README.md) are in the repository. The matches were written from reading the texts, before the matcher ran on them. This check is native only.

| Agreement                                             | Blocks | Questions | Wrong and not flagged |
| ----------------------------------------------------- | -----: | --------: | --------------------: |
| CeCILL 2.0 → 2.1, English                             |    127 |  2 (1.6%) |                     0 |
| EUPL 1.1 → 1.2, English                               |     88 |  4 (4.5%) |                     0 |
| CeCILL 1.0 → 2.0, French                              |    123 |  7 (5.7%) |                     0 |
| LiLiQ-R → LiLiQ-P 1.1, French                         |     47 |  1 (2.1%) |                     0 |
| CeCILL 1.1 → 2.0, English, not used to set thresholds |    123 | 12 (9.8%) |                     0 |

The previous matcher asked about 9%, 16%, 21% and 2% of the first four and missed one match without a flag. A second test moves every article of each text and renumbers the headings. It finds no wrong match and at most six more questions.

**The 5% target is not met on heavy rewrites.** Two of five texts exceed it. The last text shares its returned version with the first pair, so it is not fully independent.

**A near-twin can still mislead.** In an exploratory run, a tenth of the blocks were removed at random from both sides of each text, 60 times. 67 of 27,491 blocks (0.24%) were paired with a similar clause whose real partner was gone, without a flag. Typical cases are list entries such as “Common Public License v. 1.0” and “Eclipse Public License v. 1.0”. The interface must keep showing the words that differ in every pair, and let people undo a match.

## Typing benchmark

Run `npm run bench:typing`. It needs Chromium, like the browser tests. The [runner](../bench/typing.js) opens the app itself on 150,000 words in 6,000 blocks, with 100 tables, 300 numbered articles and 1,200 uncommitted changes shown in the text. It sends keys and dead-key compositions through the browser’s input pipeline at about 15 a second, and measures from the input to the first task after the next frame. The app saves and compares meanwhile, as it does for a person.

| Linux cloud run, Chromium 159 | p95, all |   Start |  Middle |     End | Table cell |
| ----------------------------- | -------: | ------: | ------: | ------: | ---------: |
| The app                       |  48.3 ms | 37.5 ms | 42.3 ms | 53.4 ms |    45.2 ms |
| Budget                        |  ≤ 50 ms |         |         |         |            |

**The margin is thin**, and the end of the document alone exceeds the budget, on a headless browser without a graphics card. Most of the time is the browser’s layout and paint. `content-visibility: auto` on top-level blocks lets it skip those far from the window, and is **required**: on the earlier test page, laying out every block took 117 ms.

The run also checks that no accent is lost, that an abandoned accent leaves no trace and that no ID is used twice. Compositions are simulated: real keyboards and input methods, Firefox, Safari and the reference Mac remain untested.

## Permanent removal experiment

Run `python3 -B docs/experiments/removal_model.py`. It is part of `npm test`. The [model](experiments/removal_model.py) builds 40 random projects with branches, a merge, an annotated tag, decisions, positions, a returned DOCX, a receipt, private notes, a deleted branch and a working copy. It removes one clause with every wording it ever had, then searches the raw file, including every compressed stream at any offset.

- No wording is found. Every other file, decision, author and parent is unchanged, and `git fsck --strict` accepts the result.
- Deleting rows is not enough: the text stays in the free pages of the file. The model writes a new file and puts it in place in one step. An interruption leaves the project as it was.
- **A received file that holds the clause is removed whole.** The import record says so.
- Exact copies of a wording are also removed from other clauses, discussions, notes and commit messages. A short wording such as “30 days” would disappear from everywhere. The app must list every place before it acts.
- A paraphrase, a partial quote or an image of the text is not found. Neither are earlier backups, exported files, or what a disk keeps of a replaced file.

[The store](../src/store/maintenance.rs) follows the model, and covers words with black squares instead of leaving a gap, so comments and marks keep their places. **Project maintenance** takes an exact text, or the passage at the caret. For a passage it first collects every wording from the commits, the undo log, points, decisions, positions, suggestions, exported copies and drafts, with its footnotes and the addresses of its links. Each one is then covered wherever it is quoted. A wording under 12 characters is covered in its own passage only, and the preview says so. A picture is replaced by a line of squares everywhere it appears.

- The preview says how many places change, in which versions, and what goes along: every embedded original, because a word processor splits and hides text in ways a search can miss, and unused objects, without waiting for their recovery period. The core refuses unless the request agrees to both.
- A text that is also in the name of a branch, a tag or a person, or in the bytes of a picture, stops the operation. Nothing is changed.
- Confirmation recomputes the plan under the write lock. A project that has changed since the preview is refused. SQLite secure deletion is on, reachable objects are searched before the commit, and a failure rolls everything back. A separate `VACUUM` and integrity check follow. If either fails, the masking remains and the person is told not to share the file.
- A map of old and new IDs stays under `removed/`, and Project maintenance says that text was masked. Joining requires matching records, including for changes confined to a draft.

`cargo test --test removal` builds 10 projects like those of the model, removes a passage from each, and searches the raw file and a later backup, including compressed streams at any offset. The [store](../tests/store.rs) and [interruption](../src/store/sqlite.rs) tests cover refusals, stale previews and failed writes. Paraphrases, partial quotes, text drawn in a picture, private notes, earlier copies and what a disk keeps of a replaced file are not covered.

## Phase 00 evidence

The [four synthetic pairs](../fixtures/drafts.json) have [handwritten expectations](../fixtures/expected.json). Each entry maps a returned block to its zero-based original index, a review request or an addition. Native tests use these expectations. Randomized checks reconstruct both strings from the comparison.

| Question           | Current evidence                                                                                                                             | Still needed                                                       |
| ------------------ | -------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| 1. Matching        | [Five published revisions](#matching-published-agreements) without a wrong unflagged match. Questions on 1.6% to 9.8% of blocks              | At most 5% on heavy rewrites, and annotations checked by a drafter |
| 2. Word comparison | [Twelve bilingual examples](../fixtures/words.json) with exact change boundaries in native Rust and Chromium, plus randomized reconstruction | Drafter review of grouping and missed changes                      |
| 3. Office save     | LibreOfficeDev 26.8.0.0.alpha0 preserved the checked text in 20 synthetic DOCX files                                                         | Microsoft Word, additional editor versions and production reader   |
| 4. Targeted edits  | Five generated copies passed package checks and Writer text checks                                                                           | Microsoft Word, layout and complex real-world file preservation    |
| 5. Browser core    | Rust and SQLite passed the large storage benchmark in Chromium and Firefox                                                                   | Safari and reference hardware                                      |
| 6. Typing          | [Benchmark](#typing-benchmark) passes in the app in Chromium when distant blocks are not laid out                                            | Firefox, Safari, real input methods and reference hardware         |
| 7. Interface       | Untested                                                                                                                                     | Moderated sessions                                                 |
| 8. Removal         | [Model](#permanent-removal-experiment) passes on 40 random projects                                                                          | Text left on a disk after the file is rewritten                    |

The [word comparison](../src/words.rs) starts from Unicode word boundaries. It recognizes common French elisions, numbered references and signed decimal amounts. It joins adjacent prose replacements across a single space or a short connector such as “of” or “du”. An unchanged comma, a substantive word or a numeric replacement keeps the edits separate. The handwritten examples check the exact visible changes, including spacing. They do not measure how often a professional drafter would prefer a different grouping.

The [experimental matcher](../src/matching.rs) follows the [architecture](ARCHITECTURE.md#matching-blocks). It pairs identical blocks, tells twins apart by a neighbour already paired, then pairs blocks that clearly resemble one original (0.70, with a margin of 0.10), then blocks between neighbours that are already paired (0.50, or 0.40 when only one candidate remains). Position alone never decides. A block counts as new only when its neighbours stood side by side, nothing left resembles it, and it was not cut from one of them. The thresholds are provisional. Moves are not marked yet, and the time taken grows with the square of the number of blocks, so the large fixture needs further work.

The [phase gates](archive/PLAN_TO_0.2.md) remain open, including D2 terminology and deployment. The existing Python models can be checked independently with `python3 docs/experiments/points_model.py` and `python3 docs/experiments/storage_layout.py`.
