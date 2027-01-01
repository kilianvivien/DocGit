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
      "The text you are editing. DocGit saves it as you type. Commit it to add a version to the history.",
    ],
    [
      "Branch",
      "A separate copy of the text, for one person or one idea. The first branch is called main.",
    ],
    [
      "Commit",
      "A saved version, with your name and a short message. DocGit suggests the message, and you can change it. Tracks shows all the versions and what changed in each. Explore… finds earlier wording.",
    ],
    ["Tag", "A name for one version, such as the one you sent for review."],
    [
      "Comment and suggestion",
      "Select words, then choose Comment. A suggestion proposes other words. The text changes only when someone accepts it. If the words it is about are deleted, choose a new place for it.",
    ],
    [
      "Source and position",
      "A source is a person or group that contributes. A position is what they ask for. No answer does not mean they agree.",
    ],
    [
      "Comparison table",
      "Open Compare → Table. Each row is a passage and each column is a version. Click a column’s name to change or rename it. Drag the names to change their order, or press Alt with an arrow key. If a passage is on the wrong row, drag it to the right one.",
    ],
    [
      "Final text",
      "The last column of the table. It starts from a version you choose. It changes only where you take a passage or write your own. Commit final text saves it as a new version. The status and note of each row are included in the exported table if they are shown.",
    ],
    [
      "Point",
      "A passage where branches disagree, with the decision made about it: proposed, parked, agreed or approved. Use Points for a negotiation. To compare versions, the table is enough.",
    ],
    [
      "Take in",
      "Add what a source asks for to Points, to review it. Your decisions do not change.",
    ],
    [
      "Merge",
      "Combine branches. Separate changes are applied together. If two changes conflict, you choose.",
    ],
    [
      "Restore, undo and redo",
      "Restore brings an old version back as a new commit. The arrows beside DocGit undo and redo recent actions. If you undo a commit, your text stays on the page.",
    ],
    [
      "Undo anything",
      "Ctrl or ⌘ + Z undoes what you did since you opened the project, step by step. The arrows beside DocGit go back further. The comparison table has its own arrows. Only permanently hiding a text cannot be undone.",
    ],
    [
      "Project context",
      "Keep rules, reports or notes beside your text. Open the project’s ⋯ menu and choose Project context. These documents never enter the text or its exports, but everyone who gets the project file gets them. You can search them. The agent, or Apple’s model on a Mac, can write summaries: check them.",
    ],
    [
      "The agent (desktop app)",
      "An AI assistant that works on your document, such as Mistral Vibe, Codex or Antigravity, with your own account. Choose Agent in the pane beside the text. You decide if it may only read, must ask before changing anything, or may make changes. What it reads is sent to its maker. It is experimental, so commit first. Ask for a draft to review several edits together. Uncheck unwanted items and apply the selection, or discard all. Review proposed rows here before committing the final text in Compare. Open the sources in a briefing to check its claims.",
    ],
    [
      "A deadline in two versions",
      "Commit “30 days” on main. Create a Council branch, change 30 to 45 and commit. Open Compare → Table to see both side by side. Take the 45 days into the final text, then commit it.",
    ],
    [
      "Table cells",
      "Press Enter for a new paragraph and Shift + Enter for a new line. The list of styles makes lists. In the Table menu, choose the colour, the borders and the position of the text.",
    ],
    [
      "PDF, slides, sheets and older files",
      "You can also open .doc, .rtf, .epub, .pptx, .ppt, .xlsx, .xls, .ods, .odp and .csv files. You can edit their text, headings, lists and tables. Pictures, page setup, headers and comments are left out. The original is kept. A scanned PDF cannot be read.",
    ],
    [
      "Writer (.odt)",
      "Works like Word, with the same limits. A highlight colour that DocGit does not have becomes the closest one.",
    ],
    [
      "Word (.docx)",
      "Files up to 20 MB, with up to 2 MB of text. When you import a file, DocGit lists what it cannot keep, such as drawings, columns or tab stops. When a copy comes back, DocGit compares its text and adds its new comments. When you export, you choose whether to include comments.",
    ],
    [
      "Markdown and text (.md, .txt)",
      "Files up to 2 MB, saved as UTF-8. HTML code and pictures are left out. Before you export, DocGit says what the copy leaves out.",
    ],
    [
      "Project (.docgit)",
      "One file with the whole history and the original documents. Download it to keep a copy, and use Open project to open it again. It is not encrypted, so store it in a safe place.",
    ],
    [
      "Sharing",
      "Export a Word copy, a PDF or the comparison table. The table has the columns and rows on screen, with their notes. Settings > Documents changes how new words are shown. Check the preview before you show it to the room. An HTML report can contain deleted words. A Git export or a project file contains the whole history.",
    ],
    [
      "Browser",
      "Use a recent version of Chrome, Edge or another Chromium browser, not in a private window. If DocGit does not start, close its other tabs and check the permissions of the site.",
    ],
  ],
};
const fr: typeof en = {
  glossary: [
    [
      "Copie de travail",
      "Le texte que vous écrivez. DocGit l’enregistre pendant la saisie. Validez pour ajouter une version à l’historique.",
    ],
    [
      "Branche",
      "Une copie du texte à part, pour une personne ou une idée. La première branche s’appelle main.",
    ],
    [
      "Commit et validation",
      "Valider crée un commit : une version enregistrée, avec votre nom et un court message. DocGit propose le message, et vous pouvez le changer. Pistes montre toutes les versions et ce qui a changé dans chacune. Explorer… retrouve une ancienne formulation.",
    ],
    [
      "Étiquette",
      "Un nom donné à une version, par exemple celle envoyée pour relecture.",
    ],
    [
      "Commentaire et proposition",
      "Sélectionnez des mots, puis Commenter. Une proposition suggère d’autres mots. Le texte ne change que si quelqu’un l’accepte. Si les mots concernés sont supprimés, choisissez un nouvel emplacement.",
    ],
    [
      "Source et position",
      "Une source est une personne ou un groupe qui contribue. Sa position est ce qu’elle demande. Une absence de réponse ne vaut pas accord.",
    ],
    [
      "Tableau comparatif",
      "Ouvrez Comparer → Tableau. Chaque ligne est un passage et chaque colonne une version. Cliquez sur le nom d’une colonne pour la changer ou la renommer. Glissez les noms pour changer l’ordre, ou appuyez sur Alt avec une flèche. Si un passage est sur la mauvaise ligne, glissez-le sur la bonne.",
    ],
    [
      "Texte final",
      "La dernière colonne du tableau. Elle part d’une version que vous choisissez. Elle ne change que là où vous reprenez un passage ou écrivez le vôtre. Valider le texte final l’enregistre comme nouvelle version. Le statut et la note de chaque ligne sont dans le tableau exporté s’ils sont affichés.",
    ],
    [
      "Point",
      "Un passage où les branches diffèrent, avec la décision prise : proposée, en attente, convenue ou approuvée. Utilisez Points pour une négociation. Pour comparer des versions, le tableau suffit.",
    ],
    [
      "Intégrer",
      "Ajoute à Points ce que demande une source, pour l’examiner. Vos décisions ne changent pas.",
    ],
    [
      "Fusionner",
      "Réunit des branches. Les modifications séparées s’appliquent ensemble. Si deux modifications se contredisent, vous choisissez.",
    ],
    [
      "Restaurer, annuler et rétablir",
      "Restaurer ramène une ancienne version dans un nouveau commit. Les flèches à côté de DocGit annulent et rétablissent les actions récentes. Si vous annulez un commit, votre texte reste sur la page.",
    ],
    [
      "Tout annuler",
      "Ctrl ou ⌘ + Z annule, étape par étape, ce que vous avez fait depuis l’ouverture du projet. Les flèches à côté de DocGit remontent plus loin. Le tableau comparatif a ses propres flèches. Seul le masquage définitif d’un texte ne s’annule pas.",
    ],
    [
      "Contexte du projet",
      "Gardez des règles, des rapports ou des notes à côté du texte. Ouvrez le menu ⋯ du projet et choisissez Contexte du projet. Ces documents n’entrent jamais dans le texte ni ses exports, mais toute personne qui reçoit le fichier du projet les reçoit. Vous pouvez y chercher. L’agent, ou le modèle d’Apple sur un Mac, peut écrire des résumés : relisez-les.",
    ],
    [
      "L’agent (application de bureau)",
      "Un assistant d’IA qui travaille sur votre document, comme Mistral Vibe, Codex ou Antigravity, avec votre propre compte. Choisissez Agent dans le volet à côté du texte. Vous décidez s’il peut seulement lire, s’il doit demander votre accord ou s’il peut modifier. Ce qu’il lit est transmis à son éditeur. Il est expérimental. Validez d’abord. Demandez un brouillon pour relire plusieurs modifications ensemble. Décochez ce que vous écartez et appliquez la sélection, ou abandonnez tout. Examinez ici les lignes proposées avant de valider le texte final dans Comparer. Ouvrez les sources du compte rendu pour le vérifier.",
    ],
    [
      "Un délai en deux versions",
      "Validez « 30 jours » sur main. Créez une branche Conseil, remplacez 30 par 45 et validez. Ouvrez Comparer → Tableau pour voir les deux côte à côte. Reprenez les 45 jours dans le texte final, puis validez-le.",
    ],
    [
      "Cellules de tableau",
      "Appuyez sur Entrée pour un nouveau paragraphe et sur Maj + Entrée pour une nouvelle ligne. La liste des styles crée des listes. Dans le menu Tableau, choisissez la couleur, les bordures et la position du texte.",
    ],
    [
      "PDF, diapos, tableurs et anciens fichiers",
      "Vous pouvez aussi ouvrir des fichiers .doc, .rtf, .epub, .pptx, .ppt, .xlsx, .xls, .ods, .odp et .csv. Leur texte, leurs titres, leurs listes et leurs tableaux sont modifiables. Les images, la mise en page, les en-têtes et les commentaires sont omis. L’original est gardé. Un PDF numérisé ne peut pas être lu.",
    ],
    [
      "Writer (.odt)",
      "Comme Word, avec les mêmes limites. Une couleur de surlignage absente de DocGit devient la plus proche.",
    ],
    [
      "Word (.docx)",
      "Fichiers jusqu’à 20 Mo, avec 2 Mo de texte au plus. À l’import, DocGit indique ce qu’il ne peut pas garder, comme les dessins, les colonnes ou les taquets de tabulation. Quand une copie revient, DocGit compare son texte et ajoute ses nouveaux commentaires. À l’export, vous choisissez de joindre ou non les commentaires.",
    ],
    [
      "Markdown et texte (.md, .txt)",
      "Fichiers jusqu’à 2 Mo, enregistrés en UTF-8. Le code HTML et les images sont omis. Avant l’export, DocGit indique ce que la copie laisse de côté.",
    ],
    [
      "Projet (.docgit)",
      "Un seul fichier avec tout l’historique et les documents d’origine. Téléchargez-le pour en garder une copie, et utilisez Ouvrir un projet pour le rouvrir. Il n’est pas chiffré : rangez-le en lieu sûr.",
    ],
    [
      "Diffusion",
      "Exportez une copie Word, un PDF ou le tableau comparatif. Le tableau reprend les colonnes et les lignes affichées, avec leurs notes. Réglages > Documents change l’affichage des nouveautés. Vérifiez l’aperçu avant de projeter en salle. Un rapport HTML peut contenir des mots supprimés. Un dépôt Git ou un fichier de projet contient tout l’historique.",
    ],
    [
      "Navigateur",
      "Utilisez une version récente de Chrome, d’Edge ou d’un autre navigateur Chromium, hors navigation privée. Si DocGit ne démarre pas, fermez ses autres onglets et vérifiez les autorisations du site.",
    ],
  ],
};
/** What is different in a desktop app. */
const own = {
  en: {
    project:
      "One file with the whole history and the original documents. Open it in one window and on one computer at a time. In a synced folder, close it before you open it elsewhere. If two versions appear, DocGit keeps both: use Join another copy in the project menu. The file is not encrypted.",
    markdown:
      "Files up to 2 MB, saved as UTF-8. HTML code and pictures are left out. A text file keeps only paragraphs. Markdown cannot keep underlined words, footnotes or numbered articles: use Word or a project for those.",
    system: "Ordinary files",
    systemText:
      "You can edit a Word, Markdown or text file without a project. The file changes only when you save. The first time, DocGit says what the new file leaves out, and keeps the original beside it.",
  },
  fr: {
    project:
      "Un seul fichier avec tout l’historique et les documents d’origine. Ouvrez-le dans une seule fenêtre et sur un seul ordinateur à la fois. Dans un dossier synchronisé, fermez-le avant de l’ouvrir ailleurs. Si deux versions apparaissent, DocGit garde les deux : utilisez Réunir avec une autre copie dans le menu du projet. Le fichier n’est pas chiffré.",
    markdown:
      "Fichiers jusqu’à 2 Mo, enregistrés en UTF-8. Le code HTML et les images sont omis. Un fichier texte ne garde que les paragraphes. Le Markdown ne garde ni les mots soulignés, ni les notes, ni les articles numérotés : utilisez Word ou un projet.",
    system: "Fichiers ordinaires",
    systemText:
      "Vous pouvez modifier un fichier Word, Markdown ou texte sans projet. Le fichier ne change que si vous l’enregistrez. La première fois, DocGit indique ce que le nouveau fichier omet, et garde l’original à côté.",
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
