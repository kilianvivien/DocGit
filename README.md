<p align="center"><img src="docs/images/icon.png" width="112" alt=""></p>
<h1 align="center">DocGit</h1>
<p align="center"><strong>The document editor that keeps every version, every position and every decision.</strong><br>
For texts that several parties negotiate or write together.</p>
<p align="center">
<a href="https://docgit-demo.vercel.app"><strong>Try it in the browser</strong></a> ·
<a href="https://github.com/kilianvivien/DocGit/releases">Download the alpha</a> ·
<a href="docs/WEB_PROTOTYPE.md">Limits</a> ·
<a href="#français">Français</a>
</p>

<p align="center"><img src="docs/images/compare-en.png" width="860" alt="A table with the starting version, the Assembly, the Council and the compromise side by side, with the changed words marked"></p>

> [!WARNING]
> DocGit is a preview. Use it only with fictional or public texts.

Two delegations return the same draft agreement. One asks for payment within 45 days, the other within 60. The proposal said 30. In a word processor, accepting one change erases the other. Three sessions later, nobody can say who asked for what, or why the text reads as it does.

DocGit keeps all of it: each source’s text, each session, each decision and its reason. It borrows this from Git, the system programmers use to work on the same code without losing anything. You need neither Git nor a command line.

## What it does

### Keeps disagreements open

Drop in a returned Word or Writer file. DocGit finds the version it started from, lists what its author changed, marked or not, and puts it on its own branch. Where the sources disagree, the clause becomes a **point** that holds every wording until you decide. You can commit a session with points still open.

<img src="docs/images/points-en.png" width="860" alt="The page with a clause highlighted, and the pane on the right with the starting version and the wording of the Assembly and the Council">

### Shows the history as a railway map

One line per branch, commits as stations, merges as interchanges. Open any version, compare two, or start a branch from the changes you choose. Undo reaches your typing, your comments and the actions of the project.

<img src="docs/images/tracks-en.png" width="860" alt="Three coloured lines for main, the Council and the Assembly, with the changes of one commit below">

### Works with the agent you already have

In the desktop apps, **Mistral Vibe, Codex or Antigravity** can work beside the text with your own account. Ask for a comparison, a compromise, a commit or a merge. It shows the words it wants to change and waits for you, unless you decide otherwise. **Claude Code** connects from its own window. A service with an API key, such as **Albert API**, works in the same place, and other compatible services also work in the browser.

<img src="docs/images/agent-en.png" width="860" alt="The Agent tab, where Mistral Vibe compares two branches and asks to edit one sentence, with the buttons Allow and Refuse">

*The picture shows a scripted conversation. The agent is new and experimental. It is in the source code and will be in the next alpha. It has not been tried yet with real accounts. What it reads goes to its maker. [What it can do, and what is not checked](docs/AGENT_MODE.md).*

### And the rest of the work

| | |
|---|---|
| **Write** | Headings, numbered clauses, tables, footnotes, pictures, fonts, contents, signature blocks, headers and footers, and a view of the pages |
| **Compare** | Tracked changes, a column for each source, a lens over the text, and whole pages |
| **Discuss** | Comments, suggestions, and private notes that never leave your device |
| **Meet** | One clause on the projector. The room sees only what you publish |
| **Exchange** | Word and Writer with comments and tracked changes, Markdown, text, PDF, HTML reports, and a real Git repository. Also starts from PDF, slides, sheets and older Word files |
| **Settle in** | English and French, light and dark, from the keyboard |

## Get it

