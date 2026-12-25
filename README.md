# DocGit

A quiet document editor for complicated revisions.

[Français](#français) · [Product requirements](docs/PRD.md) · [Implementation plan](docs/IMPLEMENTATION_PLAN.md)

**Status — Planning.** This repository contains the product specification and delivery plan. There is no installable app or live demo yet.

## One document, several possible endings

You send a proposal to two reviewers. One moves a clause and changes the payment term from 30 to 45 days. The other proposes 60 days and corrects a price in a table.

DocGit is designed to let you keep the move and the price correction, see all three payment terms together, and write the final wording yourself. Later, you can reopen the exact version you sent and see why the wording changed.

## Planned workflow

1. **Write** in a focused editor for Word documents (.docx), Markdown (.md) and LibreOffice Writer documents (.odt).
2. **Create a draft** from any saved version. Explore alternatives side by side without overwriting the original.
3. **Review** inline, side by side, in a change table, on a section map or page by page. Attach comments to specific words, cells or changes.
4. **Merge** the edits you want, resolve conflicts and export a clean document or a comparison report. Keep the decision history in your local project.

DocGit borrows branching and merging from Git. You won’t need Git or a command line to use it.

The first preview targets **Apple silicon Macs and a browser demo**, with English and French from day one. Early Mac builds will be unnotarized. Windows and Linux are planned for V1. The technical plan explores a shared Rust engine and WebAssembly for the browser.

## Français

**DocGit est en phase de conception.** Le dépôt contient le [cahier des charges](docs/PRD.md) et le [plan de développement](docs/IMPLEMENTATION_PLAN.md), tous deux en anglais. Aucune application ni démo publique n’est encore disponible.

DocGit est un éditeur de documents pensé pour les textes qui passent entre plusieurs mains. Imaginez que deux personnes relisent un devis. L’une déplace une clause et propose un délai de paiement de 45 jours au lieu de 30. L’autre propose 60 jours et corrige un prix dans un tableau.

Avec DocGit, vous pourrez conserver le déplacement et le prix corrigé, comparer les trois délais et rédiger la clause définitive. Vous pourrez ensuite retrouver la version envoyée et les commentaires qui expliquent votre décision.

- Rédigez vos documents Word (.docx), Markdown (.md) et LibreOffice Writer (.odt).
- Créez plusieurs brouillons à partir d’une même version, sans avoir à connaître Git.
- Comparez les modifications dans le texte, côte à côte, dans un tableau, sur une carte des sections ou page par page.
- Fusionnez les modifications retenues et exportez un document sans annotations ou un rapport comparatif. L’historique reste dans votre projet local.

La première préversion est prévue sur Mac avec puce Apple, avec une démo dans le navigateur. Les deux seront disponibles en français et en anglais. Les premières versions pour Mac ne seront pas notariées par Apple. Windows et Linux sont prévus pour la V1.

## License / Licence

[Apache License 2.0](LICENSE)
