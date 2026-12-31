// Everything around the writing surface: styles, tables, search and the outline.
import type { Item } from "./context.js";
import type { Block, Change, CommandName, Editor, Layout } from "./editor.js";
import { readable, setPictures, setSigning } from "./editor.js";
import type { Page } from "./paper.js";

const en = {
  format: "Formatting",
  style: "Style",
  styles: {
    paragraph: "Text",
    heading1: "Heading 1",
    heading2: "Heading 2",
    heading3: "Heading 3",
    article: "Article 1",
    section: "Numbered heading 1.1",
    clause: "Clause 1.1",
    bullet: "Bulleted list",
    number: "List 1, 2, 3",
    letter: "List a, b, c",
    roman: "List i, ii, iii",
    quote: "Quote",
    cell: "Table cell",
    note: "Footnote",
    table: "Table",
    contents: "Table of contents",
    image: "Image",
  } as Record<string, string>,
  level: "level",
  headerCell: "Header cell",
  marks: {
    strong: "Bold",
    em: "Italic",
    underline: "Underline",
    strike: "Strikethrough",
    super: "Superscript",
    sub: "Subscript",
    size: "Size",
    font: "Font",
    code: "Code",
    caps: "All capitals",
    smallcaps: "Small capitals",
    color: "Text colour",
    highlight: "Highlight",
    link: "Link",
  } as Record<string, string>,
  usual: "Size",
  usualFont: "Font",
  otherFont: "not on this device",
  insert: "Insert",
  others: "More tools",
  editLink: "Edit the link…",
  addLink: "Link…",
  signatures: "Signature block",
  signing: ["For", "Name:", "Date:", "Signature:"],
  indent: "Increase the indentation",
  outdent: "Decrease the indentation",
  space: {
    line: "Line spacing",
    before: "Space above",
    after: "Space below",
    first: "First line",
  } as Record<string, string>,
  usualSpace: "Usual",
  firstIn: "Indented",
  firstOut: "Hanging",
  spaced: "Spacing or indentation",
  join: "Merge the cells",
  split: "Split the cell",
  tableLines: "Lines around the cells",
  joined: "Merged cells",
  fills: "Cell colour",
  noFill: "None",
  cellLines: "Lines of the cell",
  lineAll: "All lines",
  lineNone: "No line",
  lineTop: "Line above",
  lineRight: "Line on the right",
  lineBottom: "Line below",
  lineLeft: "Line on the left",
  stand: "Place in the cell",
  standTop: "At the top",
  standMiddle: "In the middle",
  standBottom: "At the bottom",
  inCell: "Paragraph in the cell",
  comment: "Comment",
  image: "Image…",
  imageSettings: "Image options",
  replaced: "Another image",
  cellPictures: "Images",
  resized: "Size",
  described: "Description",
  automatic: "Automatic",
  noHighlight: "None",
  colors: {
    "#b3261e": "Red",
    "#a14a00": "Orange",
    "#176b3a": "Green",
    "#255da0": "Blue",
    "#6b3fa0": "Purple",
    "#5f6368": "Grey",
    "#1d1d1f": "Black",
    "#f0f0f2": "Pale grey",
    "#dbe8f8": "Pale blue",
    "#dcefe0": "Pale green",
    "#fdf0c4": "Pale yellow",
    "#fbe0cf": "Pale orange",
    "#f7d9dc": "Pale red",
    yellow: "Yellow",
    green: "Green",
    cyan: "Turquoise",
    magenta: "Pink",
    lightGray: "Light grey",
    red: "Red",
  } as Record<string, string>,
  more: "More formatting",
  plain: "Clear formatting",
  layout: "Paragraph",
  align: {
    left: "Align left",
    center: "Centre",
    right: "Align right",
    justify: "Justify",
  } as Record<string, string>,
  newPage: "Start on a new page",
  samePage: "No longer on a new page",
  no: "Removed",
  added: "Added",
  table: "Table",
  newTable: "Insert a table",
  row: "Add a row below",
  wider: "Widen column",
  narrower: "Narrow column",
  column: "Add a column to the right",
  dropRow: "Delete the row",
  dropColumn: "Delete the column",
  headerRow: "Header row",
  dropTable: "Delete the table",
  note: "Footnote",
  tracked: "Show changes",
  find: "Find",
  previous: "Previous result",
  next: "Next result",
  close: "Close",
  capitals: "Match capital letters",
  whole: "Whole words",
  replace: "Replace",
  replaceAll: "Replace all",
  replaceWith: "Replace with",
  changedCount: "replaced",
  words: "words",
  word: "word",
  none: "None",
  of: "of",
  outline: "Outline",
  up: "Move the article up",
  down: "Move the article down",
  untitled: "Untitled",
  moved: "Moved",
  together: "passages moved together",
  empty: "Empty",
  emptied: "Blank line",
};
const fr: typeof en = {
  format: "Mise en forme",
  style: "Style",
  styles: {
    paragraph: "Texte",
    heading1: "Titre 1",
    heading2: "Titre 2",
    heading3: "Titre 3",
    article: "Article 1",
    section: "Titre numéroté 1.1",
    clause: "Clause 1.1",
    bullet: "Liste à puces",
    number: "Liste 1, 2, 3",
    letter: "Liste a, b, c",
    roman: "Liste i, ii, iii",
    quote: "Citation",
    cell: "Cellule de tableau",
    note: "Note de bas de page",
    table: "Tableau",
    contents: "Table des matières",
    image: "Image",
  },
  level: "niveau",
  headerCell: "Cellule d’en-tête",
  marks: {
    strong: "Gras",
    em: "Italique",
    underline: "Souligné",
    strike: "Barré",
    super: "Exposant",
    sub: "Indice",
    size: "Taille",
    font: "Police",
    code: "Code",
    caps: "Tout en majuscules",
    smallcaps: "Petites majuscules",
    color: "Couleur du texte",
    highlight: "Surlignage",
    link: "Lien",
  },
  usual: "Taille",
  usualFont: "Police",
  otherFont: "absente de cet appareil",
  insert: "Insérer",
  others: "Autres outils",
  editLink: "Modifier le lien…",
  addLink: "Lien…",
  signatures: "Bloc de signature",
  signing: ["Pour", "Nom :", "Date :", "Signature :"],
  indent: "Augmenter le retrait",
  outdent: "Diminuer le retrait",
  space: {
    line: "Interligne",
    before: "Espace avant",
    after: "Espace après",
    first: "Première ligne",
  },
  usualSpace: "Habituel",
  firstIn: "En retrait",
  firstOut: "En débord",
  spaced: "Espacement ou retrait",
  join: "Fusionner les cellules",
  split: "Diviser la cellule",
  tableLines: "Traits autour des cellules",
  joined: "Cellules fusionnées",
  fills: "Couleur de la cellule",
  noFill: "Aucune",
  cellLines: "Traits de la cellule",
  lineAll: "Tous les traits",
  lineNone: "Aucun trait",
  lineTop: "Trait au-dessus",
  lineRight: "Trait à droite",
  lineBottom: "Trait en dessous",
  lineLeft: "Trait à gauche",
  stand: "Place dans la cellule",
  standTop: "En haut",
  standMiddle: "Au milieu",
  standBottom: "En bas",
  inCell: "Paragraphe dans la cellule",
  comment: "Commenter",
  image: "Image…",
  imageSettings: "Options de l’image",
  replaced: "Autre image",
  cellPictures: "Images",
  resized: "Taille",
  described: "Description",
  automatic: "Automatique",
  noHighlight: "Aucun",
  colors: {
    "#b3261e": "Rouge",
    "#a14a00": "Orange",
    "#176b3a": "Vert",
    "#255da0": "Bleu",
    "#6b3fa0": "Violet",
    "#5f6368": "Gris",
    "#1d1d1f": "Noir",
    "#f0f0f2": "Gris pâle",
    "#dbe8f8": "Bleu pâle",
    "#dcefe0": "Vert pâle",
    "#fdf0c4": "Jaune pâle",
    "#fbe0cf": "Orange pâle",
    "#f7d9dc": "Rouge pâle",
    yellow: "Jaune",
    green: "Vert",
    cyan: "Turquoise",
    magenta: "Rose",
    lightGray: "Gris clair",
    red: "Rouge",
  },
  more: "Plus de mise en forme",
  plain: "Effacer la mise en forme",
  layout: "Paragraphe",
  align: {
    left: "Aligner à gauche",
    center: "Centrer",
    right: "Aligner à droite",
    justify: "Justifier",
  },
  newPage: "Commencer sur une nouvelle page",
  samePage: "Ne commence plus une nouvelle page",
  no: "Retiré",
  added: "Ajouté",
  table: "Tableau",
  newTable: "Insérer un tableau",
  row: "Ajouter une ligne en dessous",
  wider: "Élargir la colonne",
  narrower: "Rétrécir la colonne",
  column: "Ajouter une colonne à droite",
  dropRow: "Supprimer la ligne",
  dropColumn: "Supprimer la colonne",
  headerRow: "Ligne d’en-tête",
  dropTable: "Supprimer le tableau",
  note: "Note de bas de page",
  tracked: "Afficher les changements",
  find: "Rechercher",
  previous: "Résultat précédent",
  next: "Résultat suivant",
  close: "Fermer",
  capitals: "Respecter les majuscules",
  whole: "Mots entiers",
  replace: "Remplacer",
  replaceAll: "Tout remplacer",
  replaceWith: "Remplacer par",
  changedCount: "remplacés",
  words: "mots",
  word: "mot",
  none: "Aucun",
  of: "sur",
  outline: "Plan",
  up: "Monter l’article",
  down: "Descendre l’article",
  untitled: "Sans titre",
  moved: "Déplacé",
  together: "passages déplacés ensemble",
  empty: "Vide",
  emptied: "Ligne vide",
};
let copy = en;
const el = <T extends HTMLElement = HTMLElement>(id: string) =>
  document.getElementById(id) as T;
