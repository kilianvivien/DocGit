// Everything around the writing surface: styles, tables, search and the outline.
import type { Block, Change, CommandName, Editor } from "./editor.js";
import { readable } from "./editor.js";

const en = {
  format: "Formatting",
  style: "Style",
  styles: {
    paragraph: "Text",
    heading1: "Heading 1",
    heading2: "Heading 2",
    heading3: "Heading 3",
    article: "Numbered article",
    bullet: "Bulleted list",
    number: "Numbered list",
    quote: "Quote",
    cell: "Table cell",
    note: "Footnote",
    table: "Table",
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
    color: "Text colour",
    highlight: "Highlight",
    link: "Link",
  } as Record<string, string>,
  usual: "Size",
  automatic: "Automatic",
  noHighlight: "None",
  colors: {
    "#b3261e": "Red",
    "#a14a00": "Orange",
    "#176b3a": "Green",
    "#255da0": "Blue",
    "#6b3fa0": "Purple",
    "#5f6368": "Grey",
    yellow: "Yellow",
    green: "Green",
    cyan: "Turquoise",
    magenta: "Pink",
    lightGray: "Light grey",
    red: "Red",
  } as Record<string, string>,
  more: "More formatting",
  plain: "Clear formatting",
  layout: "Alignment and page",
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
  none: "No result",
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
    article: "Article numéroté",
    bullet: "Liste à puces",
    number: "Liste numérotée",
    quote: "Citation",
    cell: "Cellule de tableau",
    note: "Note de bas de page",
    table: "Tableau",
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
    color: "Couleur du texte",
    highlight: "Surlignage",
    link: "Lien",
  },
  usual: "Taille",
  automatic: "Automatique",
  noHighlight: "Aucun",
  colors: {
    "#b3261e": "Rouge",
    "#a14a00": "Orange",
    "#176b3a": "Vert",
    "#255da0": "Bleu",
    "#6b3fa0": "Violet",
    "#5f6368": "Gris",
    yellow: "Jaune",
    green: "Vert",
    cyan: "Turquoise",
    magenta: "Rose",
    lightGray: "Gris clair",
    red: "Rouge",
  },
  more: "Plus de mise en forme",
  plain: "Effacer la mise en forme",
  layout: "Alignement et page",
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
  none: "Aucun résultat",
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
const key = (name: string) =>
  mac ? "⌘" + name : `Ctrl+${name}`.replace("⌥", "Alt+").replace("⇧", "Shift+");

/** The core counts in half points, as Word does. */
const points = (size: string) =>
  `${(Number(size) / 2).toLocaleString(copy === fr ? "fr" : "en")} pt`;
const sizes = [8, 9, 10, 11, 12, 14, 16, 18, 20, 24, 28, 36, 48].map((n) =>
  String(n * 2),
);
const inks = "#b3261e #a14a00 #176b3a #255da0 #6b3fa0 #5f6368".split(" ");
const markers = "yellow green cyan magenta red lightGray".split(" ");
/** The button of each alignment. */
const ways: Record<string, "left" | "center" | "right" | "justify"> = {
  "": "left",
  center: "center",
  end: "right",
  justify: "justify",
};

// ---- words for changes ----

function styleName(style: Omit<Block, "id"> = { kind: "paragraph" }) {
  const { kind, level, numbered, ordered, header } = style;
  if (kind === "heading")
    return copy.styles[numbered ? "article" : "heading" + level];
  if (kind === "item") {
    const name = copy.styles[ordered ? "number" : "bullet"];
    return level === 1 ? name : `${name}, ${copy.level} ${level}`;
  }
  return header ? copy.headerCell : copy.styles[kind];
}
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
  }
  if (!was && style && !size && ["table", "note"].includes(style.kind))
    notes.push(styleName(style));
  if (size) {
    const [before, after] = size.map((two) => two.join(" × "));
    const from = size[0][0] ? `${before} → ` : "";
    notes.push(`${copy.table}: ${from}${after}`);
  }
  for (const [what, name, words] of marks) {
    const [mark] = name.split(":", 1);
    const value = name.slice(mark.length + 1);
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
export const worthListing = ({ style, runs }: Change) =>
  style?.kind !== "cell" || runs.length !== 1 || !!runs[0][1];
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
];
const inTable = [
  "row",
  "column",
  "headerRow",
  "dropRow",
  "dropColumn",
  "dropTable",
] as const;

