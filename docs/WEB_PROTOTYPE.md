# DocGit on the web

[Open DocGit](https://docgit-demo.vercel.app) · [Français](#docgit-sur-le-web) · [Run locally](DEVELOPMENT.md)

**Use only fictional or public texts.** DocGit processes your files in the browser. The hosting service delivers the app. Each browser profile and site address has its own projects. A shared computer account can expose your projects to other people.

## Try a project

Choose **River Marel agreement** to continue a negotiation. In **Compare → Table**, compare 45 and 60 days with the initial 30. Propose a deadline, record agreement and close the session with the review period still open. Reopen the project from the sidebar.

Choose **Regional climate plan** to combine contributions. Open the pane on the right. In **Points**, select Transport and Housing in the order you want. Propose and approve both together. Review Nature’s contribution separately. Expand each decision to see its sources.

Use **⋯ → Reset sample** to open a fresh copy. The previous version stays in My projects so you can recover your changes. Reset applies only to built-in samples. Downloaded projects reopen as independent projects. The sample text follows the interface language at creation. Changing language keeps existing text and history intact.

## Supported files and limits

| File | What works | Limits |
|---|---|---|
| Word `.docx` | Start a project, import a return, export a clean or bracketed copy, tracked changes since a version, or a landscape table | 20 MiB per file, 32 MiB per unpacked part, 10,000 package entries, 2 MiB of text |
| Markdown `.md`, `.markdown` | Start a project or import a contribution | UTF-8, up to 2 MiB. Code becomes text. Raw HTML is omitted and image descriptions become text |
| DocGit `.docgit` | Download and reopen the project with history, originals and working edits | Limited by available memory and browser storage. Treat the whole file as private |

One MiB is 1,048,576 bytes. Password-protected Word documents, legacy `.doc`, ODT and PDF are unsupported. New Word copies keep the styles, numbers, fonts, spacing and page setup, and pictures. Open comments go along when you choose so in the export dialog. The revision history never does. Review the visible text before sending. Returned Word files are compared as text, their new comments are added, and other pictures in them are pointed out, not taken in. For a returned column table keep the headings and row numbers intact and edit just one wording cell per row. The [format notes](DEVELOPMENT.md#word-documents) describe other simplifications.

## Browser storage and recovery

Use a recent Chromium browser in a regular window. WebAssembly, Web Locks and origin-private file storage are required. Firefox and WebKit have separate [compatibility checks](https://github.com/kilianvivien/DocGit/actions/workflows/checks.yml). A WebKit run does not establish support for Safari on Apple devices. Use one editing tab at a time.

DocGit requests persistent storage. Check **Settings**, at the bottom of the sidebar, for the browser’s response. Clearing site data or losing a profile can remove all local projects. A commit records a version inside the project. **Download backup**, beside it, saves a separate file. Keep a copy elsewhere and test **Open project** before clearing storage. DocGit does not encrypt these files. Use disk encryption and protect downloaded copies. Word exports cannot restore project history.

# DocGit sur le web

[Ouvrir DocGit](https://docgit-demo.vercel.app) · [English](#docgit-on-the-web)

**Utilisez uniquement des textes fictifs ou publics.** DocGit traite les fichiers dans le navigateur. L’hébergeur fournit l’application. Les projets sont propres au profil du navigateur et à l’adresse du site. Les personnes qui utilisent le même compte sur votre ordinateur peuvent y accéder.

## Essayer un projet

Choisissez **Accord sur la rivière Marel** pour poursuivre la négociation. Dans **Comparer → Colonnes**, comparez les délais de 45 et 60 jours au délai initial de 30 jours. Proposez un délai, enregistrez l’accord et clôturez la séance en laissant la périodicité du réexamen ouverte. Rouvrez ensuite le projet dans le volet latéral.

Choisissez **Plan climat régional** pour assembler des contributions. Ouvrez le volet de droite. Dans **Points**, sélectionnez Mobilité et Logement dans l’ordre souhaité. Proposez puis approuvez les deux passages ensemble. Examinez séparément la contribution de Nature. Dépliez chaque décision pour retrouver ses sources.

**⋯ → Réinitialiser l’exemple** ouvre une copie neuve. La version précédente reste dans Mes projets. Seuls les exemples intégrés peuvent être réinitialisés. Un projet téléchargé se rouvre comme un projet indépendant. L’exemple prend la langue de l’interface à sa création. Changer de langue préserve les textes existants et leur historique.

## Formats et limites

| Fichier | Fonctions | Limites |
|---|---|---|
| Word `.docx` | Créer un projet, importer une copie renvoyée, exporter une copie propre ou avec crochets, les modifications suivies depuis une version, ou un tableau paysage | 20 Mio par fichier, 32 Mio par partie décompressée, 10 000 entrées, 2 Mio de texte |
| Markdown `.md`, `.markdown` | Créer un projet ou importer une contribution | UTF-8, jusqu’à 2 Mio. Le code devient du texte. Le HTML brut est omis et les descriptions d’images deviennent du texte |
| DocGit `.docgit` | Télécharger et rouvrir le projet avec l’historique, les originaux et les modifications en cours | Selon la mémoire et le stockage disponibles. Traitez le fichier entier comme confidentiel |

Un Mio vaut 1 048 576 octets. Les documents Word protégés par mot de passe, les anciens fichiers `.doc`, ODT et PDF ne sont pas pris en charge. Les nouvelles copies Word gardent les styles, les numéros, les polices, les espacements, le format, les marges, l’en-tête, le pied de page et les images. Les commentaires ouverts sont joints si vous le choisissez à l’export. L’historique des révisions est toujours omis. Vérifiez le texte avant l’envoi. Le texte des copies renvoyées est comparé et leurs nouveaux commentaires sont ajoutés. Leurs autres images sont signalées, mais pas reprises. Dans un tableau de retour, conservez les en-têtes et les numéros de ligne. Modifiez une seule cellule de texte par ligne.

## Stockage et récupération

Utilisez un navigateur Chromium récent en navigation normale. WebAssembly, Web Locks et le stockage privé du site sont nécessaires. Firefox et WebKit ont leurs propres [tests de compatibilité](https://github.com/kilianvivien/DocGit/actions/workflows/checks.yml). Les essais WebKit ne suffisent pas à confirmer la compatibilité avec Safari sur les appareils Apple. Travaillez dans un seul onglet à la fois.

DocGit demande un stockage persistant. Vérifiez la réponse dans **Réglages**, en bas du volet latéral. Effacer les données du site ou perdre le profil peut supprimer tous les projets locaux. Un commit enregistre une version dans le projet. À côté, **Télécharger une copie** crée un fichier distinct. Conservez une copie ailleurs et testez **Ouvrir un projet** avant d’effacer les données. DocGit ne chiffre pas ces fichiers. Activez le chiffrement du disque et protégez les copies téléchargées. Un export Word ne permet pas de restaurer l’historique.
