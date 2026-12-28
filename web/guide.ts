import { Clip } from "./clip.js";
import { still } from "./motion.js";
import { guideWords, native } from "./native.js";

const en = {
  warning: "Web prototype · Use only fictional or public texts.",
  storage:
    "Projects stay in this browser. Clearing site data removes them. Download a copy before leaving.",
  samples: "Try a sample",
  river: "River Marel agreement",
  riverTask: "Compare two mandates and settle the reporting deadline.",
  plan: "Regional climate plan",
  planTask: "Combine three departments’ proposals in the order you choose.",
  reset: "Reset sample",
  fresh:
    "A fresh sample will open. Your current version will stay in My projects.",
  help: "Guide",
  intro: "Commit saves a named version. Tracks shows them all.",
  sampleTip:
    "Open Compare → Table: each version has a column, and the last one is the final text.",
  dismiss: "Got it",
  backup: "Download backup",
  words: "Glossary",
  lessons: [
    [
      "versions",
      "Write, then commit",
      "What you type is saved as you go. Commit gives it a name and keeps it for good. Tracks shows every version.",
    ],
    [
      "branch",
      "Try another wording on a branch",
      "A branch is a separate line of work. The other one stays as it was.",
    ],
    [
      "compare",
      "Put versions side by side",
      "In Compare → Table, each version has a column. Add a branch, an earlier commit or a file, and drag the columns into place.",
    ],
    [
      "settle",
      "Make the final text",
      "The last column is the final text. Take a passage from any version or write your own, then commit it.",
    ],
    [
      "comment",
      "Comment or propose",
      "Select words, then use Comment. A proposal changes nothing until it is accepted.",
    ],
    [
      "word",
      "Exchange with Word or Writer",
      "Export a copy, then import what comes back. DocGit finds what changed in it.",
    ],
  ],
  glossary: [
    [
      "Working copy",
      "The text you are editing. DocGit saves it locally as you type. Commit it to add a version to history.",
    ],
    [
      "Branch",
      "A separate line of work for one contributor or idea. The initial branch is called main.",
    ],
    [
      "Commit",
      "A saved version with an author and a message. DocGit proposes the message from the changes, and you can write your own. Tracks keeps earlier versions, and lists what changed by kind, by person or with comments only. Choose Check figures to narrow the list. Explore… searches earlier wording, follows a clause or prepares session minutes.",
    ],
    [
      "Tag",
      "A name for one fixed commit, such as the version you sent for review.",
    ],
    [
      "Comment and suggestion",
      "Select words, then use Comment. A suggestion proposes other words and leaves the text as it is until someone accepts it. When its words are gone, it needs a new place. Discussions belong to the branch and are committed with it.",
    ],
    [
      "Source and position",
      "A source is a contributor. A position is what they asked for. Silence does not mean agreement.",
    ],
    [
      "Comparison table",
      "Compare → Table has a row for each paragraph or each article, and a column for each version: a branch, a commit or a file. The first column is the source. Choose the name of a column to show another version, rename it or compare it with the one before. Drag the names to change the order, or press Alt with an arrow key. A passage that lines up badly can be dragged to another row. The arrangement stays with the project.",
    ],
    [
      "Final text",
      "The last column of the table. It starts from a version that you choose, and changes only where you take a passage or write. Commit final text saves it on a new branch or on the one it starts from. The status and note of each row are for your own work, and go into the exported table while they are shown.",
    ],
    [
      "Point",
      "A passage where branches disagree, with a decision that is recorded: proposed, parked, agreed or approved. Points, Changes and Session follow a negotiation. The table needs none of them.",
    ],
    [
      "Take in",
      "Bring a source’s positions into Points for review. This leaves decisions unchanged.",
    ],
    [
      "Merge",
      "Combine working branches. Independent edits apply together. Competing edits stay open for a decision.",
    ],
    [
      "Restore, undo and redo",
      "Restore adds an old version as a new commit. The project arrows undo or redo recent actions. Undoing a commit keeps your text on the page.",
    ],
    [
      "Undo anything",
      "Ctrl or ⌘ + Z goes back through your typing, comments, page setup and project actions of this session, in the order you did them. The arrows beside DocGit go further back. The comparison table has arrows of its own, for choices that are not committed yet. Only the permanent masking of a text cannot be undone.",
    ],
    [
      "Project context",
      "Right-click a project, or open its menu ⋯, and choose Project context. Add rules, reports or notes there: Word, PDF, Writer, slides, tables, Markdown or text. DocGit keeps them as Markdown in the project file and says what the conversion left out. They are never part of the text, its versions or its exports, but everyone who gets the project gets them. Search finds words, also without accents. An index gives each document a summary. The agent can write it, and so can Apple’s model on a Mac, where nothing leaves the Mac. Read a summary before you rely on it.",
    ],
    [
      "The agent (desktop app)",
      "Open the pane and choose Agent to work with Mistral Vibe, Codex or Antigravity, with your own account. It reads, edits, comments, compares, commits and merges. You choose whether it may only read, has to ask before each change, or may go ahead. The one that you use becomes your default: it starts when you open the pane, and its name there opens a menu with the others. What it reads goes to its maker. It is experimental, so commit first.",
    ],
    [
      "A deadline in two versions",
      "Commit “30 days” on main. Make a Council branch, replace 30 with 45 and commit. Open Compare → Table: the two stand side by side. Take the 45 days into the final text, then commit it on a new branch or on main. To record who agreed, and to show a wording to the room, take the positions into Points.",
    ],
    [
      "PDF, slides, sheets and older files",
      "Also .doc, .rtf, .epub, .pptx, .ppt, .xlsx, .xls, .ods, .odp and .csv. Their words, titles, lists and tables become editable, and the original is kept. Pictures, page setup, headers and comments are left out, and the import says so. A scanned PDF holds only pictures of words and cannot be read.",
    ],
    [
      "Writer (.odt)",
      "The same as Word, with the same limits: styles, tables, footnotes, pictures, comments and tracked changes. A highlight colour that DocGit does not have becomes the nearest one.",
    ],
    [
      "Word (.docx)",
      "Up to 20 MiB per file, 32 MiB per unpacked part and 2 MiB of text. Returned copies are compared as text, and their new comments are added. Export asks whether open comments go along. Drawings are omitted.",
    ],
    [
      "Markdown and text (.md, .txt)",
      "UTF-8 up to 2 MiB. Code becomes text. Raw HTML and images are omitted. Export says what the copy leaves out before you download it.",
    ],
    [
      "Project (.docgit)",
      "Download the entire history and originals. Use Open project to restore a separate copy. Available memory and browser storage limit project size. The project is not encrypted. Use device encryption and protect downloaded copies.",
    ],
    [
      "Sharing",
      "Export a clean or bracketed Word copy, or the comparison table as a landscape Word or PDF file. It has the columns and rows on screen, with their names, statuses and notes. Settings > Documents shows what is new in colours, or in bold italics as in EU documents. Check the preview before publishing to the room. For a fixed layout export a PDF. HTML reports can include deleted words. A Git export contains the history and originals.",
    ],
    [
      "Browser",
      "Use a recent Chromium browser in a regular window. Local file storage, WebAssembly and Web Locks must be available. Settings shows whether storage is persistent. If startup fails, check site permissions or close other DocGit tabs.",
    ],
  ],
};
const fr: typeof en = {
  warning: "Prototype web · Utilisez uniquement des textes fictifs ou publics.",
  storage:
    "Les projets restent dans ce navigateur. Effacer les données du site les supprime. Téléchargez une copie avant de quitter.",
  samples: "Essayer un exemple",
  river: "Accord sur la rivière Marel",
  riverTask: "Comparez deux mandats et fixez le délai de publication.",
  plan: "Plan climat régional",
  planTask:
    "Réunissez les propositions de trois services dans l’ordre de votre choix.",
  reset: "Réinitialiser l’exemple",
  fresh:
    "Un nouvel exemple s’ouvrira. Votre version actuelle restera dans Mes projets.",
  help: "Guide",
  intro: "Valider enregistre une version nommée. Pistes les montre toutes.",
  sampleTip:
    "Ouvrez Comparer → Tableau : chaque version a sa colonne, et la dernière est le texte final.",
  dismiss: "Compris",
  backup: "Télécharger une copie",
  words: "Glossaire",
  lessons: [
    [
      "versions",
      "Rédigez, puis validez",
      "Votre texte est enregistré au fil de la saisie. Valider lui donne un nom et le garde. Pistes montre toutes les versions.",
    ],
    [
      "branch",
      "Essayez une autre rédaction sur une branche",
      "Une branche est une piste de travail à part. L’autre reste comme elle était.",
    ],
    [
      "compare",
      "Mettez les versions côte à côte",
      "Dans Comparer → Tableau, chaque version a sa colonne. Ajoutez une branche, un commit antérieur ou un fichier, et glissez les colonnes à leur place.",
    ],
    [
      "settle",
      "Composez le texte final",
      "La dernière colonne est le texte final. Reprenez un passage de n’importe quelle version ou rédigez le vôtre, puis validez.",
    ],
    [
      "comment",
      "Commentez ou proposez",
      "Sélectionnez des mots, puis Commenter. Une proposition ne change rien tant qu’elle n’est pas acceptée.",
    ],
    [
      "word",
      "Échangez avec Word ou Writer",
      "Exportez une copie, puis importez celle qui revient. DocGit trouve ce qui a changé.",
    ],
  ],
  glossary: [
    [
      "Copie de travail",
      "Le texte en cours de rédaction. DocGit l’enregistre localement au fil de la saisie. Validez pour ajouter une version à l’historique.",
    ],
    [
      "Branche",
      "Une piste de travail indépendante pour chaque contribution ou idée. La branche initiale se nomme main.",
    ],
    [
      "Commit et validation",
      "Valider crée un commit, une version accompagnée d’un nom et d’un message. DocGit propose le message à partir des modifications, et vous pouvez écrire le vôtre. Pistes conserve les versions antérieures et liste les modifications par type, par personne ou seulement avec commentaires. Vérifier les chiffres affine la liste. Explorer… permet de retrouver une formulation, de suivre une clause ou de préparer un compte rendu de séance.",
    ],
    [
      "Étiquette",
      "Un nom qui désigne un commit précis, par exemple la version envoyée pour relecture.",
    ],
    [
      "Commentaire et proposition",
      "Sélectionnez des mots, puis Commenter. Une proposition suggère d’autres mots et laisse le texte intact jusqu’à ce que quelqu’un l’accepte. Si ses mots disparaissent, il faut la repositionner. Les discussions suivent la branche et se valident avec elle.",
    ],
    [
      "Source et position",
      "Une source est une personne ou une organisation qui contribue au texte. Sa position est ce qu’elle demande. Son silence ne vaut pas accord.",
    ],
    [
      "Tableau comparatif",
      "Comparer → Tableau a une ligne par paragraphe ou par article, et une colonne par version : une branche, un commit ou un fichier. La première colonne est la source. Choisissez le nom d’une colonne pour afficher une autre version, la renommer ou la comparer à la précédente. Glissez les noms pour changer l’ordre, ou appuyez sur Alt avec une flèche. Un passage mal aligné peut être glissé vers une autre ligne. La disposition reste dans le projet.",
    ],
    [
      "Texte final",
      "La dernière colonne du tableau. Il part d’une version de votre choix et ne change que là où vous reprenez un passage ou rédigez. Valider le texte final l’enregistre sur une nouvelle branche ou sur celle d’où il part. Le statut et la note de chaque ligne servent à votre travail, et figurent dans le tableau exporté tant qu’ils sont affichés.",
    ],
    [
      "Point",
      "Un passage où les branches divergent, avec une décision consignée : proposée, mise en attente, convenue ou approuvée. Points, Modifications et Session suivent une négociation. Le tableau n’en a pas besoin.",
    ],
    [
      "Intégrer",
      "Ajoutez les positions d’une source dans Points pour les examiner. Les décisions restent inchangées.",
    ],
    [
      "Fusionner",
      "Réunissez les branches de travail. Les modifications indépendantes s’appliquent ensemble. Les variantes concurrentes restent à trancher.",
    ],
    [
      "Restaurer, annuler et rétablir",
      "Restaurer ajoute une ancienne version sous forme de nouveau commit. Les flèches du projet annulent ou rétablissent les actions récentes. Annuler un commit conserve le texte sur la page.",
    ],
    [
      "Tout annuler",
      "Ctrl ou ⌘ + Z revient sur la saisie, les commentaires, la mise en page et les actions du projet de cette session, dans l’ordre où vous les avez faits. Les flèches à côté de DocGit remontent plus loin. Le tableau comparatif a ses propres flèches, pour les choix pas encore validés. Seul le masquage définitif d’un texte ne s’annule pas.",
    ],
    [
      "Contexte du projet",
      "Faites un clic droit sur un projet, ou ouvrez son menu ⋯, puis choisissez Contexte du projet. Ajoutez-y des règles, des rapports ou des notes : Word, PDF, Writer, présentations, tableaux, Markdown ou texte. DocGit les garde en Markdown dans le fichier du projet et indique ce que la conversion a omis. Ils ne font jamais partie du texte, de ses versions ni de ses exports, mais toute personne qui reçoit le projet les reçoit. La recherche trouve des mots, même sans accents. Un index donne un résumé de chaque document. L’agent peut l’écrire, et le modèle d’Apple aussi sur un Mac, sans que rien ne quitte le Mac. Relisez un résumé avant de vous y fier.",
    ],
    [
      "L’agent (application de bureau)",
      "Ouvrez le volet et choisissez Agent pour travailler avec Mistral Vibe, Codex ou Antigravity, avec votre propre compte. Il lit, modifie, commente, compare, valide et fusionne. Vous choisissez s’il peut seulement lire, s’il doit demander avant chaque modification ou s’il peut agir. Celui que vous utilisez devient votre agent par défaut : il démarre à l’ouverture du volet, et son nom y ouvre un menu avec les autres. Ce qu’il lit est transmis à son éditeur. Il est expérimental : validez d’abord.",
    ],
    [
      "Un délai en deux versions",
      "Validez « 30 jours » sur main. Créez une branche Conseil, remplacez 30 par 45 et validez. Ouvrez Comparer → Tableau : les deux sont côte à côte. Reprenez les 45 jours dans le texte final, puis validez-le sur une nouvelle branche ou sur main. Pour consigner les accords et projeter une formulation en salle, intégrez les positions aux points.",
    ],
    [
      "PDF, diapos, tableurs et anciens fichiers",
      "Aussi .doc, .rtf, .epub, .pptx, .ppt, .xlsx, .xls, .ods, .odp et .csv. Leurs mots, titres, listes et tableaux deviennent modifiables, et l’original est conservé. Les images, la mise en page, les en-têtes et les commentaires sont omis, et l’import le signale. Un PDF numérisé ne contient que des images de mots et ne peut pas être lu.",
    ],
    [
      "Writer (.odt)",
      "Comme Word, avec les mêmes limites : styles, tableaux, notes, images, commentaires et suivi des modifications. Une couleur de surlignage absente de DocGit devient la plus proche.",
    ],
    [
      "Word (.docx)",
      "20 Mio par fichier, 32 Mio par partie décompressée et 2 Mio de texte. Le texte des copies renvoyées est comparé et leurs nouveaux commentaires sont ajoutés. L’export demande s’il faut joindre les commentaires ouverts. Les dessins sont omis.",
    ],
    [
      "Markdown et texte (.md, .txt)",
      "UTF-8 jusqu’à 2 Mio. Le code devient du texte. Le HTML brut et les images sont omis. Avant de télécharger une copie, l’export indique ce qu’elle laisse de côté.",
    ],
    [
      "Projet (.docgit)",
      "Téléchargez l’historique et les originaux. Ouvrir un projet restaure une copie distincte. La taille dépend de la mémoire et de l’espace du navigateur. Le projet n’est pas chiffré. Activez le chiffrement du disque et protégez les copies téléchargées.",
    ],
    [
      "Diffusion",
      "Exportez une copie Word propre ou avec crochets, ou le tableau comparatif en paysage, en Word ou en PDF. Il reprend les colonnes et les lignes affichées, avec leurs noms, statuts et notes. Réglages > Documents montre les nouveautés en couleurs, ou en gras italique comme dans l’UE. Vérifiez l’aperçu avant de projeter en salle. Pour figer la mise en page, exportez un PDF. Un rapport HTML peut révéler des mots supprimés. Un dépôt Git contient l’historique et les originaux.",
    ],
    [
      "Navigateur",
      "Utilisez un navigateur Chromium récent en navigation normale. Le stockage local de fichiers, WebAssembly et Web Locks sont nécessaires. Réglages indique si le stockage est persistant. En cas d’échec, vérifiez les autorisations du site ou fermez les autres onglets DocGit.",
    ],
  ],
};
if (native)
  for (const [g, w] of [
    [en, guideWords.en],
    [fr, guideWords.fr],
  ] as const) {
    const { project, markdown, system, systemText, ...rest } = w;
    Object.assign(g, rest);
    // The last three parts are Markdown, projects, and, after sharing, the browser.
    const part = (start: string) =>
      g.glossary.findIndex(([name]) => name.startsWith(start));
    g.glossary[part("Markdown")][1] = markdown;
    g.glossary[g.glossary.findIndex(([n]) => n.includes(".docgit"))][1] =
      project;
    g.glossary[g.glossary.length - 1] = [system, systemText];
  }
