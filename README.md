<p align="center"><img src="docs/images/icon.png" width="112" alt=""></p>
<h1 align="center">DocGit</h1>
<p align="center"><strong>The document editor that keeps every version, every position and every decision.</strong><br>
For texts that several parties negotiate or write together.</p>
<p align="center">
<a href="https://docgit-demo.vercel.app"><strong>Try it in the browser</strong></a> ·
<a href="https://github.com/kilianvivien/DocGit/releases">Download</a> ·
<a href="docs/WEB_PROTOTYPE.md">Limits</a> ·
<a href="#français">Français</a>
</p>

<p align="center"><img src="docs/images/compare-en.png" width="860" alt="A table with the starting version, the Assembly, the Council and the final text side by side, with the changed words marked"></p>

> [!WARNING]
> DocGit is a preview. Use it only with fictional or public texts.

Two delegations return the same draft agreement. One asks for payment within 45 days, the other within 60. The proposal said 30. In a word processor, accepting one change erases the other. Three sessions later, nobody can say who asked for what, or why the text reads as it does.

DocGit keeps all of it: each source’s text, each session, each decision and its reason. It borrows this from Git, the system programmers use to work on the same code without losing anything. You need neither Git nor a command line.

## What it does

### Puts every version side by side

One row for each paragraph or article, one column for each version, as in the four-column tables of the European Union. A column can be a branch, an earlier commit or a file that you drop. Drag the columns into order, take passages from any of them into the **final text**, and commit it.

### Keeps disagreements open

Drop in a returned Word or Writer file. DocGit finds the version it started from, lists what its author changed, marked or not, and puts it on its own branch. Where the sources disagree, the clause becomes a **point** that holds every wording until you decide. You can commit a session with points still open.

<img src="docs/images/points-en.png" width="860" alt="The page with a clause highlighted, and the pane on the right with the starting version and the wording of the Assembly and the Council">

### Shows the history as a railway map

One line per branch, commits as stations, merges as interchanges. Open any version, compare two, or start a branch from the changes you choose. Undo reaches your typing, your comments and the actions of the project.

<img src="docs/images/tracks-en.png" width="860" alt="Three coloured lines for main, the Council and the Assembly, with the changes of one commit below">

### Works with the agent you already have

Ask for a comparison, a compromise, a commit or a merge. The agent works beside the text, shows the words it wants to change and waits for you, unless you decide otherwise.

| Agent | Where | With |
|---|---|---|
| **Mistral Vibe, Codex, Antigravity** | Desktop apps | Your own account |
| **Claude Code** | Desktop apps, connected from its own window | Your own account |
| **Albert API**, of the French State | Desktop apps | Your API key |
| **Another service** with an OpenAI-compatible API | Desktop apps. In the browser, if it accepts calls from web pages | Your API key |

**Correct, rephrase and define** are in the right-click menu. On a Mac with Apple Intelligence and macOS 26, Apple’s model does it and the text stays on the Mac. Elsewhere, your service does it.

<img src="docs/images/agent-en.png" width="860" alt="The Agent tab, where Mistral Vibe compares two branches and asks to edit one sentence, with the buttons Allow and Refuse">

*The picture shows a scripted conversation. The agents are experimental and come with version 0.1.0. Mistral Vibe and Albert API were tried with real accounts, the others not yet. What an agent reads goes to its maker. [What it can do, and what is not checked](docs/AGENT_MODE.md).*

### Keeps your sources beside the text

Right-click a project and open its **context**: rules, reports, earlier contracts. DocGit turns them into Markdown inside the project file, searches them, and lets the agent answer from them. They never enter the text or its exports. An index with a summary of each document comes from your agent, or from Apple’s model on a Mac, where nothing leaves the computer. *[Since 0.2.0](docs/PROJECT_CONTEXT.md).*

### And the rest of the work

| | |
|---|---|
| **Write** | Headings, numbered clauses, tables, footnotes, pictures, fonts, contents, signature blocks, headers and footers, and a view of the pages |
| **Compare** | A table with the versions you choose, tracked changes, a lens over the text, and whole pages |
| **Discuss** | Comments, suggestions, and private notes that never leave your device |
| **Review** | Mark each change as seen and go on where you stopped, search every version, and follow one clause through time |
| **Meet** | An agenda by topic, one clause on the projector, and minutes at the end. The room sees only what you publish |
| **Exchange** | Word and Writer with comments and tracked changes, Markdown, text, PDF, HTML reports, and a real Git repository. Also starts from PDF, slides, sheets and older Word files |
| **Settle in** | English and French, light and dark, from the keyboard |

## Get it