| | |
|---|---|
| **Browser** | [docgit-demo.vercel.app](https://docgit-demo.vercel.app), in a recent Chromium browser. Start with the River Marel sample |
| **Mac, Linux, Windows** | [Alpha builds](https://github.com/kilianvivien/DocGit/releases) and [how to install them](docs/DESKTOP.md) |
| **From the source** | [Development guide](docs/DEVELOPMENT.md) |

Documents stay in your browser or in a file on your computer. DocGit has no account and no server for them.

## How far it is

The features planned for version 1 are written, apart from a [short list](docs/HANDOVER.md#left-out-of-v1-or-waiting). What remains is mostly trying them: Microsoft Word, real Macs and Windows computers, agents with real accounts, and people who draft for a living. The [plan](docs/IMPLEMENTATION_PLAN.md#next-steps) has the next steps.

**Built, not turned on yet:** [updates](docs/UPDATES.md) of the desktop apps from the app itself. **Later:** working on one text at the same time.

[Product requirements](docs/PRD.md) · [Architecture](docs/ARCHITECTURE.md) · [Plan](docs/IMPLEMENTATION_PLAN.md) · [Evidence so far](docs/QUALIFICATION.md)

---

## Français

**L’éditeur de documents qui garde chaque version, chaque position et chaque décision.** Pour les textes négociés ou écrits à plusieurs.

**[Essayer dans le navigateur](https://docgit-demo.vercel.app)** · [Télécharger l’alpha](https://github.com/kilianvivien/DocGit/releases) · [Limites](docs/WEB_PROTOTYPE.md#docgit-sur-le-web)

<p align="center"><img src="docs/images/compare-fr.png" width="860" alt="Un tableau avec la version de départ, l’Assemblée, le Conseil et le compromis côte à côte, et les mots modifiés signalés"></p>

> [!WARNING]
> DocGit est un aperçu. Utilisez uniquement des textes fictifs ou publics.

Deux délégations renvoient le même projet d’accord. L’une demande un paiement sous 45 jours, l’autre sous 60. La proposition en prévoyait 30. Dans un traitement de texte, accepter une modification efface l’autre. Trois séances plus tard, personne ne sait plus qui a demandé quoi, ni pourquoi le texte est rédigé ainsi.

DocGit garde tout : le texte de chaque source, chaque séance, chaque décision et sa raison. Il s’inspire de Git, l’outil avec lequel les développeurs travaillent à plusieurs sur un même code sans rien perdre. Aucune connaissance de Git n’est nécessaire.

### Les désaccords restent ouverts

Déposez un fichier Word ou Writer reçu. DocGit retrouve la version de départ, liste ce que l’auteur a changé, signalé ou non, et le place sur sa propre branche. Quand les sources s’opposent, la clause devient un **point** qui garde toutes les rédactions jusqu’à votre décision. Vous pouvez valider une séance avec des points encore ouverts.

<img src="docs/images/points-fr.png" width="860" alt="La page avec une clause surlignée, et le volet droit avec la version de départ et les rédactions de l’Assemblée et du Conseil">

### L’historique est un plan de métro

Une ligne par branche, les commits pour stations, les fusions pour correspondances. Ouvrez une version, comparez-en deux ou créez une branche avec les modifications choisies. L’annulation couvre la saisie, les commentaires et les actions du projet.

<img src="docs/images/tracks-fr.png" width="860" alt="Trois lignes de couleur pour main, le Conseil et l’Assemblée, et les modifications d’un commit en dessous">

### Il travaille avec l’agent que vous avez déjà

Dans les applications de bureau, **Mistral Vibe, Codex ou Antigravity** peut travailler à côté du texte avec votre propre compte. Demandez une comparaison, un compromis, un commit ou une fusion. Il montre les mots qu’il veut changer et attend votre accord, sauf si vous en décidez autrement. **Claude Code** se connecte depuis sa propre fenêtre. Un service avec une clé d’API, comme **Albert API**, répond au même endroit, et d’autres services compatibles fonctionnent aussi dans le navigateur.

<img src="docs/images/agent-fr.png" width="860" alt="L’onglet Agent, où Mistral Vibe compare deux branches et demande à modifier une phrase, avec les boutons pour autoriser ou refuser">

*L’image montre une conversation scénarisée. L’agent est nouveau et expérimental. Il est dans le code source et sera dans la prochaine alpha. Il n’a pas encore été essayé avec de vrais comptes. Ce qu’il lit est transmis à son éditeur. [Ce qu’il peut faire et ce qui reste à vérifier](docs/AGENT_MODE.md) (en anglais).*

### Et le reste du travail

| | |
|---|---|
| **Rédiger** | Titres, clauses numérotées, tableaux, notes, images, polices, sommaire, blocs de signature, en-têtes et pieds de page, et une vue des pages |
| **Comparer** | Suivi des modifications, une colonne par source, une loupe sur le texte et des pages entières |
| **Discuter** | Commentaires, propositions, et notes privées qui ne quittent pas votre appareil |
| **Se réunir** | Une seule clause au projecteur. La salle ne voit que ce que vous publiez |
| **Échanger** | Word et Writer avec commentaires et suivi des modifications, Markdown, texte, PDF, rapports HTML et un vrai dépôt Git. Part aussi d’un PDF, de diapos, d’un tableur ou d’un ancien fichier Word |
| **S’installer** | Français et anglais, clair et sombre, au clavier |

### L’obtenir

| | |
|---|---|
| **Navigateur** | [docgit-demo.vercel.app](https://docgit-demo.vercel.app), dans un navigateur Chromium récent. Commencez par l’exemple de la rivière Marel |
| **Mac, Linux, Windows** | [Versions alpha](https://github.com/kilianvivien/DocGit/releases) et [leur installation](docs/DESKTOP.md#docgit-sur-votre-ordinateur) |
| **Depuis le code source** | [Guide de développement](docs/DEVELOPMENT.md#essai-en-français) |

Vos documents restent dans votre navigateur ou dans un fichier sur votre ordinateur. DocGit n’a ni compte ni serveur pour eux.

### Où en est le projet

Les fonctions prévues pour la version 1 sont écrites, sauf une [courte liste](docs/HANDOVER.md#left-out-of-v1-or-waiting). Il reste surtout à les essayer : Microsoft Word, de vrais Mac et PC sous Windows, des agents avec de vrais comptes, et des personnes dont le métier est de rédiger. Le [plan](docs/IMPLEMENTATION_PLAN.md#next-steps) décrit la suite.

**Écrit, pas encore activé :** la [mise à jour](docs/UPDATES.md) des applications de bureau depuis l’application (en anglais). **Plus tard :** écrire à plusieurs en même temps.

## License / Licence

[Apache License 2.0](LICENSE)