const mac = /Mac|iPhone|iPad/.test(navigator.platform);
/** A shortcut as this computer writes it. */
export const key = (name: string) =>
  mac ? "⌘" + name : `Ctrl+${name}`.replace("⌥", "Alt+").replace("⇧", "Shift+");

/** The core counts in half points, as Word does. */
const points = (size: string) =>
  `${(Number(size) / 2).toLocaleString(copy === fr ? "fr" : "en")} pt`;
const sizes = [8, 9, 10, 11, 12, 14, 16, 18, 20, 24, 28, 36, 48].map((n) =>
  String(n * 2),
);
const inks = "#b3261e #a14a00 #176b3a #255da0 #6b3fa0 #5f6368".split(" ");
const markers = "yellow green cyan magenta red lightGray".split(" ");
/** Behind the words of a cell: pale colours first, then those that make the words white. */
const paints =
  "#f0f0f2 #dbe8f8 #dcefe0 #fdf0c4 #fbe0cf #f7d9dc #5f6368 #255da0 #176b3a #a14a00 #b3261e #6b3fa0 #1d1d1f".split(
    " ",
  );
/** The button of each side of a cell, and of each place of its words. */
const edges = {
  t: "lineTop",
  r: "lineRight",
  b: "lineBottom",
  l: "lineLeft",
  trbl: "lineAll",
  "": "lineNone",
} as const;
const stands = {
  "": "standTop",
  middle: "standMiddle",
  bottom: "standBottom",
} as const;
/** The button of each alignment. */
const ways: Record<string, "left" | "center" | "right" | "justify"> = {
  "": "left",
  center: "center",
  end: "right",
  justify: "justify",
};

