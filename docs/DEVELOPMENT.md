# Local comparison prototype

Use Git, Python 3.9+, Node 24.22.3 and rustup. The [toolchain file](../rust-toolchain.toml) selects Rust 1.90.0, Clippy, rustfmt and the WebAssembly target. From the repository root run

```sh
npm ci --ignore-scripts
# Skip this line when /usr/bin/chromium is installed.
npx playwright install chromium
npm test
npm start
```

GitHub Actions uses Chrome preinstalled on the Ubuntu 24.04 runner. To choose another installed Chromium executable locally, set `DOCGIT_BROWSER` to its absolute path.

Open the local server on port 4173. Run `npm run build` after source changes. The server serves only `dist/`. The standalone browser tests use port 4174. The build checks both language catalogs with TypeScript and fails on missing keys. The test command also checks formatting, Clippy, native tests and Chromium behavior.

Choose a sample, then switch between Original, Changes and Returned. Switching languages preserves the document. Settings controls the color scheme. The comparison follows the returned order. Use Original to see all original blocks, including unresolved duplicates. Changes lists unmatched original lines separately so a rewrite is never silently treated as a confirmed deletion.

Choose **Compare texts** in the sidebar to paste two short plain texts. Each line is a block. Each side supports up to 80 lines, 512 Unicode scalar values per line and 8 KiB of UTF-8. Oversized input is rejected intact. A dedicated worker runs the Rust comparison locally. Choose **My comparison** to return from a sample or **Compare texts** to revise the inputs. A successful comparison replaces the previous one. Reloading clears it. File import and persistent storage are still planned.

In **Changes**, use **Review matches** to link an uncertain line or addition to an available original line. Check the original line number when two clauses are identical. **New line** confirms an addition. **Automatic** restores the initial result. Choose **Apply matches** to update the comparison or press Escape to cancel. A line can be linked only once. The choices last until reload or replacement of the comparison.

In **Changes**, adjacent word replacements can appear as a single phrase. An edit consisting only of ordinary spaces, nonbreaking spaces, narrow nonbreaking spaces or tabs of one kind has a visible label. **Original** and **Returned** preserve the actual characters.

## Essai en français

Exécutez les commandes ci-dessus à la racine du dépôt. Ouvrez le serveur local sur le port 4173. Choisissez **Français** si nécessaire. Sélectionnez un exemple, puis **Original**, **Modifications** ou **Retour**. Le changement de langue conserve le texte du document. Les exemples sont en lecture seule. Consultez **Original** pour retrouver les passages dont la correspondance est incertaine.

Dans le volet latéral, choisissez **Comparer des textes**. Collez deux textes bruts de 80 lignes au maximum, dans la limite de 512 caractères par ligne et de 8 Kio par texte. La comparaison se fait localement. Les lignes originales sans correspondance figurent sous le texte reçu. **Ma comparaison** permet de revenir au résultat. Une nouvelle comparaison le remplace et le rechargement de la page l’efface.

Dans **Modifications**, choisissez **Vérifier les correspondances**. Pour chaque ligne incertaine ou ajoutée, sélectionnez une ligne originale disponible ou **Nouvelle ligne**. Le numéro permet de distinguer deux passages identiques. **Automatique** rétablit le résultat initial. Choisissez **Appliquer** pour actualiser la comparaison ou appuyez sur Échap pour annuler.

Dans **Modifications**, les mots remplacés peuvent être regroupés en une expression. Une étiquette signale les changements portant uniquement sur des espaces de même type ou des tabulations. **Original** et **Retour** conservent les caractères du texte.

## Reproducing fictional comparisons

Run `python3 fixtures/generate.py` to recreate [eight fictional text files](../fixtures/documents). The ferry, garden, library and market drafts cover reordered articles, edited numbers and words, omitted clauses and additions. The [expected results](../fixtures/documents/expected.json) are maintained separately. Indexes are zero-based and include the final empty line. The French library example leaves one weak match for review. The test confirms the addition manually. A [separate duplicate example](../fixtures/review.json) uses one-based original line numbers, 0 for automatic and 255 for a confirmed addition.

`npm test` checks that the files are current and runs the same pairs through native Rust and the browser. The browser test fills the text boxes with file contents. This exercises the plain-text workflow only.

## DOCX round-trip experiment

The [generator](experiments/docx_cases.py) creates ten synthetic cases in English and French. The [probe](experiments/docx_roundtrip.py) checks 20 originals and five copies with a single payment deadline edited from 30 to 45 days. It only operates on synthetic fixtures. The web app still accepts plain text only.

- `npm test` runs the [offline regression tests](experiments/test_docx_roundtrip.py) with Python's standard library. They cover missing output, active header changes, ambiguous edits, text loss and read-back of the edited packages.
- `python3 -B docs/experiments/docx_roundtrip.py --writer` requires LibreOffice Writer. It creates a temporary profile, resaves all 25 DOCX files into a fresh directory, checks them and discards the temporary files.
- For a Word run, use `python3 -B docs/experiments/docx_roundtrip.py --generate target/word-inputs` after building. The output folder must be new. Open and save each file as a DOCX in Microsoft Word into a separate empty directory named `target/word-outputs`, retaining filenames. Run `python3 -B docs/experiments/docx_roundtrip.py --check target/word-outputs`. The checker rebuilds the expected corpus in a temporary directory. It cannot certify which editor produced the copies.