| | |
|---|---|
| **Browser** | [docgit-demo.vercel.app](https://docgit-demo.vercel.app), in a recent Chromium browser. Start with the River Marel sample |
| **Mac** | [Version 0.2.1](https://github.com/kilianvivien/DocGit/releases/tag/v0.2.1), with its limits, and [how to install it](docs/DESKTOP.md) |
| **Linux** | [Version 0.2.0](https://github.com/kilianvivien/DocGit/releases/tag/v0.2.0) |
| **Windows** | [Alpha 2](https://github.com/kilianvivien/DocGit/releases/tag/v0.1.0-alpha.2) |
| **From the source** | [Build the desktop app](docs/DESKTOP.md#building) on your own computer, or start with the [development guide](docs/DEVELOPMENT.md) |

Documents stay in your browser or in a file on your computer. DocGit has no account and no server for them. Only an agent or a service that you connect yourself receives what it reads.

## How far it is

The features planned for version 1 are written, apart from a [short list](docs/HANDOVER.md#left-out-of-v1-or-waiting). What remains is mostly trying them: Microsoft Word, Windows computers, more Macs, the other agents with real accounts, and people who draft for a living. **In progress for 0.3.0:** a lighter, faster and more reliable app, Word files that come back intact, and a better agent. The [draft notes](docs/releases/v0.3.0.md) cover the saving fix, mixed agent drafts, proposed comparison rows, sourced briefings and contribution reviews. None of it is published yet. See the [plan](docs/IMPLEMENTATION_PLAN.md) and [where it stands](docs/SESSION_HANDOVER.md).

**Since 0.1.0:** [updates](docs/UPDATES.md) of the desktop apps from GitHub, if you want them. **Since 0.2.0, on the Mac and Linux:** the [comparison table](docs/WEB_PROTOTYPE.md#compare-in-a-table) with columns of your choice, and the [project context](docs/PROJECT_CONTEXT.md). **Later:** working on one text at the same time.

[Product requirements](docs/PRD.md) · [Architecture](docs/ARCHITECTURE.md) · [Plan](docs/IMPLEMENTATION_PLAN.md) · [Evidence so far](docs/QUALIFICATION.md)

---

## Français

**L’éditeur de documents qui garde chaque version, chaque position et chaque décision.** Pour les textes négociés ou écrits à plusieurs.

**[Essayer dans le navigateur](https://docgit-demo.vercel.app)** · [Télécharger](https://github.com/kilianvivien/DocGit/releases) · [Limites](docs/WEB_PROTOTYPE.md#docgit-sur-le-web)

<p align="center"><img src="docs/images/compare-fr.png" width="860" alt="Un tableau avec la version de départ, l’Assemblée, le Conseil et le texte final côte à côte, et les mots modifiés signalés"></p>

> [!WARNING]
> DocGit est un aperçu. Utilisez uniquement des textes fictifs ou publics.

Deux délégations renvoient le même projet d’accord. L’une demande un paiement sous 45 jours, l’autre sous 60. La proposition en prévoyait 30. Dans un traitement de texte, accepter une modification efface l’autre. Trois séances plus tard, personne ne sait plus qui a demandé quoi, ni pourquoi le texte est rédigé ainsi.

DocGit garde tout : le texte de chaque source, chaque séance, chaque décision et sa raison. Il s’inspire de Git, l’outil avec lequel les développeurs travaillent à plusieurs sur un même code sans rien perdre. Aucune connaissance de Git n’est nécessaire.

### Toutes les versions côte à côte

Une ligne par paragraphe ou par article, une colonne par version, comme dans les tableaux à quatre colonnes de l’Union européenne. Une colonne peut être une branche, un commit antérieur ou un fichier que vous déposez. Glissez les colonnes dans l’ordre voulu, reprenez des passages de chacune dans le **texte final**, puis validez.

### Les désaccords restent ouverts

Déposez un fichier Word ou Writer reçu. DocGit retrouve la version de départ, liste ce que l’auteur a changé, signalé ou non, et le place sur sa propre branche. Quand les sources s’opposent, la clause devient un **point** qui garde toutes les rédactions jusqu’à votre décision. Vous pouvez valider une séance avec des points encore ouverts.

<img src="docs/images/points-fr.png" width="860" alt="La page avec une clause surlignée, et le volet droit avec la version de départ et les rédactions de l’Assemblée et du Conseil">

### L’historique est un plan de métro

Une ligne par branche, les commits pour stations, les fusions pour correspondances. Ouvrez une version, comparez-en deux ou créez une branche avec les modifications choisies. L’annulation couvre la saisie, les commentaires et les actions du projet.

<img src="docs/images/tracks-fr.png" width="860" alt="Trois lignes de couleur pour main, le Conseil et l’Assemblée, et les modifications d’un commit en dessous">

### Il travaille avec l’agent que vous avez déjà

Demandez une comparaison, un compromis, un commit ou une fusion. L’agent travaille à côté du texte, montre les mots qu’il veut changer et attend votre accord, sauf si vous en décidez autrement.

| Agent | Où | Avec |
|---|---|---|
| **Mistral Vibe, Codex, Antigravity** | Applications de bureau | Votre propre compte |
| **Claude Code** | Applications de bureau, connecté depuis sa propre fenêtre | Votre propre compte |
| **Albert API**, de l’État | Applications de bureau | Votre clé d’API |
| **Un autre service** compatible avec l’API d’OpenAI | Applications de bureau. Dans le navigateur, s’il accepte les appels des pages web | Votre clé d’API |

**Corriger, reformuler et définir** sont dans le menu du clic droit. Sur un Mac avec Apple Intelligence et macOS 26, le modèle d’Apple s’en charge et le texte reste sur le Mac. Ailleurs, c’est votre service.

<img src="docs/images/agent-fr.png" width="860" alt="L’onglet Agent, où Mistral Vibe compare deux branches et demande à modifier une phrase, avec les boutons pour autoriser ou refuser">

*L’image montre une conversation scénarisée. Les agents sont expérimentaux et arrivent avec la version 0.1.0. Mistral Vibe et Albert API ont été essayés avec de vrais comptes, pas encore les autres. Ce qu’un agent lit est transmis à son éditeur. [Ce qu’il peut faire et ce qui reste à vérifier](docs/AGENT_MODE.md) (en anglais).*

### Vos sources restent à côté du texte

Faites un clic droit sur un projet et ouvrez son **contexte** : règles, rapports, anciens contrats. DocGit les convertit en Markdown dans le fichier du projet, y cherche et laisse l’agent s’en servir pour répondre. Ils n’entrent jamais dans le texte ni dans ses exports. Un index avec un résumé de chaque document vient de votre agent, ou du modèle d’Apple sur un Mac, sans que rien ne quitte l’ordinateur. *[Depuis la 0.2.0](docs/PROJECT_CONTEXT.md) (en anglais).*

### Et le reste du travail

| | |
|---|---|
| **Rédiger** | Titres, clauses numérotées, tableaux, notes, images, polices, sommaire, blocs de signature, en-têtes et pieds de page, et une vue des pages |
| **Comparer** | Un tableau avec les versions de votre choix, le suivi des modifications, une loupe sur le texte et des pages entières |
| **Discuter** | Commentaires, propositions, et notes privées qui ne quittent pas votre appareil |
| **Relire** | Marquer chaque modification comme vue et reprendre où vous étiez, chercher dans toutes les versions, suivre une clause dans le temps |
| **Se réunir** | Un ordre du jour par thème, une seule clause au projecteur et un relevé à la fin. La salle ne voit que ce que vous publiez |
| **Échanger** | Word et Writer avec commentaires et suivi des modifications, Markdown, texte, PDF, rapports HTML et un vrai dépôt Git. Part aussi d’un PDF, de diapos, d’un tableur ou d’un ancien fichier Word |
| **S’installer** | Français et anglais, clair et sombre, au clavier |

### L’obtenir

| | |
|---|---|
| **Navigateur** | [docgit-demo.vercel.app](https://docgit-demo.vercel.app), dans un navigateur Chromium récent. Commencez par l’exemple de la rivière Marel |
| **Mac** | [Version 0.2.1](https://github.com/kilianvivien/DocGit/releases/tag/v0.2.1), avec ses limites, et [son installation](docs/DESKTOP.md#docgit-sur-votre-ordinateur) |
| **Linux** | [Version 0.2.0](https://github.com/kilianvivien/DocGit/releases/tag/v0.2.0) |
| **Windows** | [Alpha 2](https://github.com/kilianvivien/DocGit/releases/tag/v0.1.0-alpha.2) |
| **Depuis le code source** | [Construire l’application](docs/DESKTOP.md#building) sur votre ordinateur (en anglais), ou commencer par le [guide de développement](docs/DEVELOPMENT.md#essai-en-français) |

Vos documents restent dans votre navigateur ou dans un fichier sur votre ordinateur. DocGit n’a ni compte ni serveur pour eux. Seul un agent ou un service que vous connectez vous-même reçoit ce qu’il lit.

### Où en est le projet

Les fonctions prévues pour la version 1 sont écrites, sauf une [courte liste](docs/HANDOVER.md#left-out-of-v1-or-waiting). Il reste surtout à les essayer : Microsoft Word, des PC sous Windows, d’autres Mac, les autres agents avec de vrais comptes, et des personnes dont le métier est de rédiger. **En cours pour la 0.3.0 :** une app plus légère, plus rapide et plus fiable, des fichiers Word qui reviennent intacts et un meilleur agent. Les [notes provisoires](docs/releases/v0.3.0.md#français) présentent la correction de l’enregistrement, les brouillons de l’agent, les compromis dans le tableau, les comptes rendus avec sources et la relecture des contributions. Rien n’en est encore publié. Voir le [plan](docs/IMPLEMENTATION_PLAN.md) et [où en est le travail](docs/SESSION_HANDOVER.md).

**Depuis la 0.1.0 :** la [mise à jour](docs/UPDATES.md) des applications de bureau depuis GitHub, si vous la souhaitez (en anglais). **Depuis la 0.2.0, sur Mac et Linux :** le [tableau comparatif](docs/WEB_PROTOTYPE.md#comparer-dans-un-tableau) avec les colonnes de votre choix, et le [contexte du projet](docs/PROJECT_CONTEXT.md) (en anglais). **Plus tard :** écrire à plusieurs en même temps.

## License / Licence

[Apache License 2.0](LICENSE)
