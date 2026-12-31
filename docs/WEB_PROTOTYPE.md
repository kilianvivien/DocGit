# DocGit on the web

[Open DocGit](https://docgit-demo.vercel.app) · [Français](#docgit-sur-le-web) · [Run locally](DEVELOPMENT.md)

**Use only fictional or public texts.** DocGit processes your files in the browser. The hosting service delivers the app. It also counts visits, [without your documents](#visit-counts). Each browser profile and site address has its own projects. A shared computer account can expose your projects to other people.

## Try a project

Choose **River Marel agreement** to continue a negotiation. In **Compare → Table**, compare 45 and 60 days with the initial 30, and take one of them into the final text. To follow the negotiation itself, propose a deadline in **Points**, record agreement and close the session with the review period still open. Reopen the project from the sidebar.

Choose **Regional climate plan** to combine contributions. Open the pane on the right. In **Points**, select Transport and Housing in the order you want. Propose and approve both together. Review Nature’s contribution separately. Expand each decision to see its sources.

Use **⋯ → Reset sample** to open a fresh copy. The previous version stays in My projects so you can recover your changes. Reset applies only to built-in samples. Downloaded projects reopen as independent projects. The sample text follows the interface language at creation. Changing language keeps existing text and history intact.

## Compare in a table

**Compare → Table** has a row for each paragraph and a column for each version. The first column is the source and the last one is the final text.

- **Choose the versions.** **+ Column** adds a branch, an earlier commit or a file. You can also drop files on the table, or drag a branch from the sidebar. **Tracks → Add to the table** does it from the history. A file gets a branch of its own.
- **Arrange them.** Drag the name of a column, or press Alt with an arrow key. Choose the name to show another version, rename it, compare it with the column before or remove it.
- **Choose the rows.** **Paragraphs** or **Articles**, and all rows, only the differences or what is still to settle. If a passage stands in the wrong row, drag it to the right one.
- **Make the final text.** Choose the letter of a version in the last column, drag a passage there or write. **Commit final text** saves it on a new branch or on the one it starts from. The other versions do not change.
- **Share it.** The export button gives a landscape Word or PDF copy of what is on screen. It contains the names, statuses and notes that you show. Check them before sharing.

The choice between colours and the bold italics of EU documents is in **Settings → Documents**.

Limits: up to eight columns. A passage that a version moved stays, in the final text, where the starting version has it. A copy of the table that comes back edited is imported as an ordinary document.

## Review a history

Open **Tracks → Explore…**. Search a branch, including versions merged into it, or search every branch and tag. Results group identical passages and link to their first and last appearances in Tracks. **Return to selection** restores the previous comparison. The search reads committed paragraphs, cells and footnotes locally. It keeps no search index.

Choose **Follow a clause** and pin a passage in a version before the change. Choose which branch to follow. The trail follows the first parent at merges and shows wording and position changes. If a passage disappears or might have split, choose its successor or end the trail. That choice lasts for this review only.

Choose **Session minutes** to preview a point’s starting state and subsequent decisions through the end version. The starting list follows the first parent of the end version. It defaults to the preceding session close or the first version. The text file contains the preview, including reasons, conditions, names and earlier wording. Check it before sharing. Private notes and uncommitted drafts stay out.

**Check figures** appears beside the comparison filters when a number changes. It recognizes common amounts, dates, percentages and units. Check the original spelling in context, particularly where a comma could separate thousands or decimals.

For Word, Writer, PDF, Markdown and plain text copies of commits, check the version, comments and pending suggestions in the export dialog. **Export with omissions** accepts the displayed losses for this copy. The filename setting is local to each format, and **Settings → Documents** shows them all, with the usual format of text copies. Choosing to include comments applies only to the current copy. For a Word copy, **Use the look of a Word file…** takes the styles, margins, headers and footers of another file, but none of its text. That file is not kept.

**Prepare a meeting.** **Session** groups the points by topic. Move them with the arrows, and rename a topic by typing in its heading. Points that wait for something stand under **Carried forward** with their reason. The order stays on this device. In **Changes**, identical positions share one entry with every name and a count.

**Resume a review.** In **Tracks → Changes**, mark each change as reviewed. DocGit remembers on this device where you stopped and what you filtered. A passage that changes later has to be reviewed again.

**An agent with your own API key.** The **Agent** tab works with a service that accepts calls from web pages and has the chat API of OpenAI. What the agent reads goes to that service. Albert API, Mistral Vibe, Codex, Antigravity and Claude Code work only in the desktop apps, and the pane says so. See [agent mode](AGENT_MODE.md#a-service-with-an-api-key).

**Project context.** Right-click a project, or open its menu ⋯, and choose **Project context…**. Add rules, reports or notes to consult beside the text. They become Markdown in the project, with a list of what the conversion left out. They are never part of the text or its exports, but they are in every copy of the project that you download. See [project context](PROJECT_CONTEXT.md).

## Supported files and limits

| File                        | What works                                                                                                                | Limits                                                                                                                                   |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| Writer `.odt`               | Everything listed for Word, except the landscape column table                                                             | Same size limits as Word. Highlight colours Writer has and DocGit does not become the nearest one                                        |
| Word `.docx`                | Start a project, import a return, export a clean or bracketed copy, tracked changes since a version, or a landscape table | 20 MiB per file, 32 MiB per unpacked part, 10,000 package entries, 2 MiB of text                                                         |
| Markdown `.md`, `.markdown` | Start a project, import a contribution, export a clean or bracketed copy                                                  | UTF-8, up to 2 MiB. Code becomes text. Raw HTML is omitted and image descriptions become text. The export lists what the copy leaves out |
| Text `.txt`                 | The same as Markdown                                                                                                      | UTF-8, up to 2 MiB. Only the words and the paragraphs                                                                                    |
| DocGit `.docgit`            | Download and reopen the project with history, originals and working edits                                                 | Limited by available memory and browser storage. Treat the whole file as private                                                         |

**Other kinds of files** can start a project or come back as a contribution: `.doc`, `.rtf`, `.pdf`, `.epub`, PowerPoint, Excel, `.ods`, `.odp`, `.csv` and `.tsv`. Their words, titles, lists, tables, bold and italics become editable. Pictures, page setup, headers and comments are left out, and tracked changes are not recognised: deleted and inserted words can stand side by side. The import says so first, and keeps the original file. Exports are written as Word, Writer, PDF, Markdown or text. The reader is downloaded from the same site the first time it is needed, about 4 MB. The file is read in your browser.

One MiB is 1,048,576 bytes. Password-protected documents and scanned PDF are unsupported. New Word copies keep the styles, numbers, fonts, spacing and page setup, and pictures, also in tables, headers and footers. When the project began with a Word file, passages that nobody changed come back as they were in it, and the export dialog says how many. On the 0.3 branch, supported equations, drawings and text boxes can return to Word as objects. For unsupported objects only readable words go into a copy. Check the original before relying on an equation converted to text. Open comments go along when you choose so in the export dialog. The revision history never does. Review the visible text before sending. Returned Word files are compared as text, their new comments are added, and other pictures in them are pointed out, not taken in. Changes to formatting, footnotes, tables and page setup are listed, not taken in. If DocGit matched a wrong passage, choose **Not the same passage?**. For a returned column table keep the headings and row numbers intact and edit just one wording cell per row. The [format notes](DEVELOPMENT.md#word-documents) describe other simplifications. References and links inside the text keep working in those passages while the place they lead to is still there.

## Sharing and maintenance

Check HTML reports before sharing. They can include deleted text. A Git archive includes reachable history, original files and public discussions. Unzip it and run `git -C project.git fsck --strict` to check the repository. Treat the whole archive as confidential.

**Join another copy…**, in the project menu, brings the branches of another copy of the same project beside yours, with their uncommitted text. The sheet lists what will be added first. Nothing is merged, and one Undo takes it all away. A copy made before a text was masked is refused, because it would bring that text back.

**Project maintenance** can clean up unused objects after at least 90 days. Exact masking lists matches in committed history and working copies, including text across formatting within a paragraph. Review the files and commit IDs before confirming. This is irreversible. If the project contains original files, you must explicitly agree to remove **all embedded originals**, even unrelated ones. Pictures and unused objects that would keep the text are named and removed with it. A whole passage can be removed with every wording it ever had. Private notes, exported files and old backups remain. Check the result before sharing.

## Visit counts

The web demo uses [Vercel Web Analytics](https://vercel.com/docs/analytics/privacy-policy) to count visits. It receives the page address, the site you came from, your approximate location, and your type of device, system and browser. It sets no cookies. DocGit gives it no text, file name, comment or project information. The desktop apps do not include it.

## Browser storage and recovery

Use a recent Chromium browser in a regular window. WebAssembly, Web Locks and origin-private file storage are required. Firefox and WebKit have separate [compatibility checks](https://github.com/kilianvivien/DocGit/actions/workflows/checks.yml). A WebKit run does not establish support for Safari on Apple devices. Use one editing tab at a time.

The web app checks the same site for a new build on startup, every five minutes while visible and when you return to the tab. Choose **Reload** or **Later**. Turn checks off under **Settings → Updates**. The check sends no project information. Finish any drafts in the side pane before reloading. Private notes live in this browser profile and stay out of project backups.

DocGit requests persistent storage. Check **Settings → Storage** for the browser’s response. It also lists each project with its size. Unfold one to open it, download it, clean it up or delete it. Downloading or deleting another project leaves the open one as it is. Clearing site data or losing a profile can remove all local projects. A commit records a version inside the project. **Download backup**, beside it, saves a separate file. Keep a copy elsewhere and test **Open project** before clearing storage. DocGit does not encrypt these files. Use disk encryption and protect downloaded copies. Word exports cannot restore project history.

# DocGit sur le web

[Ouvrir DocGit](https://docgit-demo.vercel.app) · [English](#docgit-on-the-web)

**Utilisez uniquement des textes fictifs ou publics.** DocGit traite les fichiers dans le navigateur. L’hébergeur fournit l’application. Il compte aussi les visites, [sans vos documents](#mesure-daudience). Les projets sont propres au profil du navigateur et à l’adresse du site. Les personnes qui utilisent le même compte sur votre ordinateur peuvent y accéder.

## Essayer un projet

Choisissez **Accord sur la rivière Marel** pour poursuivre la négociation. Dans **Comparer → Tableau**, comparez les délais de 45 et 60 jours au délai initial de 30 jours, et reprenez l’un d’eux dans le texte final. Pour suivre la négociation elle-même, proposez un délai dans **Points**, enregistrez l’accord et clôturez la séance en laissant la périodicité du réexamen ouverte. Rouvrez ensuite le projet dans le volet latéral.

Choisissez **Plan climat régional** pour assembler des contributions. Ouvrez le volet de droite. Dans **Points**, sélectionnez Mobilité et Logement dans l’ordre souhaité. Proposez puis approuvez les deux passages ensemble. Examinez séparément la contribution de Nature. Dépliez chaque décision pour retrouver ses sources.

**⋯ → Réinitialiser l’exemple** ouvre une copie neuve. La version précédente reste dans Mes projets. Seuls les exemples intégrés peuvent être réinitialisés. Un projet téléchargé se rouvre comme un projet indépendant. L’exemple prend la langue de l’interface à sa création. Changer de langue préserve les textes existants et leur historique.

## Comparer dans un tableau

**Comparer → Tableau** a une ligne par paragraphe et une colonne par version. La première colonne est la source et la dernière le texte final.

- **Choisir les versions.** **+ Colonne** ajoute une branche, un commit antérieur ou un fichier. Vous pouvez aussi déposer des fichiers sur le tableau ou y glisser une branche depuis le volet latéral. **Pistes → Ajouter au tableau** le fait depuis l’historique. Un fichier reçoit sa propre branche.
- **Les disposer.** Glissez le nom d’une colonne, ou appuyez sur Alt avec une flèche. Choisissez ce nom pour afficher une autre version, la renommer, la comparer à la colonne précédente ou la retirer.
- **Choisir les lignes.** **Paragraphes** ou **Articles**, et toutes les lignes, seulement les différences ou ce qui reste à régler. Si un passage est sur la mauvaise ligne, glissez-le sur la bonne.
- **Composer le texte final.** Choisissez la lettre d’une version dans la dernière colonne, glissez-y un passage ou rédigez. **Valider le texte final** l’enregistre sur une nouvelle branche ou sur celle d’où il part. Les autres versions ne changent pas.
- **Le partager.** Le bouton d’export donne une copie Word ou PDF en paysage de ce qui est à l’écran. Elle contient les noms, statuts et notes affichés. Vérifiez-les avant de la partager.

Le choix entre les couleurs et le gras italique des documents de l’UE est dans **Réglages → Documents**.

Limites : huit colonnes au plus. Un passage déplacé par une version reste, dans le texte final, à sa place dans la version de départ. Une copie du tableau qui revient modifiée est importée comme un document ordinaire.

## Examiner un historique

Ouvrez **Pistes → Explorer…**. Recherchez un passage dans une branche, y compris les versions qui y ont été fusionnées, ou dans toutes les branches et étiquettes. Les résultats regroupent les passages identiques et indiquent leur première et leur dernière apparition dans Pistes. **Revenir à la sélection** rétablit la comparaison précédente. La recherche parcourt les paragraphes, cellules et notes de bas de page des commits sur cet appareil, sans conserver d’index.

Choisissez **Suivre une clause** et épinglez un passage dans une version antérieure à la modification. Choisissez la branche à suivre. Le suivi remonte le premier parent des fusions et indique les changements de texte et de position. Si le passage disparaît ou semble scindé, choisissez sa suite ou arrêtez le suivi. Ce choix reste limité à la consultation en cours.

Choisissez **Compte rendu de séance** pour relire l’état initial de chaque point et les décisions prises jusqu’à la version finale. Les versions de départ remontent le premier parent de la version finale. Par défaut, le compte rendu commence à la clôture précédente ou à la première version. Le fichier texte reprend l’aperçu avec les motifs, conditions, noms et formulations antérieures. Relisez-le avant de le partager. Les notes privées et brouillons non validés en sont exclus.

**Vérifier les chiffres** apparaît dans les filtres de comparaison lorsqu’un nombre change. Le filtre reconnaît les montants, dates, pourcentages et unités courantes. Vérifiez la graphie en contexte, notamment si une virgule peut séparer des milliers ou des décimales.

Pour les copies de commits au format Word, Writer, PDF, Markdown ou texte, vérifiez la version, les commentaires et les suggestions ouvertes dans la fenêtre d’export. **Exporter avec omissions** accepte les pertes indiquées pour cette copie. Chaque format conserve localement son réglage de nom de fichier. L’inclusion des commentaires vaut pour la copie en cours uniquement. Pour une copie Word, **Prendre celle d’un fichier Word…** reprend les styles, les marges, les en-têtes et les pieds de page d’un autre fichier, mais pas son texte. Ce fichier n’est pas conservé.

**Préparer une réunion.** **Session** groupe les points par sujet. Déplacez-les avec les flèches et renommez un sujet dans son titre. Les points en attente figurent sous **Reporté à une prochaine séance** avec leur raison. L’ordre reste sur cet appareil. Dans **Modifications**, les positions identiques partagent une entrée avec tous les noms et leur nombre.

**Reprendre une relecture.** Dans **Pistes → Modifications**, marquez chaque modification comme relue. DocGit retient sur cet appareil où vous vous êtes arrêté et vos filtres. Un passage modifié ensuite est à relire.

**Un agent avec votre propre clé d’API.** L’onglet **Agent** fonctionne avec un service qui accepte les appels des pages web et suit l’API d’OpenAI. Ce que l’agent lit est transmis à ce service. Albert API, Mistral Vibe, Codex, Antigravity et Claude Code ne fonctionnent que dans les applications de bureau, et le volet l’indique. Voir [le mode agent](AGENT_MODE.md#a-service-with-an-api-key) (en anglais).

**Contexte du projet.** Faites un clic droit sur un projet, ou ouvrez son menu ⋯, et choisissez **Contexte du projet…**. Ajoutez des règles, des rapports ou des notes à consulter à côté du texte. Ils deviennent du Markdown dans le projet, avec la liste de ce que la conversion a omis. Ils ne font jamais partie du texte ni de ses exports, mais ils sont dans chaque copie du projet que vous téléchargez. Voir le [contexte du projet](PROJECT_CONTEXT.md), en anglais.

## Formats et limites

| Fichier                     | Fonctions                                                                                                                                                     | Limites                                                                                                                                                                 |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Writer `.odt`               | Tout ce qui est indiqué pour Word, sauf le tableau paysage                                                                                                    | Mêmes limites de taille que Word. Une couleur de surlignage absente de DocGit devient la plus proche                                                                    |
| Word `.docx`                | Créer un projet, importer une copie renvoyée, exporter une copie propre ou avec crochets, les modifications suivies depuis une version, ou un tableau paysage | 20 Mio par fichier, 32 Mio par partie décompressée, 10 000 entrées, 2 Mio de texte                                                                                      |
| Markdown `.md`, `.markdown` | Créer un projet, importer une contribution, exporter une copie propre ou avec crochets                                                                        | UTF-8, jusqu’à 2 Mio. Le code devient du texte. Le HTML brut est omis et les descriptions d’images deviennent du texte. L’export indique ce que la copie laisse de côté |
| Texte `.txt`                | Comme Markdown                                                                                                                                                | UTF-8, jusqu’à 2 Mio. Seulement les mots et les paragraphes                                                                                                             |
| DocGit `.docgit`            | Télécharger et rouvrir le projet avec l’historique, les originaux et les modifications en cours                                                               | Selon la mémoire et le stockage disponibles. Traitez le fichier entier comme confidentiel                                                                               |

**D’autres fichiers** peuvent créer un projet ou revenir comme contribution : `.doc`, `.rtf`, `.pdf`, `.epub`, PowerPoint, Excel, `.ods`, `.odp`, `.csv` et `.tsv`. Leurs mots, titres, listes, tableaux, gras et italiques deviennent modifiables. Les images, la mise en page, les en-têtes et les commentaires sont omis, et le suivi des modifications n’est pas reconnu : des mots supprimés et ajoutés peuvent se suivre. L’import le signale d’abord et conserve le fichier d’origine. L’export se fait en Word, Writer, PDF, Markdown ou texte. Le lecteur est téléchargé depuis le même site au premier besoin, environ 4 Mo. Le fichier est lu dans votre navigateur.

Un Mio vaut 1 048 576 octets. Les documents protégés par mot de passe et les PDF numérisés ne sont pas pris en charge. Les nouvelles copies Word gardent les styles, les numéros, les polices, les espacements, le format, les marges, l’en-tête, le pied de page et les images, y compris dans les tableaux, les en-têtes et les pieds de page. Si le projet a commencé par un fichier Word, les passages que personne n’a modifiés reviennent tels quels, et la fenêtre d’export en donne le nombre. Les dessins, zones de texte, équations et renvois automatiques ne reviennent pas. Les commentaires ouverts sont joints si vous le choisissez à l’export. L’historique des révisions est toujours omis. Vérifiez le texte avant l’envoi. Le texte des copies renvoyées est comparé et leurs nouveaux commentaires sont ajoutés. Leurs autres images sont signalées, mais pas reprises. Les changements de mise en forme, de notes, de tableaux et de mise en page sont listés, mais pas repris. Si DocGit a associé un mauvais passage, choisissez **Pas le même passage ?**. Dans un tableau de retour, conservez les en-têtes et les numéros de ligne. Modifiez une seule cellule de texte par ligne. Dans ces passages, les renvois et les liens internes continuent de fonctionner tant que leur destination est là.

## Partage et entretien

Vérifiez les rapports HTML avant de les partager. Ils peuvent contenir du texte supprimé. L’archive Git contient l’historique accessible, les originaux et les discussions publiques. Après décompression, lancez `git -C project.git fsck --strict` pour vérifier le dépôt. Traitez toute l’archive comme confidentielle.

**Réunir avec une autre copie…**, dans le menu du projet, ajoute les branches d’une autre copie du même projet à côté des vôtres, avec leur texte non validé. La fenêtre liste d’abord ce qui sera ajouté. Rien n’est fusionné, et une seule annulation retire le tout. Une copie antérieure au masquage d’un texte est refusée, car elle le ferait revenir.

**Entretien du projet** permet de supprimer les objets inutilisés après au moins 90 jours. Le masquage liste les occurrences exactes dans l’historique et les copies de travail, même si le style change dans un paragraphe. Vérifiez les fichiers et les identifiants de commit avant de confirmer. Cette opération est irréversible. Si le projet contient des originaux, vous devez accepter explicitement de supprimer **tous les originaux intégrés**, même ceux qui ne contiennent pas le texte. Les images et les objets inutilisés qui garderaient le texte sont nommés et supprimés avec lui. Un passage entier peut être supprimé avec toutes ses rédactions. Les notes privées, les fichiers exportés et les anciennes sauvegardes restent intacts. Vérifiez le résultat avant tout partage.

## Mesure d’audience

La démo web compte les visites avec [Vercel Web Analytics](https://vercel.com/docs/analytics/privacy-policy). Ce service reçoit l’adresse de la page, le site d’où vous venez, votre localisation approximative, ainsi que votre type d’appareil, de système et de navigateur. Il ne dépose aucun cookie. DocGit ne lui transmet ni texte, ni nom de fichier, ni commentaire, ni information sur vos projets. Les applications de bureau ne l’incluent pas.

## Stockage et récupération

Utilisez un navigateur Chromium récent en navigation normale. WebAssembly, Web Locks et le stockage privé du site sont nécessaires. Firefox et WebKit ont leurs propres [tests de compatibilité](https://github.com/kilianvivien/DocGit/actions/workflows/checks.yml). Les essais WebKit ne suffisent pas à confirmer la compatibilité avec Safari sur les appareils Apple. Travaillez dans un seul onglet à la fois.

L’application vérifie sur le même site si une version est disponible au démarrage, toutes les cinq minutes quand la page est visible et au retour sur l’onglet. Choisissez **Recharger** ou **Plus tard**. **Réglages → Mises à jour** permet de désactiver la vérification. Elle ne transmet aucune information du projet. Terminez les brouillons du volet avant de recharger. Les notes privées restent dans ce profil de navigateur et sont exclues des copies du projet.

DocGit demande un stockage persistant. Vérifiez la réponse dans **Réglages**, en bas du volet latéral. Effacer les données du site ou perdre le profil peut supprimer tous les projets locaux. Un commit enregistre une version dans le projet. À côté, **Télécharger une copie** crée un fichier distinct. Conservez une copie ailleurs et testez **Ouvrir un projet** avant d’effacer les données. DocGit ne chiffre pas ces fichiers. Activez le chiffrement du disque et protégez les copies téléchargées. Un export Word ne permet pas de restaurer l’historique.