// ---- words for changes ----

function styleName(style: Omit<Block, "id"> = { kind: "paragraph" }) {
  const { kind, level, numbered, ordered, header, form } = style;
  if (kind === "heading") {
    const plain = copy.styles["heading" + level];
    if (form) return `${copy.styles.section}, ${plain}`;
    return numbered ? copy.styles.article : plain;
  }
  if (kind === "item") {
    const way = { decimal: "clause", letter: "letter", roman: "roman" };
    const name = copy.styles[form ? way[form] : ordered ? "number" : "bullet"];
    return level === 1 ? name : `${name}, ${copy.level} ${level}`;
  }
  return header ? copy.headerCell : copy.styles[kind];
}
/** Whether the pictures of a cell are not the same ones, or not of the same size. */
const repictured = ({ was, style }: Change) =>
  JSON.stringify(was?.pictures) !== JSON.stringify(style?.pictures);
/** The style of a line in a cell, from its name in the core. */
const lineName = (item = "text") => {
  const name = copy.styles[item.slice(0, -1)];
  const level = Number(item.slice(-1));
  if (!name) return copy.styles.paragraph;
  return level > 1 ? `${name}, ${copy.level} ${level}` : name;
};
/** What a change is, beyond its words. */
export function notesOf(change: Change): string[] {
  const { style, was, marks = [], size, moved, count } = change;
  const notes: string[] = [];
  if (moved)
    notes.push(count ? `${copy.moved}: ${count} ${copy.together}` : copy.moved);
  if (was) {
    const [before, after] = [styleName(was), styleName(style)];
    if (before !== after) notes.push(`${before} → ${after}`);
    if (was.align !== style?.align)
      notes.push(copy.align[ways[style?.align ?? ""]]);
    if (!was.page !== !style?.page)
      notes.push(style?.page ? copy.newPage : copy.samePage);
    const spaced = ["indent", "first", "before", "after", "line"] as const;
    if (spaced.some((name) => was[name] !== style?.[name]))
      notes.push(copy.spaced);
    if (was.join !== style?.join) notes.push(copy.joined);
    if (was.item !== style?.item)
      notes.push(`${lineName(was.item)} → ${lineName(style?.item)}`);
    if (was.fill !== style?.fill) {
      const fill = style?.fill;
      notes.push(
        `${copy.fills}: ${fill ? (copy.colors[fill] ?? fill) : copy.noFill}`,
      );
    }
    if (was.stand !== style?.stand)
      notes.push(copy[stands[style?.stand ?? ""]]);
    if (was.edges !== style?.edges) notes.push(copy.cellLines);
    if (repictured(change)) {
      const count = (all?: unknown[]) => all?.length ?? 0;
      notes.push(
        `${copy.cellPictures}: ${count(was.pictures)} → ${count(style?.pictures)}`,
      );
    }
    if (was.asset !== style?.asset) notes.push(copy.replaced);
    else if (was.width !== style?.width || was.height !== style?.height)
      notes.push(copy.resized);
    if (was.alt !== style?.alt)
      notes.push(`${copy.described}: ${style?.alt || copy.no}`);
    if (!was.bare !== !style?.bare) notes.push(copy.tableLines);
  }
  if (
    !was &&
    style &&
    !size &&
    ["table", "note", "contents", "image"].includes(style.kind)
  )
    notes.push([styleName(style), style.alt].filter(Boolean).join(": "));
  if (!was && style?.kind === "cell" && style.pictures)
    notes.push(`${copy.cellPictures}: ${style.pictures.length}`);
  if (size) {
    const [before, after] = size.map((two) => two.join(" × "));
    const from = size[0][0] ? `${before} → ` : "";
    notes.push(`${copy.table}: ${from}${after}`);
  }
  for (const [what, name, words] of marks) {
    const [mark] = name.split(":", 1);
    const value = name.slice(mark.length + 1);
    if (mark === "para") {
      // A paragraph that is another kind now is listed once, as what it is.
      const note = `${copy.inCell}: ${lineName(value.split(":")[0])}`;
      if (what === "add" && !notes.includes(note)) notes.push(note);
      continue;
    }
    const shown =
      mark === "size" ? points(value) : (copy.colors[value] ?? value);
    const to = value ? ` (${shown})` : "";
    const verb = what === "add" ? copy.added : copy.no;
    notes.push(`${verb}: ${copy.marks[mark]}${to} · ${readable(words)}`);
  }
  // French puts a space before a colon.
  return copy === fr ? notes.map((n) => n.replace(/: /, "\u00a0: ")) : notes;
}
/** Empty cells say nothing: the size of the table is listed already. */
export const worthListing = (change: Change) => {
  const { style, runs } = change;
  return (
    style?.kind !== "cell" ||
    runs.length !== 1 ||
    !!runs[0][1] ||
    repictured(change)
  );
};
export const emptied = (change: Change) =>
  change.style?.kind === "cell" ? copy.empty : copy.emptied;

