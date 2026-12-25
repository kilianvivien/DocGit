# DocGit

A document editor for texts that several parties negotiate.

[Français](#français) · [Product requirements](docs/PRD.md) · [Implementation plan](docs/IMPLEMENTATION_PLAN.md) · [Interface mockups](docs/mockups/index.html)

**Status: planning.** This repository contains the product specification, the delivery plan and four clickable mockups. There is no app yet. To try the mockups, download the repository and open `docs/mockups/index.html` in a browser.

## Why

Two delegations return the same draft agreement. One asks for payment within 45 days, the other within 60. The proposal said 30. In a word processor, accepting one change erases the other. Three sessions later, nobody can say who asked for what, or why the text reads as it does.

DocGit is designed to keep all of it: each party’s text, each session, each decision and its reason. It borrows this from Git, the system programmers use to work on the same code without losing anything. You won’t need Git or a command line.

## What is planned

- **Branches.** Each party’s position is a branch. So is any idea you want to try.
- **Commits.** End a session with a commit, even with points still open. They stay in the text, in square brackets, with every alternative.
- **Three ways to compare.** Tracked changes, a table with one column per position, and a visual view.
- **Drafting in the room.** Show one clause on the projector. The room sees only what you choose to show.
- **Ordinary files.** Exchange Word (.docx), LibreOffice Writer (.odt) and Markdown (.md) files with people who don’t use DocGit.

The first version will be a web prototype that keeps documents in your browser. A Mac app follows, then Windows and Linux. All of them in English and French.

## Français

**État : conception.** Ce dépôt contient le [cahier des charges](docs/PRD.md) et le [plan de développement](docs/IMPLEMENTATION_PLAN.md), en anglais, ainsi que quatre [maquettes cliquables](docs/mockups/index.html) dont l’interface existe en français. L’application n’existe pas encore. Pour essayer les maquettes, téléchargez le dépôt et ouvrez `docs/mockups/index.html` dans un navigateur.

DocGit est un éditeur de documents pour les textes négociés à plusieurs.

Deux délégations renvoient le même projet d’accord. L’une demande un paiement sous 45 jours, l’autre sous 60. La proposition en prévoyait 30. Dans un traitement de texte, accepter une modification efface l’autre. Trois séances plus tard, personne ne sait plus qui a demandé quoi, ni pourquoi le texte est rédigé ainsi.

DocGit est conçu pour tout garder : le texte de chaque partie, chaque séance, chaque décision et sa raison. Il s’inspire de Git, l’outil avec lequel les développeurs travaillent à plusieurs sur un même code sans rien perdre. Aucune connaissance de Git ne sera nécessaire.

- **Branches.** La position de chaque partie est une branche. Une idée à essayer aussi.
- **Commits.** Terminez la séance par un commit, même s’il reste des points ouverts. Ils restent dans le texte, entre crochets, avec toutes les variantes.
- **Trois façons de comparer.** Le suivi des modifications, un tableau avec une colonne par position et une vue visuelle.
- **Rédiger en séance.** Projetez une seule clause. La salle ne voit que ce que vous décidez de montrer.
- **Fichiers courants.** Échangez des fichiers Word (.docx), LibreOffice Writer (.odt) et Markdown (.md) avec ceux qui n’utilisent pas DocGit.

La première version sera un prototype web qui conserve les documents dans votre navigateur. Une application Mac suivra, puis Windows et Linux, toutes en français et en anglais.

## License / Licence

[Apache License 2.0](LICENSE)
