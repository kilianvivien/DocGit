/** The tutorial, one page for each thing to do. The names in ** are those on the screen. */
export type Lesson = {
  id: string;
  title: string;
  about: string;
  steps: string[];
  /** Something to know, or the keys that do the same. */
  tip?: string;
};

const en: Lesson[] = [
  {
    id: "write",
    title: "Write",
    about:
      "Type on the page, as in any word processor. Everything is saved as you go.",
    steps: [
      "Start with **Write a new text**, or bring a Word file with **Start from a document**.",
      "Choose a style, such as **Heading 1**, in the tools above the page.",
      "For the page alone, open the ⋯ menu and choose **Focus mode**.",
    ],
    tip: "The tools come back in focus mode when you move the mouse or select words.",
  },
  {
    id: "commit",
    title: "Keep a version",
    about:
      "A commit gives the text of this moment a name, and keeps it for good.",
    steps: [
      "Press **Commit** when a step is done.",
      "Check the message that DocGit proposes, or write your own.",
      "Go on writing. The bar beside a paragraph shows what changed since.",
    ],
    tip: "Commit often. A version takes almost no room, and you can always come back to it.",
  },
  {
    id: "branch",
    title: "Try another wording",
    about:
      "A branch is a separate line of work. The other one stays as it was.",
    steps: [
      "Open the ⋯ menu and choose **New branch**.",
      "Name it after a person or an idea, such as “Council”.",
      "Write and commit there. Click a branch in the sidebar to change to it.",
    ],
    tip: "Give each contributor a branch, and nobody overwrites anybody.",
  },
  {
    id: "receive",
    title: "Bring a copy back",
    about:
      "Send a Word or Writer copy. When it returns, DocGit finds what changed in it.",
    steps: [
      "Choose **Export Word copy…** in the ⋯ menu and send the file.",
      "When it comes back, drop it on the window or press **Import documents**.",
      "Look at the changes, then commit them on a branch.",
    ],
    tip: "The file you received is kept as it was, inside the project.",
  },
  {
    id: "compare",
    title: "Compare versions",
    about: "Each version has a column. What differs stands out.",
    steps: [
      "Open **Compare**, then **Table**.",
      "Press **Add a column** and choose a branch, a commit or a file.",
      "Drag the names of the columns into the order you want.",
    ],
    tip: "**Differences** hides the rows where every version says the same.",
  },
  {
    id: "settle",
    title: "Make the final text",
    about:
      "The last column is the final text. It changes only where you decide.",
    steps: [
      "Press the arrow of a passage to use it in the final text, or drag it there.",
      "Click in the last column to write a wording of your own.",
      "Press **Commit final text**, on a new branch or on the one it starts from.",
    ],
    tip: "The arrows above the table undo your choices one by one.",
  },
  {
    id: "comment",
    title: "Comment and propose",
    about:
      "Discuss a few words, or propose others. The text waits until someone accepts.",
    steps: [
      "Select words and press **Comment**.",
      "Right-click them and choose **Suggest new wording…** to propose other words.",
      "Answer, accept or close the discussion in the pane beside the text.",
    ],
    tip: "Comments come from Word and go back to it, if you want them in the copy.",
  },
  {
    id: "decide",
    title: "Follow a negotiation",
    about:
      "Points lists the passages where the parties disagree, and records each decision.",
    steps: [
      "Open the pane beside the text and choose **Points**.",
      "Use **Take in positions** to bring in what each party asks for.",
      "Record the decision, then show the wording with **Show this to the room**.",
    ],
    tip: "For two versions of a text, the table is enough. Points is for longer talks.",
  },
  {
    id: "history",
    title: "Find an earlier version",
    about: "Tracks draws every version and every branch. Nothing is lost.",
    steps: [
      "Open **Tracks** and choose a version to see what changed in it.",
      "Open it to read the whole text as it was.",
      "**Restore** brings it back as a new version. The later ones stay.",
    ],
    tip: "**Explore…** searches earlier wordings, and follows a clause through time.",
  },
  {
    id: "context",
    title: "Keep your sources near",
    about:
      "Rules, reports and notes can stay beside a project, without entering the text.",
    steps: [
      "Right-click the project and choose **Project context…**.",
      "Drop Word, PDF or other files. They become text that you can search.",
      "Add a short summary to each, so that you and the agent find it fast.",
    ],
    tip: "Everyone who receives the project file also receives these documents.",
  },
  {
    id: "share",
    title: "Share the result",
    about: "Send a clean copy, a comparison or the whole project.",
    steps: [
      "In the ⋯ menu, open **Export** and choose Word, Writer, PDF or text.",
      "For the table, press the export button above it.",
      "Read what the copy leaves out before you save it.",
    ],
    tip: "The .docgit file holds the whole history. Send it only to people who may read all of it.",
  },
];
const fr: Lesson[] = [
  {
    id: "write",
    title: "Rédiger",
    about:
      "Écrivez sur la page, comme dans un traitement de texte. Tout s’enregistre au fil de la saisie.",
    steps: [
      "Commencez par **Écrire un nouveau texte**, ou apportez un fichier Word avec **Partir d’un document**.",
      "Choisissez un style, comme **Titre 1**, dans les outils au-dessus de la page.",
      "Pour n’avoir que la page, ouvrez le menu ⋯ et choisissez **Mode concentration**.",
    ],
    tip: "En mode concentration, les outils reviennent quand vous bougez la souris ou sélectionnez des mots.",
  },
  {
    id: "commit",
    title: "Garder une version",
    about:
      "Valider donne un nom au texte tel qu’il est, et le garde pour de bon.",
    steps: [
      "Appuyez sur **Valider** quand une étape est terminée.",
      "Relisez le message que DocGit propose, ou écrivez le vôtre.",
      "Continuez à écrire. Le trait à côté d’un paragraphe signale ce qui a changé depuis.",
    ],
    tip: "Validez souvent. Une version ne prend presque pas de place, et vous pourrez toujours y revenir.",
  },
  {
    id: "branch",
    title: "Essayer une autre rédaction",
    about:
      "Une branche est une piste de travail à part. L’autre reste comme elle était.",
    steps: [
      "Ouvrez le menu ⋯ et choisissez **Nouvelle branche**.",
      "Donnez-lui le nom d’une personne ou d’une idée, par exemple « Conseil ».",
      "Écrivez et validez-y. Cliquez sur une branche dans le volet latéral pour en changer.",
    ],
    tip: "Donnez une branche à chaque contributeur, et personne n’écrase le travail des autres.",
  },
  {
    id: "receive",
    title: "Recevoir une copie",
    about:
      "Envoyez une copie Word ou Writer. À son retour, DocGit trouve ce qui a changé.",
    steps: [
      "Choisissez **Exporter une copie Word…** dans le menu ⋯ et envoyez le fichier.",
      "Quand il revient, déposez-le sur la fenêtre ou utilisez **Importer des documents**.",
      "Regardez les modifications, puis validez-les sur une branche.",
    ],
    tip: "Le fichier reçu est conservé tel quel dans le projet.",
  },
  {
    id: "compare",
    title: "Comparer des versions",
    about: "Chaque version a sa colonne. Ce qui diffère ressort.",
    steps: [
      "Ouvrez **Comparer**, puis **Tableau**.",
      "Appuyez sur **Ajouter une colonne** et choisissez une branche, un commit ou un fichier.",
      "Glissez les noms des colonnes dans l’ordre voulu.",
    ],
    tip: "**Différences** masque les lignes où toutes les versions disent la même chose.",
  },
  {
    id: "settle",
    title: "Composer le texte final",
    about:
      "La dernière colonne est le texte final. Il ne change que là où vous décidez.",
    steps: [
      "Appuyez sur la flèche d’un passage pour le reprendre dans le texte final, ou glissez-le.",
      "Cliquez dans la dernière colonne pour rédiger votre propre formulation.",
      "Appuyez sur **Valider le texte final**, sur une nouvelle branche ou sur celle d’où il part.",
    ],
    tip: "Les flèches au-dessus du tableau annulent vos choix un par un.",
  },
  {
    id: "comment",
    title: "Commenter et proposer",
    about:
      "Discutez quelques mots, ou proposez-en d’autres. Le texte attend que quelqu’un accepte.",
    steps: [
      "Sélectionnez des mots, puis **Commenter**.",
      "Faites un clic droit et choisissez **Proposer une rédaction…** pour suggérer d’autres mots.",
      "Répondez, acceptez ou fermez la discussion dans le volet à côté du texte.",
    ],
    tip: "Les commentaires viennent de Word et y retournent, si vous les joignez à la copie.",
  },
  {
    id: "decide",
    title: "Suivre une négociation",
    about:
      "Points liste les passages où les parties divergent, et consigne chaque décision.",
    steps: [
      "Ouvrez le volet à côté du texte et choisissez **Points**.",
      "Utilisez **Intégrer les positions** pour ajouter ce que demande chaque partie.",
      "Consignez la décision, puis montrez la formulation avec **Projeter en salle**.",
    ],
    tip: "Pour deux versions d’un texte, le tableau suffit. Points sert aux discussions plus longues.",
  },
  {
    id: "history",
    title: "Retrouver une version",
    about:
      "Pistes dessine toutes les versions et toutes les branches. Rien n’est perdu.",
    steps: [
      "Ouvrez **Pistes** et choisissez une version pour voir ce qui y a changé.",
      "Ouvrez-la pour relire tout le texte tel qu’il était.",
      "**Restaurer** la ramène comme nouvelle version. Les suivantes restent.",
    ],
    tip: "**Explorer…** retrouve d’anciennes formulations et suit une clause dans le temps.",
  },
  {
    id: "context",
    title: "Garder ses sources",
    about:
      "Règles, rapports et notes restent à côté du projet, sans entrer dans le texte.",
    steps: [
      "Faites un clic droit sur le projet et choisissez **Contexte du projet…**.",
      "Déposez des fichiers Word, PDF ou autres. Ils deviennent du texte où chercher.",
      "Ajoutez un court résumé à chacun, pour que vous et l’agent le retrouviez vite.",
    ],
    tip: "Toute personne qui reçoit le fichier du projet reçoit aussi ces documents.",
  },
  {
    id: "share",
    title: "Diffuser le résultat",
    about: "Envoyez une copie propre, une comparaison ou tout le projet.",
    steps: [
      "Dans le menu ⋯, ouvrez **Exporter** et choisissez Word, Writer, PDF ou texte.",
      "Pour le tableau, utilisez le bouton d’export au-dessus de lui.",
      "Lisez ce que la copie laisse de côté avant de l’enregistrer.",
    ],
    tip: "Le fichier .docgit contient tout l’historique. Envoyez-le seulement à qui peut tout lire.",
  },
];
export const lessons = (french: boolean) => (french ? fr : en);