// ---- toolbar ----

const icons: [string, string, string][] = [
  ["strong", "strong", "B"],
  ["em", "em", "I"],
  ["underline", "underline", "U"],
  ["strike", "strike", "⇧X"],
  ["super", "super", ""],
  ["sub", "sub", ""],
  ["code", "code", ""],
  ["caps", "caps", ""],
  ["smallcaps", "smallcaps", ""],
];
/** What each kind of space can be, in twentieths of a point, and how it is written. */
const spaces: Record<"line" | "before" | "after" | "first", number[]> = {
  line: [240, 276, 360, 480],
  before: [0, 60, 120, 240, 360, 480],
  after: [0, 60, 120, 240, 360, 480],
  first: [567, -567],
};
const spaceText = (name: string, n: number) => {
  const text = (n: number, most = 2) =>
    n.toLocaleString(copy === fr ? "fr" : "en", {
      maximumFractionDigits: most,
    });
  if (name === "line") return text(n / 240);
  if (name !== "first") return `${text(n / 20)} pt`;
  const way = n < 0 ? copy.firstOut : copy.firstIn;
  return `${way} ${text(Math.abs(n) / 566.93, 1)} cm`;
};
const inTable = [
  "row",
  "column",
  "wider",
  "narrower",
  "headerRow",
  "join",
  "split",
  "tableLines",
  "dropRow",
  "dropColumn",
  "dropTable",
] as const;

/**
 * The tools that stay longest when the bar gets narrow come first. The bar has one line, and the
 * others wait behind its last button.
 */
const kept = [
  ...["style", "tableMenu", "strong", "em", "comment", "insertMenu"],
  ...["underline", "layoutMenu", "link", "inkMenu", "size", "tracked"],
  ...["findOpen", "font", "note"],
];
/** These can be pressed several times in a row, so the other tools stay in sight. */
const repeated = ["strong", "em", "underline", "strike", "tracked"];

export class Toolbar {
  #editor: Editor;
  #bar = el("format");
  #overflow = el<HTMLDetailsElement>("overflow");
  /** The tools and the lines between them, in their order. */
  #tools = ([...this.#bar.children] as HTMLElement[]).slice(0, -1);
  #fitted = "";
  #link: () => void;
  #changed: () => void;
  #words = false;
  #outline = "";
  #fonts: () => Promise<string[]>;
  #names?: string[];

