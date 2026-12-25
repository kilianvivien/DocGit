# Local comparison prototype

Use Git, Python 3.9+, Node 24.22.3 and rustup. The [toolchain file](../rust-toolchain.toml) selects Rust 1.90.0, Clippy, rustfmt and the WebAssembly target. From the repository root run

```sh
npm ci --ignore-scripts
# Skip this line when /usr/bin/chromium is installed.
npx playwright install chromium
npm test
npm start
```

Open the local server on port 4173. Run `npm run build` after source changes. The server serves only `dist/`. The standalone browser tests use port 4174. The build checks both language catalogs with TypeScript and fails on missing keys. The test command also checks formatting, Clippy, native tests and Chromium behavior.

Choose a sample, then switch between Original, Changes and Returned. Switching languages preserves the document. Settings controls the color scheme. The comparison follows the returned order. Use Original to see all original blocks, including unresolved duplicates. Changes lists unmatched original lines separately so a rewrite is never silently treated as a confirmed deletion.

Choose **Compare texts** in the sidebar to paste two short plain texts. Each line is a block. Each side supports up to 80 lines, 512 Unicode scalar values per line and 8 KiB of UTF-8. Oversized input is rejected intact. A dedicated worker runs the Rust comparison locally. Choose **My comparison** to return from a sample or **Compare texts** to revise the inputs. A successful comparison replaces the previous one. Reloading clears it. File import and persistent storage are still planned.

## Essai en français

Exécutez les commandes ci-dessus à la racine du dépôt. Ouvrez le serveur local sur le port 4173. Choisissez **Français** si nécessaire. Sélectionnez un exemple, puis **Original**, **Modifications** ou **Retour**. Le changement de langue conserve le texte du document. Les exemples sont en lecture seule. Consultez **Original** pour retrouver les passages dont la correspondance est incertaine.

Dans le volet latéral, choisissez **Comparer des textes**. Collez deux textes bruts de 80 lignes au maximum, dans la limite de 512 caractères par ligne et de 8 Kio par texte. La comparaison se fait localement. Les lignes originales sans correspondance figurent sous le texte reçu. **Ma comparaison** permet de revenir au résultat. Une nouvelle comparaison le remplace et le rechargement de la page l’efface.

## Phase 00 evidence

The [four synthetic pairs](../fixtures/drafts.json) have [handwritten expectations](../fixtures/expected.json). Each entry maps a returned block to its zero-based original index, a review request or an addition. Native and browser tests share these expectations. Native randomized checks reconstruct both strings from the comparison.

| Question | Current evidence | Still needed |
|---|---|---|
| 1. Matching | Two moved and renumbered pairs and two duplicate cases | Four public draft pairs and independently annotated matches |
| 2. Word comparison | Amounts, punctuation, accents and exact reconstruction | Drafter review of grouping and missed changes |
| 3–4. Office files | Untested | Define the DOCX subset and run both round-trip studies |
| 5. Browser core | Rust comparison runs in a Chromium worker | SQLite, large fixture, browser matrix and timings |
| 6–8. Typing, usability and removal | Untested | Editor benchmark, moderated sessions and removal experiment |

The experimental matcher scores every pair using word sequence similarity. It ignores numbered article prefixes for selection and flags competing candidates. The 0.70 minimum and 0.10 margin are provisional. The algorithm has no contextual anchors or explicit move markers yet. Do not use these results as production accuracy or performance estimates.

The [phase gates](IMPLEMENTATION_PLAN.md) remain open, including D2 terminology and deployment. The existing Python models can be checked independently with `python3 docs/experiments/points_model.py` and `python3 docs/experiments/storage_layout.py`.
