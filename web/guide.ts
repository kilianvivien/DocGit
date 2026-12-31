import { Clip } from "./clip.js";
import { still } from "./motion.js";
import { hints } from "./hints.js";
import { native } from "./native.js";
import type { Stage } from "./scenes.js";
import { shortcutList } from "./shortcuts.js";

const en = {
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
      "Table cells",
      "A cell holds paragraphs and lists: Enter starts a paragraph, Shift + Enter a line, and the style list makes a list. The Table menu gives the cells you selected a colour, the lines of each side, and a place for the words: top, middle or bottom. Word, Writer and PDF copies keep all of it.",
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
      "Up to 20 MiB per file, 32 MiB per unpacked part and 2 MiB of text. Returned copies are compared as text, and their new comments are added. Export asks whether open comments go along. Drawings are omitted. The import names each thing that DocGit cannot keep, such as tab stops, columns or lines around paragraphs.",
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
      "Cellules de tableau",
      "Une cellule contient des paragraphes et des listes : Entrée commence un paragraphe, Maj + Entrée une ligne, et la liste des styles crée une liste. Le menu Tableau donne aux cellules sélectionnées une couleur, les traits de chaque côté et la place des mots : en haut, au milieu ou en bas. Les copies Word, Writer et PDF gardent tout cela.",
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
      "20 Mio par fichier, 32 Mio par partie décompressée et 2 Mio de texte. Le texte des copies renvoyées est comparé et leurs nouveaux commentaires sont ajoutés. L’export demande s’il faut joindre les commentaires ouverts. Les dessins sont omis. L’import nomme ce que DocGit ne peut pas garder, comme les taquets de tabulation, les colonnes ou les traits autour des paragraphes.",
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
/** What is different in a desktop app. */
const own = {
  en: {
    project:
      "A project is one file with the entire history and the originals. Only one window or computer can write to it at a time. In a synced folder, close it before opening it on another computer. If a different version arrives meanwhile, DocGit keeps yours in a file beside it. Join another copy, in the project menu, brings the two together. The project is not encrypted.",
    markdown:
      "UTF-8 up to 2 MiB. Code becomes text. Raw HTML and images are omitted. An ordinary file can be edited and saved. Plain text keeps only its paragraphs. In Markdown, underlined text, footnotes and numbered articles need Word or a project.",
    system: "Ordinary files",
    systemText:
      "Open a Word, Markdown or text file to edit it without a project. It changes only when you save. The first time, DocGit says what the new file leaves out and keeps the file as it was beside it.",
  },
  fr: {
    project:
      "Un projet est un seul fichier, avec tout l’historique et les originaux. Une seule fenêtre ou un seul ordinateur peut y écrire à la fois. Dans un dossier synchronisé, fermez-le avant de l’ouvrir ailleurs. Si une autre version arrive entre-temps, DocGit garde la vôtre dans un fichier voisin. Réunir avec une autre copie, dans le menu du projet, rassemble les deux. Le projet n’est pas chiffré.",
    markdown:
      "UTF-8 jusqu’à 2 Mio. Le code devient du texte. Le HTML brut et les images sont omis. Un fichier ordinaire peut être modifié et enregistré. Le texte brut ne garde que ses paragraphes. En Markdown, le texte souligné, les notes et les articles numérotés demandent Word ou un projet.",
    system: "Fichiers ordinaires",
    systemText:
      "Ouvrez un fichier Word, Markdown ou texte pour le modifier sans projet. Il ne change que lorsque vous l’enregistrez. La première fois, DocGit indique ce que le nouveau fichier omet et garde le fichier d’origine à côté.",
  },
};
if (native)
  for (const [g, w] of [
    [en, own.en],
    [fr, own.fr],
  ] as const) {
    const { project, markdown, system, systemText } = w;
    // The last three parts are Markdown, projects, and, after sharing, the browser.
    const part = (start: string) =>
      g.glossary.findIndex(([name]) => name.startsWith(start));
    g.glossary[part("Markdown")][1] = markdown;
    g.glossary[g.glossary.findIndex(([n]) => n.includes(".docgit"))][1] =
      project;
    g.glossary[g.glossary.length - 1] = [system, systemText];
  }
const guide = (french: boolean) => (french ? fr : en);

/** Where each part of the help begins, by the start of its first entry. */
const chapters: [en: string, fr: string, from: string[]][] = [
  [
    "Your text and its versions",
    "Votre texte et ses versions",
    ["Working copy", "Copie de travail"],
  ],
  [
    "Compare and decide",
    "Comparer et décider",
    ["Source and position", "Source et position"],
  ],
  ["Undo", "Annuler", ["Restore, undo", "Restaurer, annuler"]],
  [
    "Help while you write",
    "De l’aide pour écrire",
    ["Project context", "Contexte du projet"],
  ],
  [
    "Files and sharing",
    "Fichiers et diffusion",
    ["PDF, slides", "PDF, diapos"],
  ],
];

type Tab = "tour" | "steps" | "keys" | "words";
let clip: Clip | undefined;
let last: Tab = "tour";
let stage: Stage | undefined;
let lesson = 0;
/** The lessons that were opened, so that the list shows what is left. */
const seen = new Set<string>();
try {
  for (const id of JSON.parse(localStorage.getItem("docgit-lessons") ?? "[]"))
    seen.add(String(id));
} catch {}

/** The guide has four parts: the clip, the tutorial, the shortcuts and the help. One shows at a time. */
export async function openGuide(french: boolean, first?: Tab) {
  const tutorial = await import("./tutorial.js").catch(() => undefined);
  if (!tutorial) {
    window.alert(
      french
        ? "Le guide n’a pas pu être chargé. Rouvrez l’application puis réessayez."
        : "Could not load the guide. Reopen the app and try again.",
    );
    return;
  }
  const { Stage, lessons } = tutorial;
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

  // ---- The tutorial ----

  stage ??= new Stage();
  const all = lessons(french);
  const school = make("div", "school");
  const nav = make("nav");
  nav.setAttribute("aria-label", t("Lessons", "Leçons"));
  const page = make("article");
  const rows = all.map(({ id, title }, i) => {
    const row = make("button");
    row.type = "button";
    row.append(make("i", "", String(i + 1)), make("span", "", title));
    row.classList.toggle("seen", seen.has(id));
    row.onclick = () => learn(i);
    nav.append(row);
    return row;
  });
  const rich = (node: HTMLElement, text: string) => {
    text
      .split("**")
      .forEach((part, i) => node.append(i % 2 ? make("b", "", part) : part));
    return node;
  };
  const replay = make("button", "round replay");
  replay.type = "button";
  replay.title = t("Play again", "Revoir");
  replay.setAttribute("aria-label", replay.title);
  replay.innerHTML =
    '<svg class="ic" viewBox="0 0 18 18" aria-hidden="true"><path d="M4 9a5.500 5.500 0 1 0 1.700-4M5.500 2v3.200h3.200"/></svg>';
  replay.onclick = () => stage!.replay();
  const learn = (i: number, focus = false) => {
    lesson = i;
    const { id, title, about, steps, tip } = all[i];
    seen.add(id);
    try {
      localStorage.setItem("docgit-lessons", JSON.stringify([...seen]));
    } catch {}
    rows.forEach((row, at) => {
      row.setAttribute("aria-current", String(at === i));
      if (at === i) row.classList.add("seen");
    });
    const heading = make("h3", "", title);
    heading.tabIndex = -1;
    const list = make("ol");
    list.append(...steps.map((step) => rich(make("li"), step)));
    const foot = make("div", "schoolFoot");
    const move = (to: number, name: string, kind: string) => {
      const button = make("button", kind, name);
      button.type = "button";
      button.onclick = () => learn(to, true);
      return button;
    };
    if (i) foot.append(move(i - 1, t("Previous", "Précédent"), "plain"));
    if (i < all.length - 1)
      foot.append(move(i + 1, t("Next", "Suivant"), "prime"));
    else {
      // The sample is a project of its own, so nothing here can be spoiled.
      const river = document.getElementById("river") as HTMLButtonElement;
      const practise = make(
        "button",
        "prime",
        t("Practise on a sample", "S’exercer sur un exemple"),
      );
      practise.type = "button";
      practise.disabled = river.disabled;
      practise.onclick = () => {
        sheet.close();
        river.click();
      };
      foot.append(practise);
    }
    const picture = make("div", "picture");
    replay.hidden = still();
    picture.append(stage!.root, replay);
    page.replaceChildren(
      picture,
      heading,
      make("p", "about", about),
      list,
      ...(tip ? [rich(make("p", "tip"), tip)] : []),
      foot,
    );
    stage!.show(id, french);
    page.parentElement?.parentElement?.parentElement?.scrollTo(0, 0);
    // The list may be a row that goes on beyond the window.
    const { offsetLeft, offsetWidth } = rows[i];
    nav.scrollTo(offsetLeft - (nav.clientWidth - offsetWidth) / 2, 0);
    if (focus) heading.focus({ preventScroll: true });
  };
  school.append(nav, page);

  // ---- The shortcuts, and the help ----

  const keys = make("div", "keys keySheet");
  keys.append(...shortcutList(french));
  const words = make("div", "words");
  const find = make("input");
  find.type = "search";
  find.placeholder = t("Search the help", "Chercher dans l’aide");
  find.setAttribute("aria-label", find.placeholder);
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
  const topics: HTMLElement[] = [];
  let list = make("dl", "guide");
  for (const [name, meaning] of g.glossary) {
    const chapter = chapters.find(([, , from]) =>
      from.some((start) => name.startsWith(start)),
    );
    if (chapter) {
      const topic = make("section");
      list = make("dl", "guide");
      topic.append(make("h3", "", t(chapter[0], chapter[1])), list);
      topics.push(topic);
    }
    const entry = make("div");
    entry.append(make("dt", "", name), make("dd", "", meaning));
    list.append(entry);
  }
  find.oninput = () => {
    const wanted = plain(find.value.trim());
    for (const topic of topics) {
      const entries = [...topic.querySelectorAll<HTMLElement>("dl > div")];
      for (const entry of entries)
        entry.hidden = !plain(entry.textContent!).includes(wanted);
      topic.hidden = entries.every((entry) => entry.hidden);
    }
    none.hidden = topics.some((topic) => !topic.hidden);
  };
  words.append(find, ...topics, none);

  const parts: [Tab, string, HTMLElement][] = [
    ["tour", t("Introduction", "Présentation"), clip.root],
    ["steps", t("Tutorial", "Tutoriel"), school],
    ["keys", t("Shortcuts", "Raccourcis"), keys],
    ["words", t("Help", "Aide"), words],
  ];
  const tabs = make("div", "seg");
  tabs.setAttribute("role", "tablist");
  tabs.setAttribute("aria-label", hints(french).help);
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
    if (name === "steps") learn(lesson);
    else stage!.stop();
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

  const title = make("h2", "", hints(french).help);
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
  sheet.replaceChildren(head, body);
  sheet.onclose = () => {
    clip!.stop();
    stage!.stop();
  };
  sheet.showModal();
  choose(first ?? last);
  shown.find(({ name }) => name === last)!.tab.focus();
}
