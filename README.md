# DocGit

A document editor for texts that several parties negotiate or write together.

[Français](#français) · [Product requirements](docs/PRD.md) · [Architecture](docs/ARCHITECTURE.md) · [Implementation plan](docs/IMPLEMENTATION_PLAN.md) · [Interface mockup](docs/mockups/index.html)

**[Try the web prototype](https://docgit-demo.vercel.app)** with the River Marel negotiation or the regional climate plan. Use only fictional or public texts. [Supported formats, limits and recovery](docs/WEB_PROTOTYPE.md).

**Local use.** [Run it locally](docs/DEVELOPMENT.md) to start a project from a Word, Writer, Markdown or text file, then import the copies that come back. DocGit finds the version each one started from, lists what its author changed, including changes they did not mark, and commits it on its own branch with the original file. Projects have branches, commits and a railway map of the history. They are saved in your browser and downloadable as one file. The editor has headings, numbered articles, lists, tables, footnotes, links and emphasis, and keeps them when a Word document starts a project. You can see the text as pages, with headers, footers and page numbers, and export a committed version as a new Word file or a PDF. Pictures, comments and suggestions are kept with the text, and open comments can go to Word and back. Use **Points** to compare source positions, propose wording, record decisions and merge working branches. **Compare** shows the changes, a table with a column per source and the session. Export the visible columns as a landscape Word table or preview one clause and publish it to a separate room window. After V1, an [agent of your own](docs/AGENT_MODE.md) is planned beside the text. The [interactive mockup](docs/mockups/index.html) illustrates the wider product plan.

**Page comparison.** In Tracks, choose two versions and select **Compare pages**. Use the paired thumbnails or adjust the overlay. Shading includes text that moved when margins changed. List only the wording, the formatting or the moves, or start a **new branch from this review** with the changes you choose.

**Review and exchange.** The current source also exchanges Writer files as fully as Word ones, exports Markdown and plain text, and supports one or more non-overlapping suggestions as tracked changes and ordered version imports on a new branch. Use Compare → Table to take a single change. The project menu offers HTML reports and a ZIP containing a bare SHA-256 Git repository. Reports may expose deleted words. Git includes committed discussions and originals. Private notes stay on this device. If a project went on in two copies, **Join another copy…** brings the branches of one beside those of the other. See the [limits](docs/WEB_PROTOTYPE.md).

**Assembling a document.** To see what changed between two files, choose **Compare two files** on the first screen. Choose **Import documents** to review several files in any order. Choose **Separate contribution** for a chapter written independently. Review where each passage belongs before committing. The arrows beside DocGit undo and redo project actions, even after reopening a project.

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
- **Ordinary files.** Exchange Word (.docx), LibreOffice Writer (.odt), Markdown (.md) and text (.txt) files with people who don’t use DocGit.

The web prototype keeps documents in your browser. [Apps for Mac, Linux and Windows](docs/DESKTOP.md) are available as an [alpha for testing](https://github.com/kilianvivien/DocGit/releases). All of them in English and French.

## Français

**[Essayer le prototype web](https://docgit-demo.vercel.app)** avec l’accord sur la rivière Marel ou le plan climat régional. Utilisez uniquement des textes fictifs ou publics. [Formats, limites et récupération](docs/WEB_PROTOTYPE.md#docgit-sur-le-web).

**Utilisation locale.** [Lancez-le en local](docs/DEVELOPMENT.md) pour créer un projet à partir d’un fichier Word, Writer, Markdown ou texte, puis importer les copies qui vous reviennent. DocGit retrouve la version de départ de chacune, liste ce que son auteur a changé, y compris ce qu’il n’a pas signalé, et la valide sur sa propre branche avec le fichier d’origine. Un projet a des branches, des commits et un historique en plan de métro. Il est enregistré dans votre navigateur et téléchargeable en un seul fichier. L’éditeur gère les titres, les articles numérotés, les listes, les tableaux, les notes, les liens et les mises en valeur, et les conserve quand un document Word ouvre un projet. Vous pouvez voir le texte en pages, avec en-têtes, pieds de page et numéros, et exporter une version validée en Word ou en PDF. Les images, les commentaires et les propositions sont conservés avec le texte, et les commentaires ouverts peuvent faire l’aller-retour avec Word. Dans **Points**, vous pouvez comparer les positions, proposer une formulation, consigner les décisions et fusionner des branches de travail. **Comparer** montre les modifications, un tableau avec une colonne par source et la séance. Exportez les colonnes visibles dans un tableau Word en paysage ou prévisualisez une clause avant de la projeter dans une fenêtre distincte. Après la V1, [votre propre agent](docs/AGENT_MODE.md) pourra travailler à côté du texte. La [maquette interactive](docs/mockups/index.html) illustre le projet complet.

DocGit est un éditeur de documents pour les textes négociés ou écrits à plusieurs.

**Comparaison des pages.** Dans Pistes, choisissez deux versions puis **Comparer les pages**. Parcourez les vignettes côte à côte ou réglez la superposition. Les zones colorées incluent le texte déplacé par un changement de marges. Ne listez que la rédaction, la mise en forme ou les déplacements, ou créez une **nouvelle branche depuis cette comparaison** avec les modifications choisies.

**Révision et échange.** Le code actuel échange les fichiers Writer aussi complètement que ceux de Word, exporte en Markdown et en texte brut, et prend en charge le suivi de plusieurs propositions sans chevauchement et l’import ordonné de versions sur une nouvelle branche. Utilisez Comparer → Tableau pour reprendre une modification. Le menu du projet propose des rapports HTML et une archive ZIP contenant un dépôt Git nu SHA-256. Les rapports peuvent révéler des mots supprimés. Git inclut les discussions validées et les originaux. Les notes privées restent sur cet appareil. Si un projet a continué dans deux copies, **Réunir avec une autre copie…** ajoute les branches de l’une à côté de celles de l’autre. Consultez les [limites](docs/WEB_PROTOTYPE.md#docgit-sur-le-web).

**Assembler un document.** Pour voir ce qui change entre deux fichiers, choisissez **Comparer deux fichiers** sur le premier écran. Choisissez **Importer des documents** pour examiner plusieurs fichiers dans l’ordre souhaité. Pour un chapitre rédigé séparément, choisissez **Contribution distincte**. Vérifiez la place de chaque passage avant de valider. Les flèches à côté de DocGit permettent d’annuler et de rétablir les actions du projet, même après sa réouverture.

Deux délégations renvoient le même projet d’accord. L’une demande un paiement sous 45 jours, l’autre sous 60. La proposition en prévoyait 30. Dans un traitement de texte, accepter une modification efface l’autre. Trois séances plus tard, personne ne sait plus qui a demandé quoi, ni pourquoi le texte est rédigé ainsi.

Il en va de même pour un plan ou un rapport composé à partir des contributions de cinq services.

DocGit est conçu pour tout garder : le texte de chaque source, chaque séance, chaque décision et sa raison. Il s’inspire de Git, l’outil avec lequel les développeurs travaillent à plusieurs sur un même code sans rien perdre. Aucune connaissance de Git ne sera nécessaire.

- **Branches.** Chaque partie ou contributeur a sa branche. Une idée à essayer aussi.
- **Import.** Déposez un fichier reçu. DocGit est conçu pour retrouver la version de départ et lister ce que l’auteur a changé, y compris ce qu’il n’a pas signalé.
- **Commits.** Terminez la séance par un commit, même s’il reste des points ouverts. Ils restent dans le texte, entre crochets, avec toutes les variantes.
- **Trois façons de comparer.** Le suivi des modifications, un tableau avec une colonne par source et une loupe qui montre sur place le texte d’une autre source.
- **Un historique en plan de métro.** Une ligne par branche, avec les commits pour stations et les fusions pour correspondances.
- **Rédiger en séance.** Projetez une seule clause. La salle ne voit que ce que vous décidez de montrer.
- **Fichiers courants.** Échangez des fichiers Word (.docx), LibreOffice Writer (.odt), Markdown (.md) et texte (.txt) avec ceux qui n’utilisent pas DocGit.

Le prototype web conserve les documents dans votre navigateur. Des [applications pour Mac, Linux et Windows](docs/DESKTOP.md#docgit-sur-votre-ordinateur) sont disponibles en [version alpha pour essai](https://github.com/kilianvivien/DocGit/releases). Toutes sont en français et en anglais.

## License / Licence

[Apache License 2.0](LICENSE)