  constructor(
    editor: Editor,
    link: () => void,
    changed: () => void,
    fonts: () => Promise<string[]>,
  ) {
    this.#fonts = fonts;
    this.#editor = editor;
    this.#link = link;
    this.#changed = changed;
    // A click on a tool must not take the selection out of the text.
    this.#bar.onmousedown = (event) => {
      if (!(event.target as HTMLElement).closest("select, input, summary"))
        event.preventDefault();
    };
    this.#bar.onkeydown = (event) => this.#walk(event);
    const sizes = new ResizeObserver(() => this.#fit());
    sizes.observe(this.#bar.parentElement!);
    // On a small screen the bar comes only when it is asked for.
    sizes.observe(this.#bar);
    document.addEventListener("pointerdown", (event) => {
      if (!this.#overflow.contains(event.target as Node))
        this.#overflow.open = false;
    });
    this.#overflow.addEventListener("click", (event) => {
      const button = (event.target as Element).closest("button");
      if (button?.closest(".choices")) return;
      if (button?.closest(".menu") || (button && !repeated.includes(button.id)))
        this.#overflow.open = false;
    });
    this.#overflow.addEventListener(
      "keydown",
      (event) => {
        if (event.key !== "Escape" || !this.#overflow.open) return;
        // A menu among these tools closes first.
        if (this.#overflow.querySelector(".drop[open]")) return;
        this.#overflow.open = false;
        el("moreTools").focus();
      },
      true,
    );
    el("style").onchange = () =>
      editor.style(el<HTMLSelectElement>("style").value);
    for (const [name] of icons)
      el(name).onclick = () => this.run(name as CommandName);
    el("size").onchange = () => {
      editor.paint("size", el<HTMLSelectElement>("size").value);
      this.#changed();
    };
    el("font").onchange = () => {
      editor.paint("font", el<HTMLSelectElement>("font").value);
      this.#changed();
    };
    for (const name of Object.keys(spaces) as (keyof typeof spaces)[])
      el(name).onchange = () => {
        const { value } = el<HTMLSelectElement>(name);
        editor.space(name, value ? Number(value) : null);
        this.#changed();
      };
    for (const name of [
      ...Object.values(ways),
      ...(["newPage", "plain", "indent", "outdent"] as const),
      ...(["contents", "signatures"] as const),
    ])
      el(name).onclick = () => this.run(name);
    for (const [kind, all] of [
      ["color", inks],
      ["highlight", markers],
    ] as const)
      el(kind + "s").replaceChildren(
        ...["", ...all].map((to) => {
          const button = document.createElement("button");
          button.className = "swatch";
          button.dataset.to = to;
          if (kind === "highlight") button.dataset.highlight = to;
          else button.style.setProperty("--dot", to);
          button.onclick = () => {
            editor.paint(kind, to);
            this.#changed();
          };
          return button;
        }),
      );
    el("fills").replaceChildren(
      ...["", ...paints].map((to) => {
        const button = document.createElement("button");
        button.className = "swatch";
        button.dataset.to = to;
        button.style.setProperty("--dot", to);
        button.onclick = () => {
          editor.fill(to);
          this.#changed();
        };
        return button;
      }),
    );
    for (const name of [...Object.values(edges), ...Object.values(stands)])
      el(name).onclick = () => this.run(name);
    el("link").onclick = link;
    el("note").onclick = () => this.run("note");
    el("newTable").onclick = () => this.run("table");
    for (const name of inTable) el(name).onclick = () => this.run(name);
    el("tracked").onclick = () => {
      this.#words = !this.#words;
      this.render(true);
    };
    el("findOpen").onclick = () => this.find();
    const words = el<HTMLInputElement>("findWords");
    words.oninput = () => this.#search(0);
    el("findBar").onkeydown = (event) => {
      if (event.isComposing) return;
      if (event.key === "Escape") this.closeFind();
      if (event.key !== "Enter") return;
      if (event.target === el("replaceWords")) {
        event.preventDefault();
        this.#replace(false);
      }
      if (event.target !== words) return;
      event.preventDefault();
      this.#search(event.shiftKey ? -1 : 1);
    };
    el("findPrevious").onclick = () => this.#search(-1);
    el("findNext").onclick = () => this.#search(1);
    el("findClose").onclick = () => this.closeFind();
    for (const id of ["findCase", "findWhole"])
      el(id).onclick = () => {
        const on = el(id).getAttribute("aria-pressed") === "true";
        el(id).setAttribute("aria-pressed", String(!on));
        this.#search(0);
      };
    el("findReplace").onclick = () => {
      const row = el("replaceRow");
      row.hidden = !row.hidden;
      el("findReplace").setAttribute("aria-expanded", String(!row.hidden));
      el(row.hidden ? "findWords" : "replaceWords").focus();
    };
    el("replaceOne").onclick = () => this.#replace(false);
    el("replaceAll").onclick = () => this.#replace(true);
    for (const way of ["up", "down"] as const)
      el(way + "wards").onclick = () => {
        this.run(way);
        // Moving again needs the same button.
        const [again, back] = [way, way === "up" ? "down" : "up"].map((name) =>
          el<HTMLButtonElement>(name + "wards"),
        );
        // At the end of the way, only the other direction is left.
        (again.disabled ? back : again).focus();
      };
  }

  run(name: CommandName) {
    this.#editor.run(name);
    this.#changed();
  }

  /** One stop for Tab, and arrows inside. */
  #walk(event: KeyboardEvent) {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
    const from = event.target as HTMLElement;
    if (!step || from.closest(".menu")) return;
    const inner = from.closest("#overflow > div");
    const all = this.#stops((inner as HTMLElement) ?? this.#bar);
    const next = all[(all.indexOf(from) + step + all.length) % all.length];
    event.preventDefault();
    next?.focus();
  }
  #stops(among = this.#bar) {
    const all = among.querySelectorAll<HTMLElement>(
      ":scope > select, :scope > button:enabled, :scope > details:not([hidden]) > summary",
    );
    return [...all];
  }
  /** Keep the bar on one line: what is of no use here, or has no room, goes behind the button. */
  #fit() {
    const bar = this.#bar;
    if (!bar.offsetWidth) return;
    const off = (node: HTMLElement) =>
      node.id === "inkMenu"
        ? !this.#editor.can("plain")
        : node.id !== "style" &&
          "disabled" in node &&
          !!(node as HTMLButtonElement).disabled;
    // The pane on the right takes its room as padding.
    const around = bar.parentElement!;
    const { paddingLeft, paddingRight } = getComputedStyle(around);
    const taken = parseFloat(paddingLeft) + parseFloat(paddingRight);
    const room = Math.floor(around.clientWidth - taken - 24);
    const useful = kept.filter((id) => !el(id).hidden && !off(el(id)));
    const now = [room, document.documentElement.lang, ...useful].join();
    if (!room || now === this.#fitted) return;
    this.#fitted = now;
    const active = document.activeElement as HTMLElement | null;
    const more = this.#overflow;
    // Closed menus have no width, so all are measured in the bar.
    for (const node of this.#tools) {
      if (node.localName === "i") node.hidden = false;
      if (node.nextSibling !== more || node.parentElement !== bar)
        bar.insertBefore(node, more);
    }
    const width = (node: HTMLElement) => {
      const { marginLeft, marginRight } = getComputedStyle(node);
      return (
        node.offsetWidth + parseFloat(marginLeft) + parseFloat(marginRight) + 2
      );
    };
    let left = room - width(more);
    for (const node of this.#tools)
      if (node.localName === "i") left -= width(node);
    const stay = new Set<HTMLElement>();
    for (const id of useful) {
      left -= width(el(id));
      if (left < 0) break;
      stay.add(el(id));
    }
    let line: HTMLElement | undefined;
    let some = false;
    for (const node of this.#tools) {
      if (node.localName === "i") {
        // One line between two groups that have something to show.
        node.hidden = true;
        if (some) line = node;
      } else if (stay.has(node)) {
        if (line) line.hidden = false;
        line = undefined;
        some = true;
      } else more.lastElementChild!.append(node);
    }
    if (active && bar.contains(active) && document.activeElement !== active)
      active.focus();
  }

  /** What the menu of the right button offers for the place it was pressed on. */
  menu(): Item[] {
    const editor = this.#editor;
    const { here } = editor;
    const own = (label: string, name: CommandName): Item[] =>
      editor.can(name)
        ? [
            {
              label,
              icon:
                document.getElementById(name)?.querySelector("svg") ??
                undefined,
              danger: name.startsWith("drop"),
              run: () => this.run(name),
            },
          ]
        : [];
    const items: Item[] = [];
    if (editor.can("plain"))
      items.push({
        label: here.link ? copy.editLink : copy.addLink,
        icon: "link",
        keys: key("K"),
        run: this.#link,
      });
    items.push(...own(copy.note, "note"));
    if (here.table)
      items.push(
        "line",
        ...inTable
          .filter((name) => !["headerRow", "tableLines"].includes(name))
          .flatMap((name) => own(copy[name], name)),
      );
    return items;
  }

  find() {
    el("findBar").hidden = false;
    const words = el<HTMLInputElement>("findWords");
    // A version that is only read has nothing to replace.
    const can = this.#editor.editable;
    el("findReplace").hidden = !can;
    if (!can) el("replaceRow").hidden = true;
    el("findReplace").setAttribute(
      "aria-expanded",
      String(!el("replaceRow").hidden),
    );
    words.focus();
    words.select();
    this.#search(0);
  }
  closeFind() {
    if (el("findBar").hidden) return;
    el("findBar").hidden = true;
    this.#editor.found();
  }
  #search(step: number) {
    const { value } = el<HTMLInputElement>("findWords");
    const on = (id: string) => el(id).getAttribute("aria-pressed") === "true";
    const { at, all } = this.#editor.find(
      { text: value, capitals: on("findCase"), whole: on("findWhole") },
      step,
    );
    el("findCount").textContent = !value
      ? ""
      : all
        ? `${at} ${copy.of} ${all}`
        : copy.none;
    for (const id of ["findPrevious", "findNext", "replaceOne", "replaceAll"])
      el<HTMLButtonElement>(id).disabled = !all;
  }
  #replace(everywhere: boolean) {
    const count = this.#editor.replace(
      el<HTMLInputElement>("replaceWords").value,
      everywhere,
    );
    if (!count) return;
    this.#changed();
    if (everywhere) {
      el("findCount").textContent = `${count} ${copy.changedCount}`;
      for (const id of ["findPrevious", "findNext", "replaceOne", "replaceAll"])
        el<HTMLButtonElement>(id).disabled = true;
      // The buttons are off now, so the focus goes back to the words.
      el("findWords").focus();
    } else {
      this.#search(0);
      if (el<HTMLButtonElement>("replaceOne").disabled) el("findWords").focus();
    }
  }

  /** `track` also draws the marks of the changes again. */
  render(track = false) {
    const editor = this.#editor;
    const here = editor.here;
    const style = el<HTMLSelectElement>("style");
    // A picture or a cell has no other style, so only its name is shown.
    style.querySelector("[data-own]")?.remove();
    if (!here.style) {
      const own = new Option(styleName(here.block), "");
      own.dataset.own = "";
      style.add(own);
    }
    if (style.value !== here.style) style.value = here.style;
    style.disabled = !here.style;
    for (const [name] of icons) {
      const on = String(here.marks.includes(name));
      el(name).setAttribute("aria-pressed", on);
      el<HTMLButtonElement>(name).disabled = !editor.can(name as CommandName);
    }
    const size = el<HTMLSelectElement>("size");
    const at = here.paint.size ?? "";
    // A document may have a size that the list has not.
    size.querySelector("[data-own]")?.remove();
    if (at && !sizes.includes(at)) {
      const own = new Option(points(at), at);
      own.dataset.own = "";
      size.add(own);
    }
    if (size.value !== at) size.value = at;
    size.disabled = !editor.can("plain");
    this.#drawFont(here.paint.font ?? "");
    for (const [name, usual] of Object.entries(spaces)) {
      const select = el<HTMLSelectElement>(name);
      const own = here.layout[name as keyof Layout] as number | undefined;
      const value = own === undefined ? "" : String(own);
      select.querySelector("[data-own]")?.remove();
      if (own !== undefined && !usual.includes(own)) {
        const option = new Option(spaceText(name, own), value);
        option.dataset.own = "";
        select.add(option);
      }
      if (select.value !== value) select.value = value;
      select.disabled = !editor.can(name === "first" ? "indent" : "newPage");
    }
    el<HTMLButtonElement>("image").disabled = !editor.can("contents");
    for (const name of ["indent", "outdent", "contents", "signatures"] as const)
      el<HTMLButtonElement>(name).disabled = !editor.can(name);
    for (const kind of ["color", "highlight"])
      for (const button of el(kind + "s").children as Iterable<HTMLElement>) {
        const on = button.dataset.to === (here.paint[kind] ?? "");
        button.setAttribute("aria-pressed", String(on));
      }
    el("inkTools").style.setProperty("--now", here.paint.color ?? "");
    for (const [align, name] of Object.entries(ways)) {
      el(name).setAttribute("aria-pressed", String(here.align === align));
      el<HTMLButtonElement>(name).disabled = !editor.can(name);
    }
    el("newPage").setAttribute("aria-pressed", String(here.page));
    el<HTMLButtonElement>("newPage").disabled = !editor.can("newPage");
    el("link").setAttribute("aria-pressed", String(!!here.link));
    el<HTMLButtonElement>("note").disabled = !editor.can("note");
    el<HTMLButtonElement>("newTable").disabled = !editor.can("table");
    el("tableMenu").hidden = !here.table;
    for (const name of inTable)
      el(name).hidden =
        !here.table || (["join", "split"].includes(name) && !editor.can(name));
    el("tableLines").setAttribute(
      "aria-pressed",
      String(here.table && !here.bare),
    );
    const { cell } = here;
    for (const button of el("fills").children as Iterable<HTMLElement>)
      button.setAttribute(
        "aria-pressed",
        String(button.dataset.to === (cell?.fill ?? "")),
      );
    for (const [side, name] of Object.entries(edges)) {
      const on = side.length === 1 ? cell?.lines.includes(side) : false;
      el(name).setAttribute("aria-pressed", String(on || cell?.lines === side));
    }
    for (const [place, name] of Object.entries(stands))
      el(name).setAttribute("aria-pressed", String(cell?.stand === place));
    el("tracked").setAttribute("aria-pressed", String(this.#words));
    if (track) editor.track(undefined, this.#words, copy.moved);
    this.#drawOutline();
    // Nobody reads the number while they type, and a long text takes time to go through.
    clearTimeout(this.#counting);
    if (el("wordCount").hidden) this.#count();
    else this.#counting = window.setTimeout(() => this.#count(), 250);
    this.#fit();
    const all = this.#stops();
    const stop = all.includes(document.activeElement as HTMLElement)
      ? document.activeElement
      : all[0];
    for (const node of all) node.tabIndex = node === stop ? 0 : -1;
  }

  /** The fonts of this computer are listed once somebody writes. */
  #drawFont(now: string) {
    const select = el<HTMLSelectElement>("font");
    if (!this.#names) {
      this.#names = [];
      void this.#fonts().then((names) => {
        // Before a project is open, there is nobody to ask.
        if (!names.length) return void (this.#names = undefined);
        this.#names = names;
        this.#listFonts();
        this.render();
      });
    }
    select.querySelector("[data-own]")?.remove();
    if (now && !this.#names.includes(now)) {
      const own = new Option(`${now} (${copy.otherFont})`, now);
      own.dataset.own = "";
      select.add(own);
    }
    if (select.value !== now) select.value = now;
    select.disabled = !this.#editor.can("plain");
  }
  #listFonts() {
    el("font").replaceChildren(
      new Option(copy.usualFont, ""),
      ...(this.#names ?? []).map((name) => new Option(name, name)),
    );
  }

  /** A picture is never wider than the text of the page. */
  page({ paper, landscape, margins }: Page) {
    const [w, h] = paper === "letter" ? [12240, 15840] : [11906, 16838];
    this.#room = (landscape ? h : w) - margins[1] - margins[3];
    this.#pictures();
  }
  #room = 9071;
  #pictures() {
    setPictures(this.#room, copy.imageSettings);
  }

  #counting = 0;
  #count() {
    const { all, chosen } = this.#editor.wordCount;
    const show = (n: number) => n.toLocaleString(copy === fr ? "fr" : "en");
    const text = chosen
      ? `${show(chosen)} ${copy.of} ${show(all)} ${copy.words}`
      : `${show(all)} ${all < 2 && copy === fr ? copy.word : all === 1 ? copy.word : copy.words}`;
    el("wordCount").hidden = false;
    if (el("wordCount").textContent !== text)
      el("wordCount").textContent = el("focusCount").textContent = text;
  }

  #drawOutline() {
    const editor = this.#editor;
    const all = editor.outline();
    el("outlinePart").hidden = !all.length;
    el<HTMLButtonElement>("upwards").disabled = !editor.can("up");
    el<HTMLButtonElement>("downwards").disabled = !editor.can("down");
    const key = JSON.stringify([all, copy === fr]);
    if (this.#outline === key) return;
    this.#outline = key;
    const list = el("outline");
    while (list.children.length > all.length) list.lastChild!.remove();
    all.forEach(({ id, level, label, text, current }, i) => {
      let row = list.children[i]?.firstChild as HTMLButtonElement;
      if (!row) {
        row = document.createElement("button");
        const item = document.createElement("li");
        item.append(row);
        list.append(item);
      }
      const name = text || copy.untitled;
      const full = label ? `${label} · ${name}` : name;
      if (row.textContent !== full) row.textContent = full;
      row.title = full;
      row.dataset.level = String(level);
      row.setAttribute("aria-current", String(current));
      row.onclick = () => editor.goTo(id);
      if (current) row.scrollIntoView?.({ block: "nearest" });
    });
  }

  setLanguage(french: boolean) {
    copy = french ? fr : en;
    this.#bar.setAttribute("aria-label", copy.format);
    const style = el<HTMLSelectElement>("style");
    style.setAttribute("aria-label", copy.style);
    const names = Object.entries(copy.styles).slice(0, 12);
    style.replaceChildren(
      ...names.map(([value, text]) => new Option(text, value)),
    );
    const label = (id: string, text: string, shortcut = "") => {
      el(id).setAttribute("aria-label", text);
      el(id).title = shortcut ? `${text} (${key(shortcut)})` : text;
    };
    label("strong", copy.marks.strong, "B");
    label("em", copy.marks.em, "I");
    label("underline", copy.marks.underline, "U");
    label("strike", copy.marks.strike, "⇧X");
    const size = el<HTMLSelectElement>("size");
    size.replaceChildren(
      new Option(copy.usual, ""),
      ...sizes.map((n) => new Option(points(n), n)),
    );
    label("size", copy.marks.size);
    label("font", copy.marks.font);
    this.#listFonts();
    for (const [name, all] of Object.entries(spaces)) {
      const select = el<HTMLSelectElement>(name);
      select.previousElementSibling!.textContent = copy.space[name];
      select.replaceChildren(
        new Option(copy.usualSpace, ""),
        ...all.map((n) => new Option(spaceText(name, n), String(n))),
      );
    }
    setSigning(copy.signing);
    this.#pictures();
    label("insertTools", copy.insert);
    label("inkTools", copy.marks.color);
    label("layoutTools", copy.layout);
    label("textTools", copy.more);
    for (const kind of ["color", "highlight"]) {
      const none = kind === "color" ? copy.automatic : copy.noHighlight;
      el(kind + "Title").textContent = copy.marks[kind];
      for (const button of el(kind + "s").children as Iterable<HTMLElement>) {
        const name = copy.colors[button.dataset.to!] ?? none;
        button.setAttribute("aria-label", `${copy.marks[kind]}: ${name}`);
        button.title = name;
      }
    }
    const say = (id: string, text: string) =>
      (el(id).querySelector("span")!.textContent = text);
    for (const name of ["super", "sub", "code", "caps", "smallcaps"])
      say(name, copy.marks[name]);
    el("fillsTitle").textContent = copy.fills;
    el("cellLinesTitle").textContent = copy.cellLines;
    el("standTitle").textContent = copy.stand;
    for (const button of el("fills").children as Iterable<HTMLElement>) {
      const name = copy.colors[button.dataset.to!] ?? copy.noFill;
      button.setAttribute("aria-label", `${copy.fills}: ${name}`);
      button.title = name;
    }
    for (const name of [...Object.values(edges), ...Object.values(stands)])
      label(name, copy[name]);
    say("indent", copy.indent);
    say("outdent", copy.outdent);
    say("contents", copy.styles.contents);
    say("signatures", copy.signatures);
    say("image", copy.image);
    for (const name of Object.values(ways)) say(name, copy.align[name]);
    say("newPage", copy.newPage);
    say("plain", copy.plain);
    label("link", copy.marks.link, "K");
    label("comment", copy.comment, "⌥M");
    label("note", copy.note, mac ? "⌥F" : "⌥F");
    label("tableTools", copy.table);
    label("tracked", copy.tracked);
    label("findOpen", copy.find, "F");
    label("findWords", copy.find);
    label("findPrevious", copy.previous);
    label("findNext", copy.next);
    label("findClose", copy.close);
    label("findCase", copy.capitals);
    label("findWhole", copy.whole);
    label("findReplace", copy.replace);
    label("replaceWords", copy.replaceWith);
    el<HTMLInputElement>("replaceWords").placeholder = copy.replaceWith;
    el<HTMLInputElement>("findWords").placeholder = copy.find;
    el("replaceOne").textContent = copy.replace;
    el("replaceAll").textContent = copy.replaceAll;
    label("upwards", copy.up);
    label("downwards", copy.down);
    say("newTable", copy.newTable);
    label("moreTools", copy.others);
    for (const name of inTable)
      el(name).querySelector("span")!.textContent = copy[name];
    el("outlineTitle").textContent = copy.outline;
    this.render(true);
  }
}
export const styleLabel = (style: string, french: boolean) =>
  (french ? fr : en).styles[style] ?? style;

export function formatLabel(name: string, french: boolean) {
  const copy = french ? fr : en;
  return copy.marks[name] ?? copy.align[name] ?? name;
}