export class Toolbar {
  #editor: Editor;
  #bar = el("format");
  #link: () => void;
  #changed: () => void;
  #words = false;
  #outline = "";

  constructor(editor: Editor, link: () => void, changed: () => void) {
    this.#editor = editor;
    this.#link = link;
    this.#changed = changed;
    // A click on a tool must not take the selection out of the text.
    this.#bar.onmousedown = (event) => {
      if (!(event.target as HTMLElement).closest("select, input, summary"))
        event.preventDefault();
    };
    this.#bar.onkeydown = (event) => this.#walk(event);
    el("style").onchange = () =>
      editor.style(el<HTMLSelectElement>("style").value);
    for (const [name] of icons)
      el(name).onclick = () => this.run(name as CommandName);
    el("size").onchange = () => {
      editor.paint("size", el<HTMLSelectElement>("size").value);
      this.#changed();
    };
    for (const name of [...Object.values(ways), "newPage", "plain"] as const)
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
      if (event.key === "Escape") this.closeFind();
      if (event.key !== "Enter" || event.target !== words) return;
      event.preventDefault();
      this.#search(event.shiftKey ? -1 : 1);
    };
    el("findPrevious").onclick = () => this.#search(-1);
    el("findNext").onclick = () => this.#search(1);
    el("findClose").onclick = () => this.closeFind();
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
    const all = this.#stops();
    const next = all[(all.indexOf(from) + step + all.length) % all.length];
    event.preventDefault();
    next?.focus();
  }
  #stops() {
    const all = this.#bar.querySelectorAll<HTMLElement>(
      ":scope > select, :scope > button:enabled, :scope summary",
    );
    return [...all];
  }

  find() {
    el("findBar").hidden = false;
    const words = el<HTMLInputElement>("findWords");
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
    const { at, all } = this.#editor.find(value, step);
    el("findCount").textContent = !value
      ? ""
      : all
        ? `${at} ${copy.of} ${all}`
        : copy.none;
    for (const id of ["findPrevious", "findNext"])
      el<HTMLButtonElement>(id).disabled = !all;
  }

  /** `track` also draws the marks of the changes again. */
  render(track = false) {
    const editor = this.#editor;
    const here = editor.here;
    const style = el<HTMLSelectElement>("style");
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
    for (const name of inTable) el(name).hidden = !here.table;
    el("tracked").setAttribute("aria-pressed", String(this.#words));
    if (track) editor.track(undefined, this.#words, copy.moved);
    this.#drawOutline();
    const all = this.#stops();
    const stop = all.includes(document.activeElement as HTMLElement)
      ? document.activeElement
      : all[0];
    for (const node of all) node.tabIndex = node === stop ? 0 : -1;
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
    all.forEach(({ id, level, number, text, current }, i) => {
      let row = list.children[i]?.firstChild as HTMLButtonElement;
      if (!row) {
        row = document.createElement("button");
        const item = document.createElement("li");
        item.append(row);
        list.append(item);
      }
      const name = text || copy.untitled;
      const full = number ? `Article ${number} · ${name}` : name;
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
    const names = Object.entries(copy.styles).slice(0, 8);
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
    label("strike", copy.marks.strike);
    const size = el<HTMLSelectElement>("size");
    size.replaceChildren(
      new Option(copy.usual, ""),
      ...sizes.map((n) => new Option(points(n), n)),
    );
    label("size", copy.marks.size);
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
    for (const name of ["super", "sub"]) say(name, copy.marks[name]);
    for (const name of Object.values(ways)) say(name, copy.align[name]);
    say("newPage", copy.newPage);
    say("plain", copy.plain);
    label("link", copy.marks.link, "K");
    label("note", copy.note, mac ? "⌥F" : "⌥F");
    label("tableTools", copy.table);
    label("tracked", copy.tracked);
    label("findOpen", copy.find, "F");
    label("findWords", copy.find);
    label("findPrevious", copy.previous);
    label("findNext", copy.next);
    label("findClose", copy.close);
    label("upwards", copy.up);
    label("downwards", copy.down);
    el("newTable").textContent = copy.newTable;
    for (const name of inTable) el(name).textContent = copy[name];
    el("outlineTitle").textContent = copy.outline;
    this.render(true);
  }
}