export const guide = (french: boolean) => (french ? fr : en);

/** A drawing for each idea. The words beside it say the same. */
const lines = (x: number, y: number, ...widths: number[]) =>
  widths.map((w, i) => `<path d="M${x} ${y + i * 9}h${w}"/>`).join("");
const drawings: Record<string, string> = {
  versions:
    '<path d="M30 29H170"/><circle class="soft" cx="100" cy="29" r="9"/><circle cx="40" cy="29" r="6"/><circle cx="100" cy="29" r="6"/><circle class="on" cx="160" cy="29" r="7"/>',
  branch:
    '<path d="M30 42H170"/><path class="now" d="M66 42C86 42 82 16 104 16H160"/><circle cx="66" cy="42" r="5"/><circle cx="150" cy="42" r="5"/><circle class="on" cx="160" cy="16" r="6"/>',
  // Three columns, and the last one takes its words from the second.
  compare:
    lines(28, 20, 36, 28, 36, 20) +
    lines(84, 20, 36) +
    '<path class="now" d="M84 29h22"/>' +
    lines(84, 38, 36, 20) +
    lines(140, 20, 36, 28) +
    '<path class="now" d="M140 38h30"/>' +
    lines(140, 47, 20) +
    '<path d="M74 8v44M130 8v44"/><circle cx="32" cy="9" r="3"/><circle cx="88" cy="9" r="3"/><circle cx="144" cy="9" r="3"/>',
  settle:
    lines(28, 16, 40, 30) +
    '<path class="now" d="M28 34h34"/>' +
    lines(28, 43, 24) +
    '<path class="now" d="M76 34H112M105 28l7 6-7 6"/><rect class="soft" x="124" y="7" width="52" height="45" rx="5"/>' +
    lines(132, 16, 36, 26) +
    '<path class="now" d="M132 34h32"/>' +
    lines(132, 43, 20),
  comment:
    lines(30, 16, 30) +
    '<rect class="soft" x="66" y="10" width="38" height="12" rx="3"/><path class="now" d="M70 16h30"/>' +
    lines(30, 28, 74, 60) +
    '<path class="now" d="M126 12h40a5 5 0 0 1 5 5v14a5 5 0 0 1-5 5h-26l-9 8v-8h-5a5 5 0 0 1-5-5V17a5 5 0 0 1 5-5z"/>',
  word:
    '<rect x="34" y="8" width="34" height="42" rx="4"/><rect x="132" y="8" width="34" height="42" rx="4"/>' +
    lines(41, 20, 20, 14, 20) +
    lines(139, 20, 20, 14, 20) +
    '<path class="now" d="M80 22H118M111 16l7 6-7 6M120 38H82M89 32l-7 6 7 6"/>',
};

