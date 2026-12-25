# DocGit

A document editor for texts that several parties negotiate or write together.

[Français](#français) · [Product requirements](docs/PRD.md) · [Architecture](docs/ARCHITECTURE.md) · [Implementation plan](docs/IMPLEMENTATION_PLAN.md) · [Interface mockup](docs/mockups/index.html)

**Early prototype.** [Run the local comparison](docs/DEVELOPMENT.md) to compare two pasted texts or review four synthetic examples in English and French. Review uncertain matches by original line number. Compared texts stay in the tab until reload. You can also write a plain-text project with branches, commits and a railway map of the history, saved in your browser and downloadable as one file. The [interactive mockup](docs/mockups/index.html) illustrates the wider product plan. Formatted editing, Word and Markdown import, and merging are still planned.

## Why

Two delegations return the same draft agreement. One asks for payment within 45 days, the other within 60. The proposal said 30. In a word processor, accepting one change erases the other. Three sessions later, nobody can say who asked for what, or why the text reads as it does.

The same happens to a plan or a report assembled from the contributions of five departments.

DocGit is designed to keep all of it: each source’s text, each session, each decision and its reason. It borrows this from Git, the system programmers use to work on the same code without losing anything. You won’t need Git or a command line.

## What is planned

- **Branches.** Each party or contributor has a branch. So does any idea you want to try.
- **Import.** Drop in a returned file. DocGit is designed to find the version it started from and list what its author changed, including changes they did not mark.
- **Commits.** End a session with a commit, even with points still open. They stay in the text, in square brackets, with every alternative.
- **Three ways to compare.** Tracked changes, a table with one column per source, and a lens that shows another source’s text in place.
- **History as a railway map.** One line per branch, with commits as stations and merges as interchanges.
- **Drafting in the room.** Show one clause on the projector. The room sees only what you choose to show.
- **Ordinary files.** Exchange Word (.docx), LibreOffice Writer (.odt) and Markdown (.md) files with people who don’t use DocGit.

The first version will be a web prototype that keeps documents in your browser. A Mac app follows, then Windows and Linux. All of them in English and French.

## Français

**Premier prototype.** [Lancez la comparaison en local](docs/DEVELOPMENT.md) pour comparer deux textes collés ou examiner quatre exemples fictifs en français et en anglais. Vérifiez les correspondances incertaines à l’aide des numéros de ligne. Les textes comparés restent dans l’onglet jusqu’au rechargement. Vous pouvez aussi rédiger un projet en texte brut, avec des branches, des commits et un historique en plan de métro, enregistré dans votre navigateur et téléchargeable en un seul fichier. La [maquette interactive](docs/mockups/index.html) illustre le projet complet. La mise en forme, l’import Word et Markdown et la fusion restent à développer.

DocGit est un éditeur de documents pour les textes négociés ou écrits à plusieurs.

Deux délégations renvoient le même projet d’accord. L’une demande un paiement sous 45 jours, l’autre sous 60. La proposition en prévoyait 30. Dans un traitement de texte, accepter une modification efface l’autre. Trois séances plus tard, personne ne sait plus qui a demandé quoi, ni pourquoi le texte est rédigé ainsi.

Il en va de même pour un plan ou un rapport composé à partir des contributions de cinq services.

DocGit est conçu pour tout garder : le texte de chaque source, chaque séance, chaque décision et sa raison. Il s’inspire de Git, l’outil avec lequel les développeurs travaillent à plusieurs sur un même code sans rien perdre. Aucune connaissance de Git ne sera nécessaire.

- **Branches.** Chaque partie ou contributeur a sa branche. Une idée à essayer aussi.
- **Import.** Déposez un fichier reçu. DocGit est conçu pour retrouver la version de départ et lister ce que l’auteur a changé, y compris ce qu’il n’a pas signalé.
- **Commits.** Terminez la séance par un commit, même s’il reste des points ouverts. Ils restent dans le texte, entre crochets, avec toutes les variantes.
- **Trois façons de comparer.** Le suivi des modifications, un tableau avec une colonne par source et une loupe qui montre sur place le texte d’une autre source.
- **Un historique en plan de métro.** Une ligne par branche, avec les commits pour stations et les fusions pour correspondances.
- **Rédiger en séance.** Projetez une seule clause. La salle ne voit que ce que vous décidez de montrer.
- **Fichiers courants.** Échangez des fichiers Word (.docx), LibreOffice Writer (.odt) et Markdown (.md) avec ceux qui n’utilisent pas DocGit.

La première version sera un prototype web qui conserve les documents dans votre navigateur. Une application Mac suivra, puis Windows et Linux, toutes en français et en anglais.

## License / Licence

[Apache License 2.0](LICENSE)