The probe compares paragraph boundaries and text, including tabs, line breaks, significant spaces, table cell text, active headers, footnotes and both readings of simple tracked replacements. Writer generated extra first-page and even-page headers during testing. The checker reads section and document flags to decide which headers are active. It ignores run splits and generated relationship IDs.

The edit experiment only changes one unique text node in the generated XML. It checks all uncompressed package parts before opening the copy in Writer. After the office save it checks the text projections above. This does not verify visual layout, formatting, list numbering, bookmark targets or general DOCX editing. No Microsoft Word run has been verified.

## Browser storage benchmark

Run `npm run bench:storage` for Chromium or `npm run bench:storage -- firefox` for Firefox. The runner uses Playwright browsers by default and detects Debian Chromium. Set `DOCGIT_BROWSER` for another Chromium executable or `DOCGIT_FIREFOX` for stock Firefox. The optional `webkit` argument runs Playwright WebKit. Safari still needs independent validation on macOS. The benchmark requires Git with SHA-256 support, the pinned toolchains and a browser with OPFS synchronous access handles.

The [Rust workload](../examples/storage.rs) builds a deterministic 150,000-word document in 6,000 blocks. A metadata blob represents 100 four-cell tables, 1,000 comments and six positions. The initial snapshot is followed by 500 commits of four dispersed edits each. Rust builds Git objects, compresses them with zlib and updates trees grouped by block ID prefix. A [Git check](../bench/check-git.js) exports the same workload to a temporary bare repository, runs `git fsck --strict` and verifies the commit count and final ID.

The [worker](../bench/worker.js) uses SQLite 3.55.0 and its OPFS access handle pool. It writes each revision, reference and log entry in one transaction with full synchronization. A forced rollback, SQLite integrity check, revision count and final hash guard against incomplete runs. Every reopen uses a fresh worker, verifies the hashes of all objects reachable from the current tree, loads metadata and counts the words. The database lives in a random directory in a disposable profile.

The [runner](../bench/run.js) reports nearest-rank p95 for 500 commits, excluding the initial load, and 30 reopens. Reopen timings include worker creation, module loading with browser caching, one read transaction with a 16 MiB cache allowance, decompression, verification and close. They exclude editor layout and paint. The download estimate sums the uncompressed app assets and each fetched benchmark asset once. A budget miss or correctness failure exits nonzero. Timing checks run separately from `npm test` to avoid treating shared CI hardware as a reference machine.

| Linux cloud run, four CPU quota | Commit p95 | Reopen p95 | Combined assets |
|---|---:|---:|---:|
| Chromium 156 | 9.2 ms | 462.4 ms | 2,140,871 bytes |
| Firefox ESR 153 | 33 ms | 602 ms | 2,140,871 bytes |
| Phase 00 budget | < 200 ms | ≤ 2,000 ms | < 5,000,000 bytes |

Both runs produced a 9,461,760-byte database. This experiment uses synthetic text, simplified metadata and a single branch. Production storage, crash recovery, the image-heavy variant and the reference Mac remain unverified.

## Phase 00 evidence

The [four synthetic pairs](../fixtures/drafts.json) have [handwritten expectations](../fixtures/expected.json). Each entry maps a returned block to its zero-based original index, a review request or an addition. Native and browser tests share these expectations. Native randomized checks reconstruct both strings from the comparison.

| Question | Current evidence | Still needed |
|---|---|---|
| 1. Matching | Generated pairs, moved articles, duplicate review and undo | Four public draft pairs and independently annotated matches |
| 2. Word comparison | [Twelve bilingual examples](../fixtures/words.json) with exact change boundaries in native Rust and Chromium, plus randomized reconstruction | Drafter review of grouping and missed changes |
| 3. Office save | LibreOfficeDev 26.8.0.0.alpha0 preserved the checked text in 20 synthetic DOCX files | Microsoft Word, additional editor versions and production reader |
| 4. Targeted edits | Five generated copies passed package checks and Writer text checks | Microsoft Word, layout and complex real-world file preservation |
| 5. Browser core | Rust and SQLite passed the large storage benchmark in Chromium and Firefox | Safari and reference hardware |
| 6–8. Typing, usability and removal | Untested | Editor benchmark, moderated sessions and removal experiment |

The [word comparison](../src/words.rs) starts from Unicode word boundaries. It recognizes common French elisions, numbered references and signed decimal amounts. It joins adjacent prose replacements across a single space or a short connector such as “of” or “du”. An unchanged comma, a substantive word or a numeric replacement keeps the edits separate. The handwritten examples check the exact visible changes, including spacing. They do not measure how often a professional drafter would prefer a different grouping.

The experimental matcher reserves unique exact matches, then scores remaining pairs using word sequence similarity. It ignores numbered article prefixes for selection and flags competing candidates. The 0.70 minimum and 0.10 margin are provisional. The algorithm has no contextual anchors or explicit move markers yet. Do not use these results as production accuracy or performance estimates.

The [phase gates](IMPLEMENTATION_PLAN.md) remain open, including D2 terminology and deployment. The existing Python models can be checked independently with `python3 docs/experiments/points_model.py` and `python3 docs/experiments/storage_layout.py`.