type Tab = "tour" | "steps" | "words";
let clip: Clip | undefined;
let last: Tab = "tour";

/** The guide has three parts: the clip, the first steps and the glossary. One shows at a time. */
export function openGuide(french: boolean) {
  const g = guide(french);
  const t = (en: string, fr: string) => (french ? fr : en);
  const sheet = document.getElementById("handbook") as HTMLDialogElement;
  const make = <K extends keyof HTMLElementTagNameMap>(
    tag: K,
    className = "",
    text = "",
  ) => {
    const node = document.createElement(tag);
    node.className = className;
    node.textContent = text;
    return node;
  };
  clip ??= new Clip();
  clip.language(french);

  const steps = make("ol", "lessons");
  for (const [drawing, title, text] of g.lessons) {
    const item = make("li");
    item.innerHTML = `<svg viewBox="0 0 200 58" aria-hidden="true">${drawings[drawing]}</svg>`;
    item.append(make("strong", "", title), make("p", "", text));
    steps.append(item);
  }

  const words = make("div", "words");
  const find = make("input");
  find.type = "search";
  find.placeholder = t("Find a word", "Chercher un mot");
  find.setAttribute("aria-label", find.placeholder);
  const list = make("dl", "guide");
  const none = make(
    "p",
    "",
    t("No entry has this word.", "Aucune entrée ne contient ce mot."),
  );
  none.setAttribute("role", "status");
  none.hidden = true;
  // Accents and capitals do not matter.
  const plain = (text: string) =>
    text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
  for (const [name, meaning] of g.glossary) {
    const entry = make("div");
    entry.append(make("dt", "", name), make("dd", "", meaning));
    list.append(entry);
  }
  find.oninput = () => {
    const wanted = plain(find.value.trim());
    for (const entry of list.children as Iterable<HTMLElement>)
      entry.hidden = !plain(entry.textContent!).includes(wanted);
    none.hidden = !!list.querySelector(":scope > div:not([hidden])");
  };
  words.append(find, list, none);

  const parts: [Tab, string, HTMLElement][] = [
    ["tour", t("Introduction", "Présentation"), clip.root],
    ["steps", t("First steps", "Premiers pas"), steps],
    ["words", g.words, words],
  ];
  const tabs = make("div", "seg");
  tabs.setAttribute("role", "tablist");
  tabs.setAttribute("aria-label", g.help);
  const body = make("div", "handbookBody");
  const shown = parts.map(([name, label, inside]) => {
    const tab = make("button", "", label);
    const panel = make("div", "handbookPart " + name);
    tab.type = "button";
    tab.id = "guide-" + name;
    panel.id = "guidePart-" + name;
    tab.setAttribute("role", "tab");
    tab.setAttribute("aria-controls", panel.id);
    panel.setAttribute("role", "tabpanel");
    panel.setAttribute("aria-labelledby", tab.id);
    panel.append(inside);
    tab.onclick = () => choose(name);
    tabs.append(tab);
    body.append(panel);
    return { name, tab, panel };
  });
  const choose = (name: Tab) => {
    last = name;
    for (const { name: each, tab, panel } of shown) {
      panel.hidden = each !== name;
      tab.setAttribute("aria-selected", String(each === name));
      tab.tabIndex = each === name ? 0 : -1;
    }
    body.scrollTop = 0;
    if (name !== "tour") clip!.stop();
    else if (still()) clip!.rest(0);
    else clip!.play();
  };
  tabs.onkeydown = (event) => {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const now = shown.findIndex(({ name }) => name === last);
    const next = shown.at((now + step) % shown.length)!;
    choose(next.name);
    next.tab.focus();
  };

  const title = make("h2", "", g.help);
  title.id = "handbookTitle";
  const head = make("header");
  const close = make("button", "round");
  close.type = "button";
  close.title = t("Close", "Fermer");
  close.setAttribute("aria-label", close.title);
  close.innerHTML =
    '<svg class="ic" viewBox="0 0 18 18" aria-hidden="true"><use href="#i-close"/></svg>';
  close.onclick = () => sheet.close();
  head.append(title, tabs, close);
  sheet.replaceChildren(
    head,
    body,
    make("footer", "", g.warning + " " + g.storage),
  );
  sheet.onclose = () => clip!.stop();
  sheet.showModal();
  choose(last);
  shown.find(({ name }) => name === last)!.tab.focus();
}
