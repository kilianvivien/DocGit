// The writing surface. Every block has an ID of its own, which stays with it when it is edited,
// split, joined or moved. ProseMirror holds the text being typed. The core gets changed blocks.
import { still } from "./motion.js";
import type { Page } from "./paper.js";
import {
  baseKeymap,
  chainCommands,
  deleteSelection,
  joinBackward,
  joinForward,
  selectNodeBackward,
  selectNodeForward,
  splitBlockKeepMarks,
  toggleMark,
} from "prosemirror-commands";
import {
  closeHistory,
  history,
  isHistoryTransaction,
  redo,
  redoDepth,
  redoNoScroll,
  undo,
  undoDepth,
  undoNoScroll,
} from "prosemirror-history";
import { ReplaceStep, Step, StepResult } from "prosemirror-transform";
import { keymap } from "prosemirror-keymap";
import {
  Fragment,
  type Mark,
  type MarkSpec,
  type DOMOutputSpec,
  Node,
  type NodeSpec,
  Schema,
  Slice,
} from "prosemirror-model";
import {
  type Command,
  EditorState,
  NodeSelection,
  Plugin,
  PluginKey,
  Selection,
  TextSelection,
  type Transaction,
} from "prosemirror-state";
import {
  addColumnAfter,
  addRowAfter,
  CellSelection,
  deleteColumn,
  deleteRow,
  deleteTable,
  goToNextCell,
  isInTable,
  selectedRect,
  splitCell,
  TableMap,
  tableEditing,
  tableNodes,
  toggleHeaderRow,
} from "prosemirror-tables";
import {
  Decoration,
  DecorationSet,
  EditorView,
  type NodeViewConstructor,
} from "prosemirror-view";
import type { Held, Spot, Thread } from "./comments.js";
import { counter } from "./numbers.js";
import { known as seen, source, type Picture } from "./pictures.js";

/** Words with the names of their marks, or a footnote. */
export type Run = [string, ...string[]] | { note: Block };
export type Layout = {
  align?: string;
  /** It starts a new page. */
  page?: boolean;
  /** From the margin, and for the first line from there, in twentieths of a point. */
  indent?: number;
  first?: number;
  before?: number;
  after?: number;
  /** The distance between lines: 240 is the least. */
  line?: number;
  /** How a number counts: 1.1, a) or i). */
  form?: "decimal" | "letter" | "roman";
};
/** What a cell looks like, beside its words. */
export type CellLook = {
  /** The colour behind it, as #rrggbb. */
  fill?: string;
  stand?: "middle" | "bottom";
  /** The sides that have a line, of `trbl`. Without this, those of the table. */
  edges?: string;
};
export type Block = Layout &
  CellLook &
  Partial<Picture> & {
    id: string;
    kind: string;
    object?: string;
    xml?: string;
    /** Those of a cell stand above its words. */
    pictures?: Picture[];
    level?: number;
    numbered?: boolean;
    ordered?: boolean;
    header?: boolean;
    /** A table without lines. */
    bare?: boolean;
    /** The cell that covers this one is on this side. */
    join?: "left" | "up";
    column?: number;
    /** The list of the first line of a cell, such as `bullet1`. */
    item?: string;
    runs?: Run[];
    rows?: Block[][];
  };
/** What the core says of a changed block. */
export type Change = {
  id: string;
  moved: boolean;
  runs: ["same" | "ins" | "del", string][];
  style?: Omit<Block, "id">;
  was?: Omit<Block, "id">;
  count?: number;
  inside?: boolean;
  marks?: ["add" | "drop", string, string][];
  size?: [[number, number], [number, number]];
  /** The setup of the pages, which belongs to no block. */
  page?: { was: Page; now: Page };
  /** For a block that is gone, the one it followed. */
  after?: string;
};

/** A line break inside a block. */
export const BREAK = "\u2028";
/** The place of a footnote in the text that the core compares. */
export const NOTE = "\ufffc";

// ---- the document ----

const lengths = ["indent", "first", "before", "after", "line"] as const;
const place = {
  align: { default: null },
  page: { default: false },
  form: { default: null },
  ...Object.fromEntries(lengths.map((name) => [name, { default: null }])),
};
/** The part of the attributes that the core knows as the layout of a block. */
const layoutOf = (attrs: Node["attrs"]): Layout => {
  const out = Object.fromEntries(
    Object.keys(place)
      .filter((name) => {
        const value = attrs[name];
        // No space at all is said, but no indentation is the usual one.
        if (value === 0) return !["indent", "first"].includes(name);
        return value !== null && value !== undefined && value !== false;
      })
      .map((name) => [name, attrs[name]]),
  );
  // A first line never leaves the page.
  const least = -(out.indent ?? 0);
  if (out.first < least) out.first = least;
  if (out.first === 0) delete out.first;
  return out;
};
const pt = (n: number) => `calc(var(--point) * ${n / 20})`;
/** How a block stands on the page. */
const placed = ({ attrs }: Node) => {
  const style = lengths
    .filter((name) => attrs[name] !== null && attrs[name] !== undefined)
    .map((name) => {
      const n = attrs[name] as number;
      return `--${name}: ${name === "line" ? (n / 240) * 1.2 : pt(n)}`;
    });
  return {
    "data-id": attrs.id,
    ...(attrs.form && { "data-form": attrs.form }),
    ...(style.length && {
      style: style.join(";"),
      "data-layout": JSON.stringify(lengths.map((name) => attrs[name] ?? null)),
    }),
    ...(attrs.align && { "data-align": attrs.align }),
    ...(attrs.page && { "data-page": "" }),
  };
};
const placeOf = (dom: HTMLElement) => {
  const align = dom.dataset.align ?? dom.style.textAlign;
  const name = align === "right" ? "end" : align;
  const form = dom.dataset.form ?? "";
  // Only what DocGit itself put on the clipboard says these.
  const own = /^\[[-\d,nul]+\]$/.test(dom.dataset.layout ?? "")
    ? (JSON.parse(dom.dataset.layout!) as (number | null)[])
    : [];
  return {
    align: ["center", "end", "justify"].includes(name) ? name : null,
    page: "page" in dom.dataset,
    form: ["decimal", "letter", "roman"].includes(form) ? form : null,
    ...Object.fromEntries(lengths.map((name, i) => [name, own[i] ?? null])),
  };
};
const named = (tag: string, rest: NodeSpec): NodeSpec => ({
  ...rest,
  attrs: { id: { default: null }, ...rest.attrs },
  toDOM: (node) => [tag, placed(node), 0],
});
function columnWidths(table: Node): number[] {
  const widths: number[] = [];
  table.firstChild?.forEach((cell) =>
    widths.push(...(cell.attrs.colwidth ?? Array(cell.attrs.colspan).fill(0))),
  );
  return widths;
}
/** Pictures of a cell that come from the clipboard, if they were seen here. */
function picturesOf(dom: HTMLElement): Picture[] {
  try {
    const all = JSON.parse(dom.dataset.pictures ?? "[]") as Picture[];
    const fits = ({ asset, width, height, alt }: Picture) =>
      /^[\da-f]{64}$/.test(asset) &&
      seen(asset) &&
      [width, height].every((n) => Number.isInteger(n) && n > 0 && n < 65536) &&
      (alt === undefined || typeof alt === "string");
    return all.filter(fits).slice(0, inCell);
  } catch {
    return [];
  }
}
/** The core reads no more than these from one cell. */
const inCell = 20;
const none: Picture[] = [];
const kinds = /^(bullet|number|letter|roman)[1-4]$/;
/** The sides of a cell, in the order of the core. */
const sides = ["t", "r", "b", "l"] as const;
/** Whether white letters are easier to read on this colour. The pages use the same rule. */
export const dark = (color: string) => {
  const n = parseInt(color.slice(1), 16);
  return 299 * (n >> 16) + 587 * ((n >> 8) & 255) + 114 * (n & 255) < 128000;
};
/** One part of the look of a cell, kept on the cell of the page as `data-…`. */
const look = (name: string, known: RegExp) => ({
  default: null,
  getFromDOM: (dom: HTMLElement) => {
    const value = dom.dataset[name];
    return value !== undefined && known.test(value) ? value : null;
  },
  setDOMAttr(value: unknown, attrs: Record<string, unknown>) {
    if (typeof value !== "string") return;
    attrs["data-" + name] = value;
    if (name !== "fill") return;
    attrs.style = `${attrs.style ?? ""};--paint: ${value}`;
    if (dark(value)) attrs["data-dark"] = "";
  },
});
const tables = tableNodes({
  tableGroup: "block",
  cellContent: "cell",
  // The IDs of the cells that this one covers, row by row.
  cellAttributes: {
    covered: { default: null, getFromDOM: () => null, setDOMAttr: () => {} },
    fill: look("fill", /^#[\da-f]{6}$/),
    stand: look("stand", /^(middle|bottom)$/),
    edges: look("edges", /^t?r?b?l?$/),
  },
});
export const safe = (to: string) =>
  /^(https?:\/\/|mailto:)[^\s\p{Cc}]+$/iu.test(to) && to.length < 2000;
const listOf = (item: HTMLElement) => {
  let level = 0;
  for (let up = item.parentElement; up; up = up.parentElement)
    if (/^[UO]L$/.test(up.tagName)) level++;
  const own = Number(item.parentElement?.dataset.level);
  return {
    level: Math.min(own || level || 1, 4),
    ordered: item.parentElement?.tagName === "OL",
  };
};
const nodes: Record<string, NodeSpec> = {
  doc: { content: "block+ notes?" },
  paragraph: named("p", {
    group: "block",
    content: "inline*",
    attrs: place,
    parseDOM: [{ tag: "p", getAttrs: placeOf }, { tag: "pre" }],
  }),
  heading: {
    group: "block",
    content: "inline*",
    defining: true,
    attrs: {
      id: { default: null },
      level: { default: 1 },
      numbered: { default: false },
      ...place,
    },
    parseDOM: [1, 2, 3, 4, 5, 6].map((n) => ({
      tag: "h" + n,
      getAttrs: (dom: HTMLElement) => ({
        ...placeOf(dom),
        // Inside the page, the title of the project comes first.
        level: dom.dataset.id ? n - 1 : Math.min(n, 3),
        numbered: "numbered" in dom.dataset,
      }),
    })),
    toDOM: (node) => [
      "h" + (node.attrs.level + 1),
      { ...placed(node), ...(node.attrs.numbered && { "data-numbered": "" }) },
      0,
    ],
  },
  item: {
    group: "block",
    content: "inline*",
    attrs: {
      id: { default: null },
      level: { default: 1 },
      ordered: { default: false },
      ...place,
    },
    parseDOM: [
      {
        tag: "li",
        getAttrs: (dom) => ({
          ...listOf(dom),
          ...placeOf(dom.closest<HTMLElement>(".item") ?? dom),
        }),
      },
    ],
    toDOM: (node) => [
      node.attrs.ordered ? "ol" : "ul",
      { class: "item", "data-level": node.attrs.level, ...placed(node) },
      ["li", 0],
    ],
  },
  quote: {
    ...named("blockquote", {
      group: "block",
      content: "inline*",
      attrs: place,
    }),
    parseDOM: [{ tag: "blockquote", getAttrs: placeOf }],
  },
  ...tables,
  table: {
    ...tables.table,
    attrs: {
      id: { default: null },
      bare: { default: false },
      columns: { default: "" },
    },
    parseDOM: [
      {
        tag: "table",
        getAttrs: (dom) => ({ bare: "bare" in dom.dataset }),
      },
    ],
    toDOM: (node) => {
      const widths = columnWidths(node);
      const total = widths.reduce((sum, w) => sum + (w || 2000), 0);
      const group: DOMOutputSpec = [
        "colgroup",
        ...widths.map(
          (w): DOMOutputSpec => [
            "col",
            { style: "width:" + (100 * (w || 2000)) / total + "%" },
          ],
        ),
      ];
      return [
        "table",
        node.attrs.bare ? { "data-bare": "" } : {},
        group,
        ["tbody", 0],
      ];
    },
  },
  object: {
    group: "block",
    atom: true,
    draggable: true,
    attrs: {
      id: { default: null },
      page: { default: false },
      object: {},
      xml: { default: null },
      words: { default: "" },
    },
    leafText: (node) => node.attrs.words,
    toDOM: (node) => {
      const labels: Record<string, [string, string]> = {
        equation: ["Equation", "Équation"],
        box: ["Text box", "Zone de texte"],
        drawing: ["Drawing", "Dessin"],
        embedded: ["Embedded object", "Objet incorporé"],
      };
      const [en, fr] = labels[node.attrs.object];
      return [
        "div",
        {
          ...placed(node),
          // Give Chromium a selection boundary between consecutive read-only blocks.
          contenteditable: "true",
        },
        [
          "div",
          {
            class: "word-object",
            "data-object": node.attrs.object,
            contenteditable: "false",
          },
          ["span", { lang: "en" }, en + " · Read only"],
          ["span", { lang: "fr" }, fr + " · Lecture seule"],
          ...(node.attrs.words
            ? [["div", {}, node.attrs.words] as DOMOutputSpec]
            : []),
        ],
      ];
    },
  },
  image: {
    group: "block",
    atom: true,
    draggable: true,
    attrs: {
      id: { default: null },
      align: { default: null },
      page: { default: false },
      alt: { default: "" },
      ...{ asset: {}, width: {}, height: {} },
    },
    parseDOM: [
      {
        tag: "figure[data-asset]",
        getAttrs: (dom) => {
          const { asset, size, alt } = dom.dataset;
          const [width, height] = (size ?? "").split(" ").map(Number);
          const { align, page } = placeOf(dom);
          // A picture of another window is not here.
          return /^[\da-f]{64}$/.test(asset!) && seen(asset!) && width && height
            ? { ...{ asset, width, height, align, page }, alt: alt ?? "" }
            : false;
        },
      },
    ],
    toDOM: (node) => {
      const { asset, width, height, alt } = node.attrs;
      const own = { "data-asset": asset, "data-size": `${width} ${height}` };
      return ["figure", { ...placed(node), ...own, "data-alt": alt }];
    },
  },
  contents: {
    group: "block",
    atom: true,
    attrs: { id: { default: null }, page: { default: false } },
    parseDOM: [{ tag: "nav.contents" }],
    toDOM: (node) => ["nav", { class: "contents", ...placed(node) }],
  },
  // A cell is one text for the core. Its paragraphs are lines of it, as they are of its lists.
  cell: {
    content: "line+",
    attrs: { id: { default: null }, pictures: { default: none } },
    parseDOM: [
      {
        tag: "div.inner",
        context: "table_cell/|table_header/",
        getAttrs: (dom) => ({ pictures: picturesOf(dom) }),
      },
    ],
    toDOM: ({ attrs: { id, pictures } }) => [
      "div",
      {
        class: "inner",
        "data-id": id,
        ...(pictures.length && { "data-pictures": JSON.stringify(pictures) }),
      },
      0,
    ],
  },
  line: {
    content: "inline*",
    attrs: { align: { default: null }, item: { default: null } },
    parseDOM: ["p", "li", "pre", "blockquote", "h1, h2, h3, h4, h5, h6"].map(
      (tag) => ({
        tag,
        context: "table_cell/|table_header/|cell/",
        priority: 60,
        getAttrs: (dom: HTMLElement) => {
          const own = dom.dataset.item ?? "";
          const { level, ordered } = listOf(dom);
          const list = (ordered ? "number" : "bullet") + level;
          const item = kinds.test(own) ? own : tag === "li" ? list : null;
          return { align: placeOf(dom).align, item };
        },
      }),
    ),
    toDOM: ({ attrs: { align, item } }) => [
      "p",
      {
        ...(align && { "data-align": align }),
        ...(item && { "data-item": item, "data-level": item.slice(-1) }),
      },
      0,
    ],
  },
  notes: {
    content: "note+",
    isolating: true,
    selectable: false,
    parseDOM: [{ tag: "section.notes" }],
    toDOM: () => ["section", { class: "notes", role: "doc-endnotes" }, 0],
  },
  note: {
    content: "(text | break)*",
    isolating: true,
    selectable: false,
    attrs: { id: { default: null } },
    parseDOM: [
      {
        tag: "p.note",
        priority: 60,
        getAttrs: (dom) => ({ id: dom.dataset.id }),
      },
    ],
    toDOM: (node) => [
      "p",
      { class: "note", "data-id": node.attrs.id, role: "doc-footnote" },
      0,
    ],
  },
  text: { group: "inline" },
  ref: {
    group: "inline",
    inline: true,
    atom: true,
    marks: "",
    attrs: { id: { default: null } },
    leafText: () => NOTE,
    parseDOM: [
      { tag: "sup[data-ref]", getAttrs: (dom) => ({ id: dom.dataset.ref }) },
    ],
    toDOM: (node) => [
      "sup",
      { class: "ref", "data-ref": node.attrs.id, role: "doc-noteref" },
    ],
  },
  break: {
    group: "inline",
    inline: true,
    selectable: false,
    leafText: () => BREAK,
    parseDOM: [{ tag: "br" }],
    toDOM: () => ["br"],
  },
};
const mark = (tag: string, ...rules: any[]): MarkSpec => ({
  parseDOM: [{ tag }, ...rules],
  toDOM: () => [tag, 0],
});
/** A mark with a value that the core knows too. Others are never made. */
const valued = (name: string, known: RegExp, quote = ""): MarkSpec => ({
  attrs: { to: {} },
  known,
  parseDOM: [
    {
      tag: `span[data-${name}]`,
      getAttrs: (dom) => {
        const to = dom.dataset[name]!;
        return known.test(to) && { to };
      },
    },
  ],
  toDOM: ({ attrs: { to } }) => [
    "span",
    {
      ["data-" + name]: to,
      ...(name !== "highlight" && {
        style: `--${name}: ${quote}${to}${quote}`,
      }),
    },
    0,
  ],
});
const marks: Record<string, MarkSpec> = {
  highlight: valued("highlight", /^[a-zA-Z]{3,11}$/),
  color: valued("color", /^#[0-9a-f]{6}$/),
  size: valued("size", /^([2-9]|[1-9]\d|[1-3]\d\d|400)$/),
  font: valued("font", /^[^\p{Cc}"'\\;:{}<>,]{1,60}$/u, '"'),
  code: mark("code"),
  // Some pages use <b> for text that is not bold.
  strong: {
    ...mark("strong"),
    parseDOM: [
      { tag: "strong" },
      {
        tag: "b",
        getAttrs: (dom) =>
          /^(normal|400)$/.test(dom.style.fontWeight) ? false : null,
      },
      {
        style: "font-weight",
        getAttrs: (value) =>
          /^(bold(er)?|[6-9]\d\d)$/.test(value as string) && null,
      },
    ],
  },
  em: mark("em", { tag: "i" }, { style: "font-style=italic" }),
  underline: mark("u", { style: "text-decoration=underline" }),
  strike: mark("s", { tag: "del" }, { style: "text-decoration=line-through" }),
  super: { ...mark("sup"), parseDOM: [{ tag: "sup:not([data-ref])" }] },
  sub: { ...mark("sub"), excludes: "super sub" },
  // The letters stay as they were typed.
  caps: {
    parseDOM: [
      { tag: "span[data-caps]" },
      { style: "text-transform=uppercase" },
    ],
    toDOM: () => ["span", { "data-caps": "" }, 0],
  },
  smallcaps: {
    excludes: "caps smallcaps",
    parseDOM: [
      { tag: "span[data-smallcaps]" },
      { style: "font-variant=small-caps" },
      { style: "font-variant-caps=small-caps" },
    ],
    toDOM: () => ["span", { "data-smallcaps": "" }, 0],
  },
  link: {
    attrs: { to: {} },
    inclusive: false,
    parseDOM: [
      {
        tag: "a[href]",
        getAttrs: (dom) => {
          const to = dom.getAttribute("href")!;
          return safe(to) && { to };
        },
      },
    ],
    toDOM: ({ attrs }) => [
      "a",
      { href: attrs.to, target: "_blank", rel: "noopener noreferrer" },
      0,
    ],
  },
};
export const schema = new Schema({ nodes, marks });
const type = schema.nodes;
/** The marks that say how text looks. A link says where it goes. */
const looks = Object.values(schema.marks).filter((m) => m.name !== "link");

const bytes = new Uint8Array(8);
export const fresh = () =>
  [...crypto.getRandomValues(bytes)]
    .map((n) => n.toString(16).padStart(2, "0"))
    .join("");
/** The core keeps one line for each block, so nothing else may end one. */
const clean = (text: string) => text.replace(/[\n\r\0\ufffc\u2028]/g, " ");

function inline(runs: Run[] = [], notes: Node[]): Node[] {
  return runs.flatMap((run) => {
    if (!Array.isArray(run)) {
      const { id, runs } = run.note;
      notes.push(type.note.create({ id }, inline(runs, notes)));
      return type.ref.create({ id });
    }
    const [text, ...all] = run;
    // Only a cell has paragraphs of its own.
    const names = all.filter((name) => !name.startsWith("para:"));
    const with_ = names.map((name) => {
      const [, kind, to] = /^(\w+):(.*)$/s.exec(name) ?? [];
      return kind ? schema.mark(kind, { to }) : schema.mark(name);
    });
    return text
      .split(BREAK)
      .flatMap((part, i) => [
        ...(i ? [type.break.create(null, null, with_)] : []),
        ...(part ? [schema.text(part, with_)] : []),
      ]);
  });
}
type Line = { item: string | null; align: string | null; runs: Run[] };
/** The paragraphs of a cell. The break before each one says what it is. */
function linesOf({ runs = [], item, align }: Block): Line[] {
  const lines: Line[] = [
    { item: item ?? null, align: align ?? null, runs: [] },
  ];
  for (const run of runs) {
    const start =
      Array.isArray(run) && run.find((name) => name.startsWith("para:"));
    if (!start) {
      lines.at(-1)!.runs.push(run);
      continue;
    }
    const [, kind, way] = start.split(":");
    const line = {
      item: kinds.test(kind) ? kind : null,
      align: way === "start" ? null : (way ?? align ?? null),
    };
    for (const _ of run[0]) lines.push({ ...line, runs: [] });
  }
  return lines;
}
const itemOf = (item: string) => {
  const kind = item.slice(0, -1);
  return {
    kind: "item",
    level: Number(item.slice(-1)),
    ordered: kind !== "bullet",
    ...((kind === "letter" || kind === "roman") && {
      form: kind as Layout["form"],
    }),
  };
};
/** What a cell says, as blocks outside a table. */
export const apart = (cell: Block): Block[] =>
  linesOf(cell).map(({ item, align, runs }, i) => ({
    id: `${cell.id} ${i}`,
    ...(item ? itemOf(item) : { kind: "paragraph" }),
    ...(align && { align }),
    runs,
  }));

export function toDocument(blocks: Block[]): Node {
  const notes: Node[] = [];
  const all = blocks.map((block) => {
    const { id, kind, runs, rows, level, numbered, ordered } = block;
    if (rows)
      return type.table.create(
        { id, bare: !!block.bare },
        rows.map((row, r) =>
          type.table_row.create(
            null,
            row.flatMap((cell, c) => {
              if (cell.join) return [];
              let [colspan, rowspan] = [1, 1];
              while (row[c + colspan]?.join === "left") colspan++;
              while (rows[r + rowspan]?.[c].join === "up") rowspan++;
              const all = rows
                .slice(r, r + rowspan)
                .flatMap((row) => row.slice(c, c + colspan));
              const covered = all.slice(1).map((cell) => cell.id);
              const values = row
                .slice(c, c + colspan)
                .map((cell) => cell.column ?? 0);
              const spans = {
                colspan,
                rowspan,
                covered,
                colwidth: values.some(Boolean) ? values : null,
                fill: cell.fill ?? null,
                stand: cell.stand ?? null,
                edges: cell.edges ?? null,
              };
              const kind = cell.header ? type.table_header : type.table_cell;
              const content = linesOf(cell).map(({ runs, ...attrs }) =>
                type.line.create(attrs, inline(runs, notes)),
              );
              return kind.create(spans, type.cell.create(cell, content));
            }),
          ),
        ),
      );
    if (kind === "contents")
      return type.contents.create({ id, page: !!block.page });
    if (kind === "object")
      return type.object.create({
        id,
        object: block.object,
        xml: block.xml,
        page: !!block.page,
        words: runs?.map((r) => (Array.isArray(r) ? r[0] : "")).join("") ?? "",
      });
    if (kind === "image")
      return type.image.create({ ...block, id, alt: block.alt ?? "" });
    const attrs = {
      ...layoutOf(block),
      ...{ id, level, page: !!block.page },
      ...{ numbered: !!numbered, ordered: !!ordered },
    };
    return type[kind].create(attrs, inline(runs, notes));
  });
  if (notes.length) all.push(type.notes.create(null, notes));
  return type.doc.create(null, all);
}

const nameOf = (mark: Mark) =>
  mark.type.name + (mark.attrs.to === undefined ? "" : ":" + mark.attrs.to);
function runsOf(node: Node, bodies: Map<string, Node>): Run[] {
  const runs: Run[] = [];
  let last = "";
  node.forEach((child) => {
    if (child.type === type.ref) {
      const { id } = child.attrs;
      const body = bodies.get(id);
      const note = { id, kind: "note", runs: body ? runsOf(body, bodies) : [] };
      runs.push({ note });
      last = "";
      return;
    }
    const text = child.isText ? clean(child.text!) : BREAK;
    const names = child.marks.map(nameOf);
    const key = "=" + names.join("\n");
    if (key === last) (runs.at(-1) as string[])[0] += text;
    else runs.push([text, ...names]);
    last = key;
  });
  return runs;
}
export const bodiesOf = (doc: Node) => {
  const bodies = new Map<string, Node>();
  if (doc.lastChild!.type === type.notes)
    doc.lastChild!.forEach((note) => bodies.set(note.attrs.id, note));
  return bodies;
};
function toBlock(node: Node, bodies: Map<string, Node>): Block {
  const { id, level, numbered, ordered } = node.attrs;
  if (node.type === type.table) {
    const { map, width, height } = TableMap.get(node);
    const rows = Array.from({ length: height }, (_, r) =>
      Array.from({ length: width }, (_, c): Block => {
        const at = map[r * width + c];
        const cell = node.nodeAt(at)!;
        const first = map.indexOf(at);
        const [top, left] = [Math.floor(first / width), first % width];
        const column = cell.attrs.colwidth?.[c - left];
        const header = {
          ...(cell.type === type.table_header && { header: true }),
          ...(column && { column }),
        };
        const inner = cell.firstChild!;
        const { fill, stand, edges } = cell.attrs;
        const { item, align } = inner.firstChild!.attrs;
        if (r === top && c === left)
          return {
            id: inner.attrs.id,
            kind: "cell",
            ...header,
            ...(align && { align }),
            ...(item && { item }),
            ...(fill && { fill }),
            ...(stand && { stand }),
            ...(edges !== null && { edges }),
            ...(inner.attrs.pictures.length && {
              pictures: inner.attrs.pictures,
            }),
            runs: inner.children.flatMap((line, i): Run[] => {
              const { attrs } = line;
              const way =
                attrs.align === align ? "" : ":" + (attrs.align ?? "start");
              const start = `para:${attrs.item ?? "text"}${way}`;
              return [
                ...(i ? [[BREAK, start] as Run] : []),
                ...runsOf(line, bodies),
              ];
            }),
          };
        const { covered, colspan } = cell.attrs;
        return {
          id: covered[(r - top) * colspan + c - left - 1],
          kind: "cell",
          ...header,
          join: c > left ? "left" : "up",
          runs: [],
        };
      }),
    );
    return { id, kind: "table", ...(node.attrs.bare && { bare: true }), rows };
  }
  if (node.type === type.object) {
    const { object, xml, words, page } = node.attrs;
    return {
      id,
      kind: "object",
      object,
      ...(xml && { xml }),
      ...(page && { page }),
      runs: words ? [[words]] : [],
    };
  }
  const { asset, width, height, alt } = node.attrs;
  return {
    id,
    kind: node.type.name,
    ...(asset && { asset, width, height, ...(alt && { alt }) }),
    ...(level && { level }),
    ...(numbered && { numbered }),
    ...(ordered && { ordered }),
    ...layoutOf(node.attrs),
    runs: runsOf(node, bodies),
  };
}

// ---- identities ----

const hasRef = (() => {
  const known = new WeakMap<Node, boolean>();
  return (node: Node) => {
    let found = known.get(node);
    if (found === undefined) {
      found = false;
      node.descendants((n) => ((found ||= n.type === type.ref), !found));
      known.set(node, found);
    }
    return found;
  };
})();

/** Something done beside the text, and the requests that take it back and do it again. */
export type Beside = { kind: "comment" | "page"; undo: object; redo: object };
/**
 * A comment or the page setup is not in the text, but it is undone in turn with the typing. This
 * step keeps its place among the others. It changes no text.
 */
class BesideStep extends Step {
  constructor(
    readonly kind: Beside["kind"],
    /** What to ask of the core when this step is applied again. */
    readonly request: object,
    readonly back: object,
  ) {
    super();
  }
  apply(doc: Node) {
    return StepResult.ok(doc);
  }
  invert() {
    return new BesideStep(this.kind, this.back, this.request);
  }
  map() {
    return this;
  }
  toJSON() {
    return { stepType: "beside" };
  }
}

// A closed text replacement inside one textblock cannot add or move IDs.
// Keep the full pass for structural edits, references and the footnote bodies.
function textOnly(tr: Transaction) {
  const [step] = tr.steps;
  if (
    tr.steps.length !== 1 ||
    !(step instanceof ReplaceStep) ||
    step.slice.openStart ||
    step.slice.openEnd
  )
    return false;
  const from = tr.before.resolve(step.from);
  if (
    !from.parent.isTextblock ||
    from.parent.type === type.note ||
    !from.sameParent(tr.before.resolve(step.to))
  )
    return false;
  return (
    !hasRef(from.parent) &&
    step.slice.content.content.every((node) => node.isText)
  );
}

/**
 * Every block has one ID, and no two share it. The first holder keeps it, so a split keeps the ID
 * on the first part. Each footnote has its text at the end, in the order of the references.
 */
const identities = () => {
  // The last text of each footnote, for one that is cut and then pasted.
  const known = new Map<string, Fragment>();
  return new Plugin({
    appendTransaction(transactions, _, state) {
      if (!transactions.some((tr) => tr.docChanged && !textOnly(tr)))
        return null;
      const seen = new Set<string>();
      const refs: string[] = [];
      const { tr } = state;
      const bodies = bodiesOf(state.doc);
      for (const [id, body] of bodies) known.set(id, body.content);
      state.doc.descendants((node, pos) => {
        if (node.type === type.notes) return false;
        // The table owns the colgroup, so a change in a cell must redraw it.
        if (node.type === type.table) {
          const widths = columnWidths(node);
          const columns = widths.some(Boolean) ? widths.join() : "";
          if (node.attrs.columns !== columns)
            tr.setNodeAttribute(pos, "columns", columns);
        }
        if ("covered" in node.attrs) {
          // Each place of the table has an ID, also under a joined cell.
          const { colspan, rowspan, covered } = node.attrs;
          const old: string[] = covered ?? [];
          const all = Array.from({ length: colspan * rowspan - 1 }, (_, i) =>
            old[i] && !seen.has(old[i]) ? old[i] : fresh(),
          );
          for (const id of all) seen.add(id);
          if (all.join() !== old.join())
            tr.setNodeAttribute(pos, "covered", all);
        }
        if (node.type.spec.attrs && "id" in node.type.spec.attrs) {
          let { id } = node.attrs;
          if (!id || seen.has(id)) {
            const text = known.get(id);
            id = fresh();
            if (text) known.set(id, text);
            // The page starts once, before the first part.
            if (node.attrs.page) tr.setNodeAttribute(pos, "page", false);
            tr.setNodeAttribute(pos, "id", id);
          }
          seen.add(id);
          if (node.type === type.ref) refs.push(id);
        }
        return !node.isTextblock || hasRef(node);
      });
      if ([...bodies.keys()].join() !== refs.join()) {
        const notes = refs.map(
          (id) => bodies.get(id) ?? type.note.create({ id }, known.get(id)),
        );
        const last = state.doc.lastChild!;
        const end = state.doc.content.size;
        const start = last.type === type.notes ? end - last.nodeSize : end;
        const next = notes.length ? type.notes.create(null, notes) : [];
        tr.replaceWith(start, end, next);
      }
      return tr.docChanged ? tr : null;
    },
    props: {
      // Pasted blocks never keep the ID they were copied with, even if the original was cut.
      transformPasted(slice) {
        const strip = (fragment: Fragment): Fragment => {
          const nodes: Node[] = [];
          fragment.forEach((node) => {
            if (node.type === type.notes || node.type === type.note) {
              node.descendants((note) => {
                if (note.type === type.note)
                  known.set(note.attrs.id, note.content);
              });
              return;
            }
            if (node.isText) return void nodes.push(node);
            const { attrs } = node;
            // A pasted reference has to find its text again.
            const id = node.type === type.ref ? attrs.id : null;
            const again = "id" in attrs ? { ...attrs, id } : attrs;
            nodes.push(
              node.type.create(again, strip(node.content), node.marks),
            );
          });
          return Fragment.from(nodes);
        };
        const content = strip(slice.content);
        const cut = content.childCount < slice.content.childCount;
        return new Slice(content, slice.openStart, cut ? 0 : slice.openEnd);
      },
      handlePaste(view, _, slice) {
        const { $from } = view.state.selection;
        if ($from.parent.type === type.line) {
          // Pasted blocks become paragraphs of the cell.
          const lines: Node[] = [];
          slice.content.descendants((node) => {
            if (!node.isTextblock) return !node.isInline;
            const { align, item } = node.attrs;
            const own = node.type === type.item ? styleOf(node) : "";
            const list = own === "clause" ? "number" : own;
            const attrs = {
              align,
              item: list ? list + node.attrs.level : (item ?? null),
            };
            lines.push(type.line.create(attrs, node.content));
            return false;
          });
          const [open, close] = [slice.openStart, slice.openEnd].map(Boolean);
          const whole = lines.length
            ? new Slice(
                Fragment.from(lines),
                // One line joins the text around it.
                Number(open || lines.length === 1),
                Number(close || lines.length === 1),
              )
            : slice;
          view.dispatch(view.state.tr.replaceSelection(whole).scrollIntoView());
          return true;
        }
        if ($from.parent.type !== type.note) return false;
        // A footnote holds one text, so pasted blocks become lines of it.
        const parts: Node[] = [];
        slice.content.descendants((node) => {
          if (!node.isTextblock && !node.isInline) return true;
          if (node.isTextblock && parts.length) parts.push(type.break.create());
          const inner = node.isTextblock ? node.children : [node];
          parts.push(...inner.filter((n) => n.type !== type.ref));
          return false;
        });
        view.dispatch(
          view.state.tr
            .replaceSelection(new Slice(Fragment.from(parts), 0, 0))
            .scrollIntoView(),
        );
        return true;
      },
    },
  });
};

/** Make pasted pages fit: one text for each cell and item, and no pictures of others. */
function tidy(html: string, lost: () => void) {
  const page = new DOMParser().parseFromString(html, "text/html");
  const pictures = page.querySelectorAll(
    "img, svg, video, canvas, table figure[data-asset]",
  );
  if (pictures.length) lost();
  for (const node of [
    ...pictures,
    ...page.querySelectorAll("style, script, title"),
  ])
    node.remove();
  for (const cell of page.querySelectorAll("td, th")) {
    cell.removeAttribute("colspan");
    cell.removeAttribute("rowspan");
  }
  for (const part of page.querySelectorAll("li p")) {
    if (part.previousSibling && part.textContent)
      part.before(page.createElement("br"));
    part.replaceWith(...part.childNodes);
  }
  return page.body.innerHTML;
}

/**
 * ProseMirror looks through all marks for each block, which is too slow with many of both. Here,
 * marks stand on whole blocks or inside one, so the marks of a block are found by its place.
 */
function quick(set: DecorationSet) {
  const { children } = set as unknown as {
    children: (number | DecorationSet)[];
  };
  if (set === DecorationSet.empty || Object.hasOwn(set, "forChild")) return set;
  const at = new Map<number, DecorationSet>();
  for (let i = 0; i < children.length; i += 3)
    at.set(children[i] as number, children[i + 2] as DecorationSet);
  const forChild = (offset: number) => at.get(offset) ?? DecorationSet.empty;
  return Object.assign(set, { forChild });
}

// ---- numbers ----

/** Articles, clauses, numbered lists and footnotes count by themselves. */
type Numbered = { pos: number; size: number; n: string; id: string };
/** The numbers in the cells of a table. Each cell counts for itself. */
const listsByTable = new WeakMap<
  Node,
  { at: number; line: Node; n: string }[]
>();
function listed(table: Node) {
  let found = listsByTable.get(table);
  if (found) return found;
  found = [];
  table.descendants((cell, pos) => {
    if (cell.type !== type.cell) return true;
    const next = counter();
    cell.forEach((line, at) => {
      const { item } = line.attrs;
      const label = next(item ? itemOf(item) : { kind: "paragraph" });
      if (label) found!.push({ at: pos + 1 + at, line, n: label.text });
    });
    return false;
  });
  listsByTable.set(table, found);
  return found;
}
// ProseMirror documents are immutable. The toolbar, labels and contents share a pass.
const labelsByDoc = new WeakMap<Node, Numbered[]>();
export function numbersOf(doc: Node) {
  const cached = labelsByDoc.get(doc);
  if (cached) return cached;
  const found: Numbered[] = [];
  const next = counter();
  let notes = 0;
  const add = (node: Node, pos: number, n: string) =>
    found.push({ pos, size: node.nodeSize, n, id: node.attrs.id });
  doc.forEach((node, pos) => {
    const { level, numbered, ordered, form } = node.attrs;
    const label = next({
      kind: node.type.name,
      level,
      numbered,
      ordered,
      form,
    });
    if (label) add(node, pos, label.text);
    if (node.type === type.table)
      for (const { at, line, n } of listed(node)) add(line, pos + 1 + at, n);
    if (node.type === type.notes)
      node.forEach((note, at, i) => add(note, pos + 1 + at, String(i + 1)));
    if (hasRef(node))
      node.descendants((ref, at) => {
        if (ref.type === type.ref) add(ref, pos + 1 + at, String(++notes));
      });
  });
  labelsByDoc.set(doc, found);
  return found;
}
type Heading = {
  index: number;
  id: string;
  level: number;
  label: string;
  text: string;
};
export function headingsOf(doc: Node): Heading[] {
  const labels = new Map(numbersOf(doc).map(({ pos, n }) => [pos, n]));
  const found: Heading[] = [];
  doc.forEach((node, pos, index) => {
    if (node.type !== type.heading) return;
    const { id, level } = node.attrs;
    const text = node.textBetween(0, node.content.size, "", " ").trim();
    found.push({ index, id, level, label: labels.get(pos) ?? "", text });
  });
  return found;
}
/** A table of contents is drawn from the headings, and follows them as they change. */
const contents = new Plugin({
  view(view) {
    let last: Heading[] | undefined;
    let nodes = "";
    const draw = () => {
      const places = view.dom.querySelectorAll<HTMLElement>("nav.contents");
      if (!places.length) return void (last = undefined);
      const all = headingsOf(view.state.doc);
      const key = JSON.stringify(all);
      const least = Math.min(...all.map(({ level }) => level));
      for (const place of places) {
        if (last && nodes === key && place.childElementCount) continue;
        place.replaceChildren(
          ...all.map(({ id, level, label, text }) => {
            const line = document.createElement("a");
            line.dataset.to = id;
            line.dataset.level = String(level - least + 1);
            line.textContent = label ? `${label} \u2002${text}` : text;
            return line;
          }),
        );
      }
      [last, nodes] = [all, key];
    };
    draw();
    return { update: draw };
  },
  props: {
    nodeViews: {
      contents: (node) => {
        const dom = document.createElement("nav");
        dom.className = "contents";
        dom.contentEditable = "false";
        const set = (node: Node) => {
          for (const [name, value] of Object.entries(placed(node)))
            dom.setAttribute(name, value as string);
          if (!node.attrs.page) dom.removeAttribute("data-page");
        };
        set(node);
        return {
          dom,
          ignoreMutation: () => true,
          update: (next) => next.type === type.contents && (set(next), true),
        };
      },
    },
    handleDOMEvents: {
      click(view, event) {
        const line = (event.target as Element).closest<HTMLElement>(
          "nav.contents a",
        );
        const to = line?.dataset.to;
        if (!to) return false;
        view.dom
          .querySelector(`[data-id="${to}"]`)
          ?.scrollIntoView({ block: "center" });
        return true;
      },
    },
  },
});
/** How large a picture can be, and the words on its button. */
let widest = 9071;
let settings = "";
export const setPictures = (width: number, words: string) =>
  void ([widest, settings] = [width, words]);
const pictureView: NodeViewConstructor = (first, view, getPos) => {
  let node = first;
  const dom = document.createElement("figure");
  const image = document.createElement("img");
  image.draggable = false;
  const grip = document.createElement("i");
  const button = document.createElement("button");
  button.type = "button";
  button.tabIndex = -1;
  button.textContent = "⋯";
  button.onclick = () => {
    const { tr, doc } = view.state;
    view.dispatch(tr.setSelection(NodeSelection.create(doc, getPos()!)));
    view.dom.dispatchEvent(new CustomEvent("picture"));
  };
  dom.append(image, grip, button);
  const size = (width: number) => dom.style.setProperty("--wide", pt(width));
  let asset = "";
  const set = () => {
    const { attrs } = node;
    for (const name of [...dom.getAttributeNames()])
      if (!["class", "style", "draggable"].includes(name))
        dom.removeAttribute(name);
    for (const [name, value] of Object.entries(placed(node)))
      dom.setAttribute(name, value as string);
    size(attrs.width);
    dom.style.setProperty("--ratio", String(attrs.width / attrs.height));
    image.alt = attrs.alt;
    button.title = settings;
    button.setAttribute("aria-label", settings);
    if (asset === attrs.asset) return;
    asset = attrs.asset;
    void source(asset).then((url) => {
      if (url && asset === attrs.asset) image.src = url;
    });
  };
  set();
  grip.onpointerdown = (event) => {
    if (!view.editable) return;
    event.preventDefault();
    event.stopPropagation();
    grip.setPointerCapture(event.pointerId);
    const from = image.getBoundingClientRect();
    const { width, height } = node.attrs;
    // In the middle, both sides move.
    const both = node.attrs.align === "center" ? 2 : 1;
    const back = node.attrs.align === "end" ? -1 : 1;
    let next = width;
    grip.onpointermove = ({ clientX }) => {
      const wide = from.width + (clientX - event.clientX) * both * back;
      next = Math.round((wide / from.width) * Math.min(width, widest));
      next = Math.min(Math.max(next, 200), widest);
      size(next);
    };
    grip.onpointerup = () => {
      grip.onpointermove = grip.onpointerup = null;
      if (next === width) return;
      const { tr } = view.state;
      const sides = {
        width: next,
        height: Math.round((height * next) / width),
      };
      const pos = getPos()!;
      tr.setNodeMarkup(pos, null, { ...node.attrs, ...sides });
      tr.setSelection(NodeSelection.create(tr.doc, pos));
      // Undo takes back one size at a time.
      view.dispatch(closeHistory(tr));
    };
  };
  return {
    dom,
    ignoreMutation: () => true,
    stopEvent: ({ target }) => target === grip || target === button,
    update(next) {
      if (next.type !== type.image) return false;
      node = next;
      set();
      return true;
    },
  };
};
/** The pictures of a cell stand above its words, and are no part of the text. */
const cellView: NodeViewConstructor = (first, view, getPos) => {
  let node = first;
  const words = document.createElement("div");
  words.className = "inner";
  words.dataset.id = node.attrs.id;
  const all = node.attrs.pictures as Picture[];
  // The pictures stand like the first line below them.
  const way = (node: Node) => (node.firstChild!.attrs.align as string) ?? "";
  const update = (next: Node) => {
    const same =
      next.type === node.type &&
      next.attrs.id === node.attrs.id &&
      next.attrs.pictures === node.attrs.pictures &&
      (!all.length || way(next) === way(node));
    if (same) node = next;
    return same;
  };
  if (!all.length) return { dom: words, contentDOM: words, update };
  const dom = document.createElement("div");
  const above = document.createElement("div");
  above.contentEditable = "false";
  above.className = "pictures";
  const open = (at: number) => {
    if (!view.editable) return;
    const { tr, doc } = view.state;
    const end = getPos()! + 1 + node.content.size;
    view.dispatch(tr.setSelection(Selection.near(doc.resolve(end), -1)));
    view.dom.dispatchEvent(new CustomEvent("picture", { detail: at }));
  };
  for (const [at, { asset, width, height, alt = "" }] of all.entries()) {
    const figure = document.createElement("figure");
    if (way(node)) figure.dataset.align = way(node);
    figure.style.setProperty("--wide", pt(width));
    figure.style.setProperty("--ratio", String(width / height));
    const image = document.createElement("img");
    image.draggable = false;
    image.alt = alt;
    const button = document.createElement("button");
    button.type = "button";
    button.tabIndex = -1;
    button.textContent = "⋯";
    button.title = settings;
    button.setAttribute("aria-label", settings);
    button.onclick = () => open(at);
    image.ondblclick = () => open(at);
    figure.append(image, button);
    above.append(figure);
    void source(asset).then((url) => url && (image.src = url));
  }
  dom.append(above, words);
  return {
    dom,
    contentDOM: words,
    update,
    ignoreMutation: (change) =>
      change.type !== "selection" && !words.contains(change.target),
    stopEvent: ({ target }) => (target as Element).closest?.("button") !== null,
  };
};
const pictures = new Plugin({
  props: { nodeViews: { image: pictureView, cell: cellView } },
});
/** The cell around the caret, and where it starts. */
function cellAt({ selection }: EditorState) {
  const { $head } = selection;
  for (let depth = $head.depth; depth > 0; depth--) {
    const node = $head.node(depth);
    if (node.type === type.cell) return { node, pos: $head.before(depth) };
  }
}

const numbers = new Plugin<{ key: string; set: DecorationSet }>({
  state: {
    init: (_, { doc }) => numbered(doc),
    apply(tr, now) {
      if (!tr.docChanged) return now;
      const found = numbersOf(tr.doc);
      // Most typing changes no number, and moving the old marks is quicker.
      if (keyOf(tr.doc, found) !== now.key) return numbered(tr.doc, found);
      const set = now.set.map(tr.mapping, tr.doc);
      // A block that moved or changed style has lost its mark.
      const whole =
        set.find().length === found.length + Number(isBlank(tr.doc));
      return whole ? { key: now.key, set } : numbered(tr.doc, found);
    },
  },
  props: {
    decorations(state) {
      return quick(this.getState(state)!.set);
    },
  },
});
const isBlank = (doc: Node) =>
  doc.childCount === 1 && doc.firstChild!.content.size === 0;
const keyOf = (doc: Node, found: ReturnType<typeof numbersOf>) =>
  isBlank(doc) + found.map(({ id, n }) => id + n).join();
function numbered(doc: Node, found = numbersOf(doc)) {
  const marks = found.map(({ pos, size, n }) => {
    const node = doc.nodeAt(pos)!.type;
    const label = node === type.ref && { "aria-label": n };
    return Decoration.node(pos, pos + size, { "data-n": n, ...label });
  });
  if (isBlank(doc))
    marks.push(Decoration.node(0, doc.content.size, { class: "blank" }));
  return { key: keyOf(doc, found), set: DecorationSet.create(doc, marks) };
}

// ---- what was typed since the last commit ----

const typed = new PluginKey<DecorationSet>("typed");
const tracked = new Plugin({
  key: typed,
  state: {
    init: () => DecorationSet.empty,
    apply: (tr, set) => tr.getMeta(typed) ?? set.map(tr.mapping, tr.doc),
  },
  props: {
    decorations: (state) => quick(typed.getState(state)!),
  },
});
/** The passage that a point is about, while the pane beside the text shows it. */
const pointing = new PluginKey<DecorationSet>("pointed");
const pointer = new Plugin({
  key: pointing,
  state: {
    init: () => DecorationSet.empty,
    apply: (tr, set) => tr.getMeta(pointing) ?? set.map(tr.mapping, tr.doc),
  },
  props: {
    decorations: (state) => quick(pointing.getState(state)!),
  },
});
function marksOf(doc: Node, changes: Change[], words: boolean, moved: string) {
  const at = new Map<string, { pos: number; node: Node; end: number }>();
  doc.forEach((top, start) => {
    const end = start + top.nodeSize;
    if (top.attrs.id) at.set(top.attrs.id, { pos: start, node: top, end });
    if (top.isTextblock) return;
    top.descendants((node, pos) => {
      if (node.attrs.id)
        at.set(node.attrs.id, { pos: start + 1 + pos, node, end });
      return !node.isTextblock;
    });
  });
  const found: Decoration[] = [];
  const gone = (tag: string, text: string) => () => {
    const node = document.createElement(tag);
    const old = document.createElement("del");
    old.textContent = readable(text);
    node.append(old);
    node.className = "gone";
    node.contentEditable = "false";
    return node;
  };
  for (const change of changes) {
    const place = at.get(change.id);
    if (!place) {
      const text = change.runs[0]?.[1];
      const after = change.after ? at.get(change.after)?.end : 0;
      if (words && text && after !== undefined)
        found.push(
          Decoration.widget(after, gone("div", text), {
            side: -1,
            key: change.id,
          }),
        );
      continue;
    }
    const { pos, node } = place;
    found.push(
      Decoration.node(pos, pos + node.nodeSize, {
        class: "changed",
        ...(words && change.moved && { "data-moved": moved }),
      }),
    );
    if (!words || !holds(node)) continue;
    let count = 0;
    for (const [kind, text] of change.runs) {
      const here = pos + 1 + offsetIn(node, count);
      if (kind === "del") {
        const key = `${change.id} ${here} ${text}`;
        found.push(
          Decoration.widget(here, gone("span", text), { side: -1, key }),
        );
        continue;
      }
      if (kind === "ins" && text)
        found.push(
          Decoration.inline(
            here,
            pos + 1 + offsetIn(node, count + text.length),
            { nodeName: "ins" },
          ),
        );
      count += text.length;
    }
  }
  return DecorationSet.create(doc, found);
}

// ---- comments ----

/** Whether the core knows this node as one text: a paragraph, a cell or a footnote. */
export const holds = (node: Node) =>
  node.type === type.cell || (node.isTextblock && node.type !== type.line);
/** The place in a text after so many letters, as `said` has them. */
export function offsetIn(node: Node, letters: number) {
  if (node.type !== type.cell) return letters;
  let at = 0;
  for (const line of node.children) {
    const { size } = line.content;
    if (letters <= size || line === node.lastChild)
      return at + 1 + Math.min(letters, size);
    letters -= size + 1;
    at += line.nodeSize;
  }
  return at;
}
/** The core counts characters. A note and a line break are one each. */
const long = (node: Node) => (node.isText ? [...node.text!].length : 1);
/** The place in a block after so many characters. */
function placeAt(block: Node, chars: number): number {
  let pos = 0;
  if (block.type === type.cell) {
    for (const line of block.children) {
      const size = charsIn(line, 0, line.content.size);
      if (chars <= size || line === block.lastChild)
        return pos + 1 + placeAt(line, chars);
      chars -= size + 1;
      pos += line.nodeSize;
    }
    return pos;
  }
  for (const node of block.children) {
    if (chars <= 0) break;
    const size = long(node);
    if (chars < size)
      return pos + [...node.text!].slice(0, chars).join("").length;
    chars -= size;
    pos += node.nodeSize;
  }
  return pos;
}
const charsIn = (block: Node, from: number, to: number) => {
  let count = 0;
  block.nodesBetween(from, to, (node, pos) => {
    // The start of a line in a cell is a character, but for the first one.
    if (node.type === type.line) return void (count += Number(pos > from));
    if (!node.isText) return void count++;
    const part = node.text!.slice(Math.max(from - pos, 0), to - pos);
    count += [...part].length;
  });
  return count;
};
export const said = (node: Node, from: number, to: number) =>
  node.textBetween(from, to, BREAK, (n) =>
    n.type === type.break ? BREAK : NOTE,
  );
/** Put words here, with a paragraph for each line in a cell, and a line break elsewhere. */
export function put(
  tr: Transaction,
  from: number,
  to: number,
  words: string,
  marks: readonly Mark[] = [],
) {
  const { parent } = tr.doc.resolve(from);
  const parts = words.split(BREAK);
  const text = (part: string) => (part ? [schema.text(part, marks)] : []);
  if (parent.type !== type.line || parts.length < 2)
    return tr.replaceWith(
      from,
      to,
      parts.flatMap((part, i) => [
        ...(i ? [type.break.create()] : []),
        ...text(part),
      ]),
    );
  const lines = parts.map((part) => type.line.create(parent.attrs, text(part)));
  return tr.replace(from, to, new Slice(Fragment.from(lines), 1, 1));
}

const noted = new PluginKey<DecorationSet>("noted");
const talking = new Plugin({
  key: noted,
  state: {
    init: () => DecorationSet.empty,
    apply: (tr, set) => tr.getMeta(noted) ?? set.map(tr.mapping, tr.doc),
  },
  props: { decorations: (state) => quick(noted.getState(state)!) },
});
/** What a new comment is about, while it is written. */
const held = new PluginKey<{ from: number; to: number } | null>("held");
const holding = new Plugin({
  key: held,
  state: {
    init: () => null as { from: number; to: number } | null,
    apply(tr, now) {
      const next = tr.getMeta(held);
      if (next !== undefined) return next;
      const { mapping } = tr;
      return (
        now && { from: mapping.map(now.from, 1), to: mapping.map(now.to, -1) }
      );
    },
  },
  props: {
    decorations(state) {
      const now = held.getState(state);
      if (!now || now.from >= now.to) return;
      const { from, to } = now;
      const node = state.doc.nodeAt(from);
      const mark = { class: "held" };
      return DecorationSet.create(state.doc, [
        node?.type === type.image || node?.type === type.object
          ? Decoration.node(from, to, mark)
          : Decoration.inline(from, to, mark),
      ]);
    },
  },
});
function talkOf(doc: Node, threads: Thread[], chosen: string) {
  const places = new Map<string, [Thread, Spot, boolean][]>();
  for (const thread of threads) {
    const mine = thread.id === chosen;
    if (thread.state !== "open" && !mine) continue;
    thread.places.forEach((spot, i) => {
      const last = i === thread.places.length - 1;
      const all = places.get(spot.block) ?? [];
      places.set(spot.block, [...all, [thread, spot, last]]);
    });
  }
  const found: Decoration[] = [];
  doc.descendants((node, pos) => {
    for (const [thread, spot, last] of places.get(node.attrs.id) ?? []) {
      const open = thread.state === "open";
      const proposal = open && thread.instead !== undefined;
      const mark = {
        class: [
          "noted",
          proposal && "proposed",
          thread.id === chosen && "chosen",
        ]
          .filter(Boolean)
          .join(" "),
        "data-thread": thread.id,
      };
      if (!holds(node)) {
        found.push(Decoration.node(pos, pos + node.nodeSize, mark));
        continue;
      }
      const [from, to] = [spot.from, spot.to].map(
        (chars) => pos + 1 + placeAt(node, chars),
      );
      if (from < to) found.push(Decoration.inline(from, to, mark));
      if (!last || (from < to && !proposal)) continue;
      // A caret has no words to mark, and new words are not in the text yet.
      const words = proposal ? thread.instead! : "";
      if (proposal && !words) continue;
      const draw = () => {
        const sign = document.createElement(proposal ? "ins" : "i");
        sign.className = mark.class;
        sign.dataset.thread = thread.id;
        sign.textContent = readable(words);
        sign.contentEditable = "false";
        return sign;
      };
      const key = `${thread.id} ${words} ${mark.class}`;
      found.push(Decoration.widget(to, draw, { side: 1, key }));
    }
    return !node.isTextblock;
  });
  return DecorationSet.create(doc, found);
}

/** The words of each paragraph, kept while it does not change. */
const counts = new WeakMap<Node, number>();
function wordsIn(text: string) {
  // A hyphen or an apostrophe holds a word together, as in Word.
  return text.match(/[\p{L}\p{N}][^\s\u2028\ufffc]*/gu)?.length ?? 0;
}
function countWords(doc: Node, from = 0, to = doc.content.size) {
  let total = 0;
  doc.nodesBetween(from, to, (node, pos) => {
    if (node.type === type.object) {
      total += wordsIn(node.attrs.words);
      return false;
    }
    if (!node.isTextblock) return true;
    const [start, end] = [from - pos - 1, to - pos - 1];
    const size = node.content.size;
    if (start > 0 || end < size) {
      const part = [Math.max(start, 0), Math.min(end, size)] as const;
      if (part[0] < part[1]) total += wordsIn(node.textBetween(...part));
      return false;
    }
    let own = counts.get(node);
    if (own === undefined)
      counts.set(node, (own = wordsIn(node.textBetween(0, size))));
    total += own;
    return false;
  });
  return total;
}

/** Text as the core compares it, for people. */
export const readable = (text: string) =>
  text.replaceAll(BREAK, "\n").replaceAll(NOTE, "\u2020");

// ---- find ----

/** What to look for. Capital letters and whole words count only when asked. */
export type Query = { text: string; capitals?: boolean; whole?: boolean };
type Found = { query: Query; at: number; all: [number, number][] };
const nothing: Found = { query: { text: "" }, at: 0, all: [] };
const finding = new PluginKey<Found>("finding");
function search(doc: Node, { text: wanted, capitals, whole }: Query) {
  const all: [number, number][] = [];
  if (!wanted) return all;
  const plain = wanted.replace(/[.*+?^${}()|[\]\\/]/g, "\\$&");
  const letter = "[\\p{L}\\p{M}\\p{N}_]";
  const words = new RegExp(
    whole ? `(?<!${letter})${plain}(?!${letter})` : plain,
    capitals ? "gu" : "giu",
  );
  doc.descendants((node, pos) => {
    if (node.type === type.object) {
      if (node.attrs.words.match(words)) all.push([pos, pos + node.nodeSize]);
      return false;
    }
    if (!node.isTextblock) return true;
    const text = node.textBetween(0, node.content.size);
    for (const match of text.matchAll(words))
      all.push([
        pos + 1 + match.index,
        pos + 1 + match.index + match[0].length,
      ]);
    return false;
  });
  return all;
}
const finder = new Plugin<Found>({
  key: finding,
  state: {
    init: () => nothing,
    apply(tr, now) {
      const next = tr.getMeta(finding) ?? now;
      if (next === now && (!tr.docChanged || !now.query.text)) return now;
      const all = search(tr.doc, next.query);
      return {
        ...next,
        all,
        at: Math.min(next.at, Math.max(all.length - 1, 0)),
      };
    },
  },
  props: {
    decorations(state) {
      const { all, at } = finding.getState(state)!;
      if (!all.length) return null;
      return quick(
        DecorationSet.create(
          state.doc,
          all.map(([from, to], i) =>
            (state.doc.nodeAt(from)?.type === type.object
              ? Decoration.node
              : Decoration.inline)(from, to, {
              class: i === at ? "hit now" : "hit",
            }),
          ),
        ),
      );
    },
  },
});

// ---- commands ----

export const styles: Record<string, [string, object]> = {
  paragraph: ["paragraph", {}],
  heading1: ["heading", { level: 1, numbered: false, form: null }],
  heading2: ["heading", { level: 2, numbered: false, form: null }],
  heading3: ["heading", { level: 3, numbered: false, form: null }],
  article: ["heading", { level: 2, numbered: true, form: null }],
  section: ["heading", { numbered: true, form: "decimal" }],
  clause: ["item", { ordered: true, form: "decimal" }],
  bullet: ["item", { ordered: false, form: null }],
  number: ["item", { ordered: true, form: null }],
  letter: ["item", { ordered: true, form: "letter" }],
  roman: ["item", { ordered: true, form: "roman" }],
  quote: ["quote", {}],
};
/** The styles that a line of a cell can have. */
export const inLine = ["paragraph", "bullet", "number", "letter", "roman"];
export type StyleName = keyof typeof styles;
export function styleOf(node: Node) {
  if (node.type === type.line)
    return node.attrs.item?.slice(0, -1) ?? "paragraph";
  for (const [name, [kind, attrs]] of Object.entries(styles))
    if (
      node.type.name === kind &&
      Object.entries(attrs).every(([key, value]) => node.attrs[key] === value)
    )
      return name;
  return "";
}
/** Give a style to the blocks in this range. A level counts for headings and items. */
export function setStyle(
  tr: Transaction,
  from: number,
  to: number,
  name: string,
  level?: number,
) {
  const [kind, attrs] = styles[name];
  if (inLine.includes(name))
    tr.doc.nodesBetween(from, to, (node, pos) => {
      if (node.type !== type.line) return true;
      const now = level ?? node.attrs.item?.slice(-1) ?? 1;
      const item = name === "paragraph" ? null : name + now;
      if (item !== node.attrs.item) tr.setNodeAttribute(pos, "item", item);
      return false;
    });
  tr.setBlockType(from, to, type[kind], (old: Node) => ({
    ...old.attrs,
    level: level ?? old.attrs.level ?? (kind === "heading" ? 2 : 1),
    form: null,
    ...attrs,
    // Only a paragraph and a heading are moved from the margin.
    ...(!["paragraph", "heading"].includes(kind) && {
      indent: null,
      first: null,
    }),
  }));
}
const restyle =
  (name: string): Command =>
  (state, dispatch) => {
    const { tr } = state;
    for (const { $from, $to } of state.selection.ranges)
      setStyle(tr, $from.pos, $to.pos, name);
    if (!tr.docChanged) return false;
    dispatch?.(tr.scrollIntoView());
    return true;
  };
/** The block with the caret, or the picture or the contents that is selected. */
const inside = ({ selection }: EditorState) =>
  selection instanceof NodeSelection && selection.node.isBlock
    ? selection.node
    : selection.$head.parent;
/** A caret at one end of its block. */
const caret = (state: EditorState, end: "start" | "end") => {
  const { empty, $head } = state.selection;
  const edge = end === "start" ? 0 : $head.parent.content.size;
  return empty && $head.parent.isTextblock && $head.parentOffset === edge;
};
const insertBreak: Command = (state, dispatch) => {
  dispatch?.(
    state.tr.replaceSelectionWith(type.break.create()).scrollIntoView(),
  );
  return true;
};
/** Whether this is in a list, in a cell or outside. */
const inList = (node: Node) => node.type === type.item || !!node.attrs.item;
const enter: Command = (state, dispatch) => {
  const { $head } = state.selection;
  const node = $head.parent;
  if (node.type === type.note) {
    // Back to the text, after the reference.
    state.doc.descendants((ref, pos) => {
      if (ref.type === type.ref && ref.attrs.id === node.attrs.id)
        dispatch?.(
          state.tr
            .setSelection(TextSelection.create(state.doc, pos + 1))
            .scrollIntoView(),
        );
    });
    return true;
  }
  if (inList(node) && !node.content.size)
    return shift(-1)(state, dispatch) || restyle("paragraph")(state, dispatch);
  // Before a text, a new block comes above it and the text keeps its identity.
  if (caret(state, "start") && node.content.size) {
    const kind = node.type === type.heading ? type.paragraph : node.type;
    const above = kind.create({ ...node.attrs, id: null });
    const { tr } = state;
    if (node.attrs.page) tr.setNodeAttribute($head.before(), "page", false);
    dispatch?.(tr.insert($head.before(), above).scrollIntoView());
    return true;
  }
  // A list goes on, and so does the alignment of a text.
  const same = [type.item, type.paragraph, type.line].includes(node.type);
  if (caret(state, "end") && same) {
    const attrs = { ...node.attrs, id: null, page: false };
    const tr = state.tr.split($head.pos, 1, [{ type: node.type, attrs }]);
    const marks = state.storedMarks ?? $head.marks();
    dispatch?.(tr.ensureMarks(marks).scrollIntoView());
    return true;
  }
  return splitBlockKeepMarks(state, dispatch);
};
const backspace: Command = (state, dispatch) => {
  if (!caret(state, "start")) return false;
  const { $head } = state.selection;
  const node = $head.parent;
  if (node.type === type.note) return true;
  if (node.attrs.page) return turnPage(state, dispatch);
  if (node.type !== type.paragraph && (node.type !== type.line || inList(node)))
    return shift(-1)(state, dispatch) || restyle("paragraph")(state, dispatch);
  if (node.attrs.indent) return indent(-1)(state, dispatch);
  // An empty block above goes away, and the text keeps its identity.
  const above = state.doc.resolve($head.before()).nodeBefore;
  // Nothing leaves its cell.
  if (!above && node.type === type.line) return true;
  if (!above?.isTextblock || above.content.size) return false;
  const end = $head.before();
  dispatch?.(state.tr.delete(end - above.nodeSize, end).scrollIntoView());
  return true;
};
const forward: Command = (state, dispatch) => {
  if (!caret(state, "end")) return false;
  const { $head } = state.selection;
  const node = $head.parent;
  if (node.type === type.note) return true;
  const next = state.doc.resolve($head.after()).nodeAfter;
  if (!next || next.type === type.notes) return true;
  if (node.content.size || !next.isTextblock) return false;
  dispatch?.(state.tr.delete($head.before(), $head.after()).scrollIntoView());
  return true;
};
/** Move the items of a list in or out by one level. */
const shift =
  (by: number): Command =>
  (state, dispatch) => {
    const { tr } = state;
    for (const { $from, $to } of state.selection.ranges)
      state.doc.nodesBetween($from.pos, $to.pos, (node, pos) => {
        if (!node.isTextblock) return true;
        if (!inList(node)) return false;
        const { item } = node.attrs;
        const level = Number(item?.slice(-1) ?? node.attrs.level) + by;
        if (level < 1 || level > 4) return false;
        if (item) tr.setNodeAttribute(pos, "item", item.slice(0, -1) + level);
        else tr.setNodeAttribute(pos, "level", level);
        return false;
      });
    if (!tr.docChanged) return false;
    dispatch?.(tr);
    return true;
  };

/** Set something of every block in the selection that can have it. */
const arrange =
  (name: keyof Layout, value: (now: unknown) => unknown): Command =>
  (state, dispatch) => {
    const { tr } = state;
    let known = false;
    const now = inside(state).attrs[name];
    for (const { $from, $to } of state.selection.ranges)
      state.doc.nodesBetween($from.pos, $to.pos, (node, pos) => {
        if (!node.isTextblock && !node.isAtom) return true;
        if (!(name in node.attrs)) return false;
        if (node.isAtom && value(now) === "justify") return false;
        const { name: kind } = node.type;
        if (name === "indent" && !["paragraph", "heading"].includes(kind))
          return false;
        known = true;
        // One page break is enough for a selection.
        if (name === "page" && pos > state.selection.from) return false;
        if (node.attrs[name] !== value(now))
          tr.setNodeAttribute(pos, name, value(now));
        return false;
      });
    if (known && tr.docChanged) dispatch?.(tr.scrollIntoView());
    return known;
  };
const align = (to: string | null) => arrange("align", () => to);
const turnPage = arrange("page", (now) => !now);
/** An item moves by a level of its list, and any other text by half an inch. */
const indent = (by: 1 | -1): Command =>
  chainCommands(
    shift(by),
    arrange("indent", (now) => {
      const next = Math.min(
        Math.max(((now as number) ?? 0) + by * 720, 0),
        5760,
      );
      return next || null;
    }),
  );
/** Give the selected words, or those typed next, a mark with this value. Without one, take it away. */
const paint =
  (name: string, to: string): Command =>
  (state, dispatch) => {
    const kind = schema.marks[name];
    const { tr, selection } = state;
    if (!inside(state).type.allowsMarkType(kind)) return false;
    if (selection.empty) {
      if (to) tr.addStoredMark(kind.create({ to }));
      else tr.removeStoredMark(kind);
    } else
      for (const { $from, $to } of selection.ranges)
        if (to) tr.addMark($from.pos, $to.pos, kind.create({ to }));
        else tr.removeMark($from.pos, $to.pos, kind);
    dispatch?.(tr);
    return true;
  };
const plain: Command = (state, dispatch) => {
  const { tr, selection } = state;
  for (const kind of looks)
    if (selection.empty) tr.removeStoredMark(kind);
    else
      for (const { $from, $to } of selection.ranges)
        tr.removeMark($from.pos, $to.pos, kind);
  dispatch?.(tr);
  return true;
};

/** The last block before the footnotes, plus one. */
export const count = (doc: Node) =>
  doc.childCount - Number(doc.lastChild!.type === type.notes);
const levelAt = (doc: Node, i: number) => {
  const node = i < count(doc) ? doc.child(i) : null;
  return node?.type === type.heading ? (node.attrs.level as number) : 9;
};
/** From a heading to the next one of the same rank or above, or a single block. */
export function partAt(doc: Node, i: number) {
  const level = levelAt(doc, i);
  let end = i + 1;
  if (level < 9) while (end < count(doc) && levelAt(doc, end) > level) end++;
  return { start: i, end, level };
}
/** Move an article with all it holds, or a block, past the one before or after it. */
const move =
  (by: 1 | -1, article = false): Command =>
  (state, dispatch) => {
    const { doc, selection } = state;
    let i = selection.$from.index(0);
    if (article) while (i > 0 && levelAt(doc, i) === 9) i--;
    if (i >= count(doc) || (article && levelAt(doc, i) === 9)) return false;
    const { start, end, level } = partAt(doc, i);
    let to: number;
    if (by < 0) {
      to = start - 1;
      if (level < 9) while (to >= 0 && levelAt(doc, to) > level) to--;
      if (to < 0) return false;
    } else {
      if (end >= count(doc)) return false;
      to = end + 1;
      if (level < 9) while (to < count(doc) && levelAt(doc, to) > level) to++;
    }
    if (!dispatch) return true;
    const at = (i: number) => {
      let pos = 0;
      for (let k = 0; k < i; k++) pos += doc.child(k).nodeSize;
      return pos;
    };
    const [from, until, target] = [at(start), at(end), at(to)];
    const part = doc.slice(from, until).content;
    const tr = state.tr.delete(from, until);
    const place = tr.mapping.map(target);
    tr.insert(place, part);
    // The caret goes along, wherever it was.
    const pos = (n: number) =>
      Math.min(Math.max(n - from, 0), part.size) + place;
    const { anchor, head } = selection;
    const picked = selection instanceof NodeSelection;
    tr.setSelection(
      picked
        ? NodeSelection.create(tr.doc, pos(anchor))
        : TextSelection.between(
            tr.doc.resolve(pos(anchor)),
            tr.doc.resolve(pos(head)),
          ),
    );
    dispatch(tr.setMeta("moved", true).scrollIntoView());
    return true;
  };

const insertTable: Command = (state, dispatch) => {
  const { $head } = state.selection;
  if ($head.depth !== 1) return false;
  const row = (kind: typeof type.table_cell) =>
    type.table_row.create(
      null,
      [0, 1].map(() => kind.createAndFill()!),
    );
  const { table_header, table_cell } = type;
  const table = type.table.create(null, [
    row(table_header),
    row(table_cell),
    row(table_cell),
  ]);
  // Take the place of an empty paragraph, and leave room to write after the table.
  const replaces =
    $head.parent.type === type.paragraph && !$head.parent.content.size;
  const pos = replaces ? $head.before() : $head.after();
  const { tr } = state;
  tr.insert(pos, table);
  const last = $head.index(0) === count(state.doc) - 1;
  if (last && !replaces)
    tr.insert(pos + table.nodeSize, type.paragraph.create());
  tr.setSelection(Selection.near(tr.doc.resolve(pos + 1)));
  dispatch?.(tr.scrollIntoView());
  return true;
};
/** Put a block after the one with the caret, or in the place of an empty paragraph. */
const insertBlock =
  (make: () => Node): Command =>
  (state, dispatch) => {
    const { $head, to } = state.selection;
    const parent = $head.node(1);
    if (parent?.type === type.notes) return false;
    const empty = parent?.type === type.paragraph && !parent.content.size;
    // After a selected picture there is no block around the caret.
    const pos = !parent ? to : empty ? $head.before(1) : $head.after(1);
    const { tr } = state;
    const block = make();
    tr.insert(pos, block);
    const at = state.doc.resolve(pos).index(0);
    if (at >= count(state.doc) && !empty)
      tr.insert(pos + block.nodeSize, type.paragraph.create());
    dispatch?.(tr.scrollIntoView());
    return true;
  };
/** Two people who sign, side by side, without lines around them. */
const signatures = () => {
  const row = (text: string) =>
    type.table_row.create(
      null,
      [0, 1].map(() =>
        type.table_cell.create(
          null,
          type.cell.create(
            null,
            type.line.create(null, text ? schema.text(text) : null),
          ),
        ),
      ),
    );
  return type.table.create({ bare: true }, signing.map(row));
};
let signing: string[] = [];
/** The lines of a signature block, in the language of the page. */
export const setSigning = (lines: string[]) => void (signing = lines);

/** The selected cells become one, and keep all that they say. */
const join: Command = (state, dispatch) => {
  if (!isInTable(state)) return false;
  const rect = selectedRect(state);
  const { map, table, tableStart, left, right, top, bottom } = rect;
  if (right - left < 2 && bottom - top < 2) return false;
  const places = map.cellsInRect(rect);
  if (places.length < 2) return false;
  // Every cell has to be inside as a whole.
  for (const at of places) {
    const own = map.findCell(at);
    if (own.left < left || own.right > right) return false;
    if (own.top < top || own.bottom > bottom) return false;
  }
  if (!dispatch) return true;
  const first = table.nodeAt(places[0])!;
  const parts: Node[] = [];
  const covered: string[] = [];
  const shown = places.flatMap(
    (at) => table.nodeAt(at)!.firstChild!.attrs.pictures as Picture[],
  );
  if (shown.length > inCell) return true;
  for (let r = top; r < bottom; r++)
    for (let c = left; c < right; c++) {
      const at = map.map[r * map.width + c];
      const cell = table.nodeAt(at)!;
      const own = map.findCell(at);
      const i = (r - own.top) * (own.right - own.left) + c - own.left;
      const id = i ? cell.attrs.covered[i - 1] : cell.firstChild!.attrs.id;
      if (r > top || c > left) covered.push(id);
      const inner = cell.firstChild!;
      const empty = inner.childCount === 1 && !inner.firstChild!.content.size;
      if (!i && !empty) parts.push(...inner.children);
    }
  const { tr } = state;
  for (const at of places.slice(1).sort((a, b) => b - a))
    tr.delete(tableStart + at, tableStart + at + table.nodeAt(at)!.nodeSize);
  if (!parts.length) parts.push(first.firstChild!.firstChild!);
  const whole = first.type.create(
    {
      ...first.attrs,
      colspan: right - left,
      rowspan: bottom - top,
      covered,
      colwidth: columnWidths(table).slice(left, right),
    },
    type.cell.create({ ...first.firstChild!.attrs, pictures: shown }, parts),
  );
  const start = tableStart + places[0];
  tr.replaceWith(start, start + first.nodeSize, whole);
  tr.setSelection(Selection.near(tr.doc.resolve(start + 1)));
  dispatch(tr.scrollIntoView());
  return true;
};
const toggleLines: Command = (state, dispatch) => {
  const { $head } = state.selection;
  for (let depth = $head.depth; depth > 0; depth--) {
    const node = $head.node(depth);
    if (node.type !== type.table) continue;
    const { bare } = node.attrs;
    const at = $head.before(depth);
    const tr = state.tr.setNodeAttribute(at, "bare", !bare);
    // All of them, also those that a cell had or had not.
    node.descendants((cell, pos) => {
      if (cell.attrs.edges !== undefined && cell.attrs.edges !== null)
        tr.setNodeAttribute(at + 1 + pos, "edges", null);
      return !cell.isTextblock;
    });
    dispatch?.(tr);
    return true;
  }
  return false;
};
/** The cells that are selected, or the one with the caret, by their place in the document. */
function chosen(state: EditorState) {
  if (!isInTable(state)) return [];
  const { selection } = state;
  const found: { pos: number; cell: Node }[] = [];
  if (selection instanceof CellSelection)
    selection.forEachCell((cell, pos) => void found.push({ pos, cell }));
  else {
    const at = cellAt(state);
    const pos = at && at.pos - 1;
    if (pos !== undefined) found.push({ pos, cell: state.doc.nodeAt(pos)! });
  }
  return found;
}
/** Give the chosen cells a colour, or a place for their words. */
const dress =
  (name: "fill" | "stand", to: string | null): Command =>
  (state, dispatch) => {
    const cells = chosen(state);
    const { tr } = state;
    for (const { pos } of cells) tr.setNodeAttribute(pos, name, to);
    if (cells.length && tr.docChanged) dispatch?.(tr);
    return cells.length > 0;
  };
export type Side = "t" | "r" | "b" | "l";
/** The box of the chosen cells, and the sides that have a line, also when a cell beside has it. */
function linesAt(state: EditorState) {
  const { map, table, tableStart, ...rect } = selectedRect(state);
  const usual = table.attrs.bare ? "" : "trbl";
  const at = (r: number, c: number) =>
    r < 0 || c < 0 || r >= map.height || c >= map.width
      ? undefined
      : map.map[r * map.width + c];
  const own = new Map<number, Set<string>>();
  for (const pos of new Set(map.map))
    own.set(pos, new Set(table.nodeAt(pos)!.attrs.edges ?? usual));
  /** Each cell along a side of this box, with the one that touches it there. */
  const along = (side: Side, { top, right, bottom, left }: typeof rect) => {
    const pairs: [number, number | undefined][] = [];
    if (side === "t" || side === "b")
      for (let c = left; c < right; c++) {
        const [r, next] = side === "t" ? [top, top - 1] : [bottom - 1, bottom];
        pairs.push([at(r, c)!, at(next, c)]);
      }
    else
      for (let r = top; r < bottom; r++) {
        const [c, next] = side === "l" ? [left, left - 1] : [right - 1, right];
        pairs.push([at(r, c)!, at(r, next)]);
      }
    return pairs;
  };
  const facing = { t: "b", b: "t", l: "r", r: "l" } as const;
  const has = (side: Side) =>
    along(side, rect).every(
      ([pos, other]) =>
        own.get(pos)!.has(side) ||
        (other !== undefined && own.get(other)!.has(facing[side])),
    );
  const set = (side: Side, on: boolean, box: typeof rect = rect) => {
    for (const [pos, other] of along(side, box)) {
      const change = (at: number, side: Side) =>
        on ? own.get(at)!.add(side) : own.get(at)!.delete(side);
      change(pos, side);
      if (other !== undefined && other !== pos) change(other, facing[side]);
    }
  };
  const each = (on: boolean) => {
    for (const pos of map.cellsInRect(rect))
      for (const side of sides) set(side, on, map.findCell(pos));
  };
  const write = (tr: Transaction) => {
    for (const [pos, all] of own) {
      const text = sides.filter((side) => all.has(side)).join("");
      const to = text === usual ? null : text;
      if (to !== table.nodeAt(pos)!.attrs.edges)
        tr.setNodeAttribute(tableStart + pos, "edges", to);
    }
    return tr;
  };
  return { has, set, each, write };
}
const outline =
  (what: Side | "all" | "none"): Command =>
  (state, dispatch) => {
    if (!isInTable(state)) return false;
    if (!dispatch) return true;
    const lines = linesAt(state);
    if (what === "all" || what === "none") lines.each(what === "all");
    else lines.set(what, !lines.has(what));
    const tr = lines.write(state.tr);
    if (tr.docChanged) dispatch(tr);
    return true;
  };
const insertNote: Command = (state, dispatch) => {
  const { $to } = state.selection;
  if (!$to.parent.type.contentMatch.matchType(type.ref)) return false;
  const id = fresh();
  dispatch?.(
    state.tr.insert($to.pos, type.ref.create({ id })).setMeta("note", id),
  );
  return true;
};

const resizeColumn =
  (factor: number): Command =>
  (state, dispatch) => {
    if (!isInTable(state)) return false;
    const { map, table, tableStart, left } = selectedRect(state);
    if (map.width < 2) return false;
    const width = columnWidths(table)[left] || 2000;
    const next = Math.max(360, Math.min(65535, Math.round(width * factor)));
    if (next === width) return false;
    if (!dispatch) return true;
    const tr = state.tr;
    for (const pos of new Set(map.map)) {
      const box = map.findCell(pos);
      if (left < box.left || left >= box.right) continue;
      const old = table.nodeAt(pos)!.attrs.colwidth;
      const widths = old ? [...old] : Array(box.right - box.left).fill(0);
      widths[left - box.left] = next;
      tr.setNodeAttribute(tableStart + pos, "colwidth", widths);
    }
    dispatch(tr);
    return true;
  };
const commands: Record<string, Command> = {
  wider: resizeColumn(1.25),
  narrower: resizeColumn(0.8),
  undo,
  redo,
  table: insertTable,
  note: insertNote,
  row: addRowAfter,
  column: addColumnAfter,
  dropRow: deleteRow,
  dropColumn: deleteColumn,
  headerRow: toggleHeaderRow,
  join,
  split: splitCell,
  tableLines: toggleLines,
  standTop: dress("stand", null),
  standMiddle: dress("stand", "middle"),
  standBottom: dress("stand", "bottom"),
  lineAll: outline("all"),
  lineNone: outline("none"),
  lineTop: outline("t"),
  lineRight: outline("r"),
  lineBottom: outline("b"),
  lineLeft: outline("l"),
  contents: insertBlock(() => type.contents.create()),
  signatures: insertBlock(signatures),
  indent: indent(1),
  outdent: indent(-1),
  dropTable: deleteTable,
  up: move(-1, true),
  down: move(1, true),
  left: align(null),
  center: align("center"),
  right: align("end"),
  justify: align("justify"),
  newPage: turnPage,
  plain,
  ...Object.fromEntries(
    [
      ...["strong", "em", "underline", "strike", "super", "sub", "code"],
      ...["caps", "smallcaps"],
    ].map((name) => [name, toggleMark(schema.marks[name])]),
  ),
};
export type Passage = {
  words: string;
  /** The whole paragraph. */
  around: string;
  /** Where each character is in the document. */
  places: number[];
  doc: Node;
};
export type CommandName =
  | "undo"
  | "redo"
  | "table"
  | "note"
  | "row"
  | "column"
  | "wider"
  | "narrower"
  | "dropRow"
  | "dropColumn"
  | "headerRow"
  | "join"
  | "split"
  | "tableLines"
  | "standTop"
  | "standMiddle"
  | "standBottom"
  | "lineAll"
  | "lineNone"
  | "lineTop"
  | "lineRight"
  | "lineBottom"
  | "lineLeft"
  | "contents"
  | "signatures"
  | "indent"
  | "outdent"
  | "dropTable"
  | "up"
  | "down"
  | "strong"
  | "em"
  | "underline"
  | "strike"
  | "super"
  | "sub"
  | "code"
  | "caps"
  | "smallcaps"
  | "left"
  | "center"
  | "right"
  | "justify"
  | "newPage"
  | "plain";

// ---- the editor ----

type Session = { state: EditorState; stored: Node; scroll: number };
type Host = {
  /** While something else is at work, nothing may change. */
  locked(): boolean;
  /** Undo or redo what was done last, in the text or beside it. */
  step(what: "undo" | "redo", held: boolean): void;
  /** Something beside the text was undone or redone here. The core has to follow. */
  beside(request: object): void;
  /** After each change of the text or the selection. */
  changed(text: boolean): void;
  /** Something that was pasted could not be kept. */
  lost(): void;
  link(): void;
  /** Pictures that were pasted or dropped, to be kept and put in. */
  pictures(files: File[]): void;
  /** Pictures that came with a pasted text, perhaps from another project. */
  brought(assets: string[]): void;
  /** The selected picture is to be described or resized. */
  picture(at?: number): void;
  /** Write about what is selected. */
  comment(): void;
  /** The mark of a discussion was clicked. */
  thread(id: string): void;
  find(): void;
  scroller: HTMLElement;
};

/** A document that can only be read. */
export function show(place: HTMLElement, blocks: Block[]) {
  place.replaceChildren();
  const state = EditorState.create({
    doc: toDocument(blocks),
    plugins: [numbers, contents, pictures],
  });
  const view = new EditorView(place, {
    state,
    editable: () => false,
    attributes: { class: size(state.doc) },
  });
  return () => view.destroy();
}
/** Only in a long text are the blocks far from the window left out of the layout. */
const size = (doc: Node) => (doc.childCount > 400 ? "text long" : "text");

/** Whether these keys ask to undo or to redo. */
export function undoing(event: KeyboardEvent) {
  if (!(event.ctrlKey || event.metaKey) || event.altKey) return;
  const key = event.key.toLowerCase();
  if (key === "z") return event.shiftKey ? "redo" : "undo";
  if (key === "y" && !event.shiftKey) return "redo";
}

export class Editor {
  #view: EditorView;
  #host: Host;
  #plugins: Plugin[];
  /** Each branch keeps its own undo, selection and place while the page is open. */
  #sessions = new Map<string, Session>();
  #key = "";
  #stored: Node;
  #changes: Change[] = [];
  #words = false;
  #moved = "";
  #readonly = false;
  #name = "";
  #last?: Transaction;

  constructor(place: HTMLElement, host: Host) {
    this.#host = host;
    this.#plugins = [
      keymap({
        "Mod-b": commands.strong,
        "Mod-i": commands.em,
        "Mod-u": commands.underline,
        "Mod-k": () => (host.link(), true),
        "Mod-Alt-m": () => (host.comment(), true),
        "Mod-f": () => (host.find(), true),
        "Mod-Alt-0": restyle("paragraph"),
        " ": () => !!this.picture && (host.picture(), true),
        "Mod-Alt-1": restyle("heading1"),
        "Mod-Alt-2": restyle("heading2"),
        "Mod-Alt-3": restyle("heading3"),
        "Mod-Alt-4": restyle("article"),
        "Mod-Shift-x": commands.strike,
        "Mod-Shift-7": restyle("number"),
        "Mod-Shift-8": restyle("bullet"),
        "Mod-Shift-9": restyle("quote"),
        "Mod-Alt-f": insertNote,
        "Mod-Enter": turnPage,
        "Alt-ArrowUp": move(-1),
        "Alt-ArrowDown": move(1),
        "Shift-Enter": insertBreak,
        // Elsewhere, Tab leaves the text as it leaves any field.
        Tab: chainCommands(goToNextCell(1), shift(1)),
        "Shift-Tab": chainCommands(goToNextCell(-1), shift(-1)),
        Enter: enter,
        Backspace: chainCommands(
          deleteSelection,
          backspace,
          joinBackward,
          selectNodeBackward,
        ),
        Delete: chainCommands(
          deleteSelection,
          forward,
          joinForward,
          selectNodeForward,
        ),
      }),
      keymap(baseKeymap),
      history(),
      numbers,
      contents,
      pictures,
      tracked,
      pointer,
      talking,
      holding,
      finder,
      tableEditing(),
      identities(),
      new Plugin({
        filterTransaction: (tr) =>
          !tr.docChanged || !host.locked() || !!tr.getMeta("beside"),
      }),
    ];
    const state = this.#open([{ id: fresh(), kind: "paragraph", runs: [] }]);
    this.#stored = state.doc;
    this.#view = new EditorView(place, {
      state,
      editable: () => !this.#readonly,
      decorations: ({ doc }) => {
        if (!this.#readonly) return null;
        // The selection boundaries must not create editable islands in a saved version.
        const objects: Decoration[] = [];
        doc.forEach((node, pos) => {
          if (node.type === type.object)
            objects.push(
              Decoration.node(pos, pos + node.nodeSize, {
                contenteditable: "false",
              }),
            );
        });
        return DecorationSet.create(doc, objects);
      },
      attributes: (state) => ({
        class: size(state.doc),
        role: "textbox",
        "aria-multiline": "true",
        "aria-label": this.#name,
        "aria-readonly": String(this.#readonly),
        // Text that cannot be changed can still be reached and read with the keyboard.
        tabindex: "0",
      }),
      transformPastedHTML: (html) => tidy(html, host.lost),
      handlePaste: (_, event) => {
        const data = event.clipboardData;
        // A copied text can come with a picture of itself.
        if (data?.types.includes("text/html")) return false;
        return this.#pictures(data?.files);
      },
      handleDrop: (view, event) => {
        const at = view.posAtCoords({
          left: event.clientX,
          top: event.clientY,
        });
        const files = event.dataTransfer?.files;
        if (!at || !this.#pictures(files, at.pos)) return false;
        event.preventDefault();
        event.stopPropagation();
        return true;
      },
      handleClick: (_, __, event) => {
        const mark = (event.target as Element).closest<HTMLElement>(
          "[data-thread]",
        );
        if (mark) host.thread(mark.dataset.thread!);
        return false;
      },
      handleClickOn: (view, _, node, pos) => {
        if (node.type !== type.object) return false;
        view.focus();
        view.dispatch(
          view.state.tr.setSelection(NodeSelection.create(view.state.doc, pos)),
        );
        return true;
      },
      handleDoubleClickOn: (_, __, node) =>
        node.type === type.image && (host.picture(), true),
      handleDOMEvents: {
        picture: (_, event) => (
          host.picture((event as CustomEvent<number>).detail ?? undefined),
          true
        ),
      },
      handleKeyDown: (_, event) => {
        const what = undoing(event);
        if (what) host.step(what, event.repeat);
        return !!what;
      },
      transformPasted: (slice) => {
        const assets = new Set<string>();
        slice.content.descendants((node) => {
          if (node.type === type.image) assets.add(node.attrs.asset);
          for (const { asset } of node.attrs.pictures ?? []) assets.add(asset);
        });
        if (assets.size) host.brought([...assets]);
        return slice;
      },
      transformPastedText: (text) => text.replace(/[\0\ufffc]/g, ""),
      dispatchTransaction: (tr) => this.#apply(tr),
    });
  }

  /**
   * The place of a menu for the text, or nothing outside of it. The caret goes where the button
   * was pressed, unless that is in what is selected.
   */
  spot(event: MouseEvent) {
    const view = this.#view;
    if (this.#readonly || !view.dom.contains(event.target as HTMLElement))
      return;
    const { selection, doc } = view.state;
    const at = view.posAtCoords({ left: event.clientX, top: event.clientY });
    // The menu key says nothing of the mouse.
    const mouse = event.button === 2 || (event.ctrlKey && event.button === 0);
    if (!mouse || !at) {
      const { left, bottom } = view.coordsAtPos(selection.head);
      return { from: view.dom, x: left, y: bottom + 4 };
    }
    const inside = selection.ranges.some(
      ({ $from, $to }) => $from.pos <= at.pos && at.pos <= $to.pos,
    );
    if (!inside || selection.empty) {
      const node = at.inside >= 0 ? doc.nodeAt(at.inside) : null;
      const next =
        node?.type === type.image || node?.type === type.object
          ? NodeSelection.create(doc, at.inside)
          : Selection.near(doc.resolve(at.pos));
      view.dispatch(view.state.tr.setSelection(next));
    }
    return { from: view.dom, x: event.clientX, y: event.clientY };
  }
  /** Use the clipboard from a button. Says whether the system let it. */
  async clipboard(what: "cut" | "copy" | "paste") {
    const view = this.#view;
    view.focus();
    if (document.execCommand(what)) return true;
    if (what !== "paste") return false;
    try {
      const get = async (item: ClipboardItem, kind: string) =>
        item.types.includes(kind) && (await item.getType(kind));
      for (const item of await navigator.clipboard.read()) {
        const html = await get(item, "text/html");
        const text = !html && (await get(item, "text/plain"));
        const kind = item.types.find((name) => name.startsWith("image/"));
        if (html) view.pasteHTML(await html.text());
        else if (text) view.pasteText(await text.text());
        else if (kind) {
          const file = new File([await item.getType(kind)], "", { type: kind });
          this.#host.pictures([file]);
        }
      }
      return true;
    } catch {
      return false;
    }
  }

  /** Whether there were pictures to put in. */
  #pictures(files?: FileList, pos?: number) {
    const all = [...(files ?? [])].filter((f) => f.type.startsWith("image/"));
    if (!all.length || this.#readonly) return false;
    if (pos !== undefined) {
      const { tr, doc } = this.#view.state;
      this.#view.dispatch(tr.setSelection(Selection.near(doc.resolve(pos))));
    }
    this.#host.pictures(all);
    return true;
  }
  /** Put a picture into the cell with the caret, or after the block that has it. */
  insertPicture(picture: Picture) {
    const { state } = this.#view;
    const cell = cellAt(state);
    const own = cell?.node.attrs.pictures as Picture[];
    if (cell && own.length < inCell) {
      const { node } = this.#view.domAtPos(cell.pos + 1);
      const here = node instanceof Element ? node : node.parentElement;
      const box = here?.closest("td, th");
      const table = box?.closest("table");
      const share = box && table ? box.clientWidth / table.clientWidth : 1;
      // The padding of the cell stays free.
      const room = Math.max(Math.round(widest * share) - 200, 200);
      const wide = Math.min(picture.width, room);
      const high = Math.round((picture.height * wide) / picture.width);
      const next = { ...picture, width: wide, height: Math.max(high, 1) };
      this.#setCell([...own, next]);
      return;
    }
    const width = Math.min(picture.width, widest);
    const height = Math.round((picture.height * width) / picture.width);
    const attrs = { ...picture, width, height: Math.max(height, 1) };
    insertBlock(() => type.image.create(attrs))(
      this.#view.state,
      this.#view.dispatch,
    );
    this.#view.focus();
  }
  #setCell(pictures: Picture[]) {
    const { state } = this.#view;
    const cell = cellAt(state);
    if (!cell) return;
    const { tr } = state;
    tr.setNodeAttribute(cell.pos, "pictures", pictures);
    this.#view.dispatch(closeHistory(tr));
    this.#view.focus();
  }
  /** The pictures of the cell with the caret. */
  get cellPictures(): Picture[] {
    return cellAt(this.#view.state)?.node.attrs.pictures ?? none;
  }
  /** Change one of them, or take it away. */
  setCellPicture(at: number, change?: Partial<Picture>) {
    this.#setCell(
      this.cellPictures.flatMap((picture, i) =>
        i !== at ? [picture] : change ? [{ ...picture, ...change }] : [],
      ),
    );
  }
  /** The selected picture. */
  get picture(): Picture | undefined {
    const { selection } = this.#view.state;
    if (!(selection instanceof NodeSelection)) return;
    const { node } = selection;
    return node.type === type.image ? (node.attrs as Picture) : undefined;
  }
  setPicture(change: Partial<Picture>) {
    const { selection, tr } = this.#view.state;
    if (!this.picture) return;
    const attrs = { ...this.picture, ...change };
    tr.setNodeMarkup(selection.from, null, attrs);
    tr.setSelection(NodeSelection.create(tr.doc, selection.from));
    this.#view.dispatch(closeHistory(tr));
    this.#view.focus();
  }

  #open(blocks: Block[]) {
    return EditorState.create({
      doc: toDocument(blocks),
      plugins: this.#plugins,
    });
  }

  #apply(tr: Transaction) {
    const before = this.#view.state;
    const { state } = before.applyTransaction(tr);
    const settle = tr.getMeta("moved") && this.#watch();
    this.#view.updateState(state);
    if (settle) settle();
    this.#last = tr;
    if (isHistoryTransaction(tr))
      for (const step of tr.steps)
        if (step instanceof BesideStep) this.#host.beside(step.request);
    const note = tr.getMeta("note");
    if (note && state.doc !== before.doc) this.#goTo(note);
    if (state.doc !== before.doc || !state.selection.eq(before.selection))
      this.#host.changed(state.doc !== before.doc);
  }

  /** Blocks that change places slide there, so the eye can follow them. */
  #watch() {
    if (still()) return;
    const seen = () => {
      const tops = new Map<string, [HTMLElement, number]>();
      for (const node of this.#view.dom.children as Iterable<HTMLElement>) {
        const { top, bottom } = node.getBoundingClientRect();
        if (bottom > -innerHeight && top < 2 * innerHeight && node.dataset.id)
          tops.set(node.dataset.id, [node, top]);
      }
      return tops;
    };
    const before = seen();
    return () => {
      for (const [id, [node, top]] of seen()) {
        const from = before.get(id);
        if (!from || Math.abs(from[1] - top) < 1) continue;
        const start = { transform: `translateY(${from[1] - top}px)` };
        node.animate([start, { transform: "none" }], {
          duration: 260,
          easing: "cubic-bezier(0.2, 0.8, 0.2, 1)",
        });
      }
    };
  }

  /** Show the text of a branch. What was typed there before can still be undone. */
  open(key: string, blocks: Block[], changes: Change[], readonly: boolean) {
    const { scroller } = this.#host;
    const doc = toDocument(blocks);
    this.#readonly = readonly;
    if (this.#key !== key || !this.#view.state.doc.eq(doc)) {
      this.#leave();
      const known = this.#sessions.get(key);
      const kept = known?.state.doc.eq(doc) ? known : undefined;
      this.#key = key;
      this.#view.updateState(kept?.state ?? this.#open(blocks));
      scroller.scrollTop = kept?.scroll ?? 0;
    }
    this.#stored = this.#view.state.doc;
    this.track(changes);
  }
  #leave() {
    if (!this.#key) return;
    this.#sessions.set(this.#key, {
      state: this.#view.state,
      stored: this.#stored,
      scroll: this.#host.scroller.scrollTop,
    });
  }
  /** Forget the texts of a project, or of all. */
  forget(prefix = "") {
    for (const key of this.#sessions.keys())
      if (key.startsWith(prefix)) this.#sessions.delete(key);
    if (!this.#key.startsWith(prefix)) return;
    this.#key = "";
    const state = this.#open([{ id: fresh(), kind: "paragraph", runs: [] }]);
    this.#stored = state.doc;
    this.#view.updateState(state);
  }
  rename(from: string, to: string) {
    if (this.#key === from) this.#key = to;
    this.#sessions.delete(from);
  }

  get doc() {
    return this.#view.state.doc;
  }
  /** Whether the store has less than what is on the page. */
  get dirty() {
    return !!this.#key && !this.doc.eq(this.#stored);
  }
  /** The document for the core. A block that the store has already goes as its ID alone. */
  blocks(): (string | Block)[] {
    const bodies = bodiesOf(this.doc);
    const stored = new Map<string, Node>();
    this.#stored.forEach((node) => stored.set(node.attrs.id, node));
    return this.doc.children.slice(0, count(this.doc)).map((node) => {
      const { id } = node.attrs;
      const same = stored.get(id) === node && !hasRef(node);
      return same ? id : toBlock(node, bodies);
    });
  }
  saved(doc: Node, changes: Change[]) {
    this.#stored = doc;
    // Later typing moved the marks. They are drawn again after the next save.
    if (doc === this.doc) this.track(changes);
  }
  /** Mark the discussions in the text that was saved last. */
  talk(threads: Thread[], chosen = "") {
    if (this.dirty) return;
    const { state } = this.#view;
    const marks = talkOf(state.doc, threads, chosen);
    this.#view.updateState(state.apply(state.tr.setMeta(noted, marks)));
  }
  /** Bring a discussion into view, without moving the caret. */
  goToThread(id: string) {
    this.#view.dom
      .querySelector(`[data-thread="${id}"]`)
      ?.scrollIntoView({ block: "center" });
  }
  /** Keep a mark on what is selected, or without a selection on the paragraph. */
  hold() {
    const { state } = this.#view;
    let { from, to } = state.selection;
    const { selection } = state;
    if (selection.empty) {
      from = selection.$head.start();
      to = selection.$head.end();
    }
    this.#mark({ from, to });
    return this.held;
  }
  release() {
    if (held.getState(this.#view.state)) this.#mark(null);
  }
  #mark(what: { from: number; to: number } | null) {
    const { state } = this.#view;
    this.#view.updateState(state.apply(state.tr.setMeta(held, what)));
  }
  /** What is marked, as the core counts it. */
  get held(): Held | undefined {
    const { state } = this.#view;
    const now = held.getState(state);
    if (!now) return;
    const places: Spot[] = [];
    const words: string[] = [];
    state.doc.nodesBetween(now.from, now.to, (node, pos) => {
      if (node.type === type.image) {
        places.push({ block: node.attrs.id, from: 0, to: 0, whole: true });
        words.push(node.attrs.alt);
      }
      if (!holds(node)) return true;
      const start = Math.max(now.from - pos - 1, 0);
      const end = Math.min(now.to - pos - 1, node.content.size);
      const spot = { block: node.attrs.id as string };
      if (start < end) {
        const from = charsIn(node, 0, start);
        const to = from + charsIn(node, start, end);
        places.push({ ...spot, from, to });
        words.push(said(node, start, end));
      } else if (now.from === now.to)
        places.push({ ...spot, from: 0, to: 0, whole: true });
      return false;
    });
    if (!places.length) return;
    const quote = words.join("\n");
    const plain = places.length === 1 && !places[0].whole;
    return { places, quote, plain: plain && !quote.includes(NOTE) };
  }
  /** Put the proposed words in, and tell where they are. */
  accept({ block, from, to }: Spot, words: string): Spot | undefined {
    const { state } = this.#view;
    const { tr } = state;
    let spot: Spot | undefined;
    state.doc.descendants((node, pos) => {
      if (node.attrs.id !== block || !holds(node)) return !spot;
      const start = pos + 1 + placeAt(node, from);
      const end = pos + 1 + placeAt(node, to);
      const marks = tr.doc.resolve(start).marksAcross(tr.doc.resolve(end));
      put(tr, start, end, words, marks ?? []);
      spot = { block, from, to: from + [...words].length };
      return false;
    });
    if (spot) this.#view.dispatch(closeHistory(tr));
    return spot;
  }

  /**
   * Change the text from outside, as one step to undo. Says whether anything changed. The selection
   * and the focus stay with the person.
   */
  edit(build: (tr: Transaction, state: EditorState) => void) {
    const { state } = this.#view;
    if (this.#readonly) return false;
    const { tr } = state;
    build(tr, state);
    if (!tr.docChanged) return false;
    const before = this.doc;
    this.#view.dispatch(closeHistory(tr));
    // What is typed next is a step of its own.
    this.#view.dispatch(closeHistory(this.#view.state.tr));
    return this.doc !== before;
  }
  /** Colour passages for a moment, so that the eye finds what has just changed. */
  flash(ids: string[], scroll: boolean) {
    const wanted = new Set(ids);
    let first = true;
    this.doc.descendants((node, pos) => {
      if (!wanted.has(node.attrs.id)) return true;
      const place = this.#view.nodeDOM(pos);
      if (!(place instanceof HTMLElement)) return false;
      const color = "color-mix(in srgb, var(--accent) 30%, transparent)";
      place.animate(
        [{ backgroundColor: color }, { backgroundColor: "transparent" }],
        { duration: 2200, easing: "ease-in" },
      );
      if (scroll && first)
        place.scrollIntoView({ block: "nearest", behavior: "auto" });
      first = false;
      return false;
    });
  }

  track(changes = this.#changes, words = this.#words, moved = this.#moved) {
    this.#changes = changes;
    this.#words = words;
    this.#moved = moved;
    const { state } = this.#view;
    const marks = marksOf(state.doc, changes, words, moved);
    this.#view.updateState(state.apply(state.tr.setMeta(typed, marks)));
  }

  name(text: string, hint: string) {
    if (this.#name === text) return;
    this.#name = text;
    this.#view.dom.style.setProperty("--hint", JSON.stringify(hint));
    this.#view.setProps({});
  }
  focus() {
    this.#view.dom.focus({ preventScroll: true });
  }
  /** The line being written stays well above the edge of the window. */
  roomy(on: boolean) {
    const bottom = on ? Math.round(innerHeight * 0.36) : 0;
    const top = on ? 80 : 0;
    const around = { top, right: 0, bottom, left: 0 };
    this.#view.setProps({
      scrollThreshold: on ? around : 0,
      scrollMargin: on ? around : 5,
    });
  }

  run(name: CommandName) {
    const done = commands[name](this.#view.state, this.#view.dispatch);
    this.#view.focus();
    return done;
  }
  /** Note something done beside the text. With `joined`, it is undone with the last edit. */
  record({ kind, undo, redo }: Beside, joined = false) {
    const { tr } = this.#view.state;
    tr.step(new BesideStep(kind, redo, undo)).setMeta("beside", true);
    const last = joined && this.#last;
    this.#view.dispatch(
      last ? tr.setMeta("appendedTransaction", last) : closeHistory(tr),
    );
  }
  /** How many steps there are to undo or redo. */
  depth(what: "undo" | "redo"): number {
    const { state } = this.#view;
    return (what === "undo" ? undoDepth : redoDepth)(state);
  }
  /** What the next step is about. */
  next(what: "undo" | "redo") {
    let kind: Beside["kind"] | "text" | undefined;
    (what === "undo" ? undoNoScroll : redoNoScroll)(this.#view.state, (tr) => {
      const other = tr.steps.find((step) => !(step instanceof BesideStep));
      kind = other ? "text" : (tr.steps[0] as BesideStep).kind;
    });
    return kind;
  }
  /** Undo or redo in the text. The focus stays where it is. */
  step(what: "undo" | "redo") {
    (what === "undo" ? undoNoScroll : redoNoScroll)(this.#view.state, (tr) =>
      this.#view.dispatch(tr.doc === tr.before ? tr : tr.scrollIntoView()),
    );
  }
  can(name: CommandName) {
    return !this.#readonly && commands[name](this.#view.state);
  }
  style(name: string) {
    restyle(name)(this.#view.state, this.#view.dispatch);
    this.#view.focus();
  }

  paint(name: "size" | "color" | "highlight" | "font", to: string) {
    paint(name, to)(this.#view.state, this.#view.dispatch);
    this.#view.focus();
  }

  /** Colour the chosen cells, or take their colour away. */
  fill(to: string) {
    dress("fill", to || null)(this.#view.state, this.#view.dispatch);
    this.#view.focus();
  }

  /** Set the space around the selected blocks, or go back to that of their style. */
  space(name: "before" | "after" | "line" | "first", to: number | null) {
    arrange(name, () => to)(this.#view.state, this.#view.dispatch);
    // A hanging line needs room at its left.
    if (name === "first" && to && to < 0)
      arrange("indent", (now) => Math.max(Number(now), -to))(
        this.#view.state,
        this.#view.dispatch,
      );
    this.#view.focus();
  }

  /** What is selected, by passage, or the passage with the caret. */
  get selection() {
    const { selection, doc } = this.#view.state;
    if (selection.empty) return { caret_in: this.passage() };
    const passages: string[] = [];
    const words: string[] = [];
    doc.nodesBetween(selection.from, selection.to, (node, pos) => {
      if (!holds(node)) {
        if (node.type === type.image || node.type === type.object)
          passages.push(node.attrs.id);
        if (node.type === type.object) words.push(node.attrs.words);
        return true;
      }
      const from = Math.max(selection.from - pos - 1, 0);
      const to = Math.min(selection.to - pos - 1, node.content.size);
      passages.push(node.attrs.id);
      words.push(said(node, from, Math.max(from, to)));
      return false;
    });
    return { passages, words: readable(words.join("\n")) };
  }

  /**
   * Words of one paragraph, item or cell for a tool that rewrites or explains them: what is
   * selected, or else the word or the whole paragraph with the caret. Nothing when several are
   * selected. Footnotes and line breaks are spaces or left out, and `places` knows where each
   * character is.
   */
  part(word: boolean): Passage | undefined {
    const { $from, $to, empty } = this.#view.state.selection;
    const { parent } = $from;
    if (!parent.isTextblock || !$from.sameParent($to)) return;
    const start = $from.start();
    let words = "";
    const all: number[] = [];
    parent.forEach((node, at) => {
      const text = node.isText
        ? node.text!
        : node.type === type.break
          ? "\n"
          : "";
      for (let i = 0; i < text.length; i++) all.push(start + at + i);
      words += text;
    });
    let [from, to] = [0, words.length];
    if (!empty) {
      from = all.filter((pos) => pos < $from.pos).length;
      to = all.filter((pos) => pos < $to.pos).length;
    } else if (word) {
      const caret = all.filter((pos) => pos < $from.pos).length;
      const letter = /[\p{L}\p{M}\p{N}-]/u;
      for (from = caret; from > 0 && letter.test(words[from - 1]); ) from--;
      for (to = caret; to < words.length && letter.test(words[to]); ) to++;
    }
    const around = words;
    words = words.slice(from, to);
    return words.trim()
      ? { words, around, places: all.slice(from, to), doc: this.doc }
      : undefined;
  }
  /**
   * Put new words in the place of these, only where they differ, so that marks, links and
   * footnotes stay. It is undone in one step. False when the text has changed since.
   */
  rewrite(
    { places, doc }: Passage,
    pieces: { kind: "same" | "del" | "ins"; words: string }[],
  ) {
    const { state } = this.#view;
    if (!this.editable || state.doc !== doc) return false;
    const { tr } = state;
    let at = 0;
    // New words take the form of those they replace, or of those before them.
    let like = 0;
    for (const { kind, words } of pieces) {
      if (kind === "same") {
        at += words.length;
        like = at - 1;
      } else if (kind === "ins") {
        const place = at ? places[at - 1] + 1 : places[0];
        const marks = doc.nodeAt(places[like])?.marks;
        tr.insert(
          tr.mapping.map(place, at ? 1 : -1),
          schema.text(words, marks),
        );
      } else if ((like = at) >= 0)
        for (const end = at + words.length; at < end; at++) {
          const from = tr.mapping.map(places[at], 1);
          // A line break stays. The tool does not see that it is one.
          if (doc.nodeAt(places[at])?.isText) tr.delete(from, from + 1);
        }
    }
    this.#view.dispatch(closeHistory(tr).scrollIntoView());
    this.#view.focus();
    return true;
  }

  /** The look of the first chosen cell, and the sides of all of them that have a line. */
  #cell(state: EditorState) {
    const [first] = chosen(state);
    if (!first) return;
    const { fill, stand } = first.cell.attrs;
    const { has } = linesAt(state);
    return {
      fill: (fill as string) ?? "",
      stand: (stand as string) ?? "",
      lines: sides.filter((side) => has(side)).join(""),
    };
  }
  /** What the toolbar shows of the place where the caret is. */
  get here() {
    const { state } = this.#view;
    const { $from, $to, empty } = state.selection;
    const marks = empty
      ? (state.storedMarks ?? $from.marks())
      : ($from.marksAcross($to) ?? []);
    const link = $from
      .marksAcross(state.doc.resolve(Math.min($from.pos + 1, $from.end())))
      ?.find((m) => m.type === schema.marks.link);
    return {
      style: styleOf(inside(state)),
      block: { ...inside(state).attrs, kind: inside(state).type.name },
      marks: marks.map((m) => m.type.name),
      paint: Object.fromEntries(
        marks.map((m) => [m.type.name, m.attrs.to as string]),
      ),
      align: (inside(state).attrs.align as string) ?? "",
      page: !!inside(state).attrs.page,
      layout: layoutOf(inside(state).attrs),
      bare: isInTable(state) && !!selectedRect(state).table.attrs.bare,
      link: (link?.attrs.to as string) ?? "",
      table: isInTable(state),
      cell: this.#cell(state),
      selected: !empty,
    };
  }
  /** Link the selected words, or change or remove the link under the caret. */
  link(to: string) {
    const { state } = this.#view;
    const { link } = schema.marks;
    let { from, to: end } = state.selection;
    if (to && !safe(to)) return false;
    const { tr } = state;
    if (from === end) {
      const { parent } = state.selection.$from;
      const start = state.selection.$from.start();
      const old = this.here.link;
      parent.forEach((node, at) => {
        const own = node.marks.some(
          (m) => m.type === link && m.attrs.to === old,
        );
        const [a, b] = [start + at, start + at + node.nodeSize];
        if (old && own && a <= from && b >= from) [from, end] = [a, b];
      });
      if (from === end) {
        if (!to) return true;
        tr.insertText(to, from);
        end = from + to.length;
      }
    }
    tr.removeMark(from, end, link);
    if (to) tr.addMark(from, end, link.create({ to }));
    this.#view.dispatch(tr);
    return true;
  }

  /** The headings, with their numbers. */
  outline() {
    const { doc, selection } = this.#view.state;
    const here = Math.min(selection.$head.index(0), count(doc) - 1);
    const found = headingsOf(doc).map(({ index, ...heading }) => ({
      ...heading,
      current: index <= here,
    }));
    const last = found.filter(({ current }) => current).length - 1;
    found.forEach((heading, i) => (heading.current = i === last));
    return found;
  }
  /** Put the caret in a block and bring it into view. */
  #goTo(id: string) {
    const { state } = this.#view;
    let place = -1;
    state.doc.descendants((node, pos) => {
      if (holds(node) && node.attrs.id === id)
        place = pos + 1 + offsetIn(node, 0);
      return place < 0;
    });
    if (place < 0) return;
    const { tr } = state;
    tr.setSelection(TextSelection.create(state.doc, place));
    this.#view.dispatch(tr);
    const near = this.#view.domAtPos(place).node;
    const block = near instanceof HTMLElement ? near : near.parentElement;
    const calm = still();
    block?.scrollIntoView({
      block: "center",
      behavior: calm || state.doc.childCount > 400 ? "auto" : "smooth",
    });
    this.#view.focus();
  }
  goTo(id: string) {
    this.#goTo(id);
  }
  /** The passage that has the caret. */
  passage() {
    const { selection } = this.#view.state;
    const { $head } = selection;
    // A picture has no text for a caret. It is selected instead.
    if (selection instanceof NodeSelection && selection.node.attrs.id)
      return selection.node.attrs.id as string;
    for (let depth = $head.depth; depth > 0; depth--) {
      const { id } = $head.node(depth).attrs;
      if (id) return id as string;
    }
    return "";
  }
  /** The words of a passage, or the description of a picture. */
  words(id: string) {
    let words = "";
    this.doc.descendants((node) => {
      if (node.attrs.id === id)
        words =
          node.textBetween(0, node.content.size, " ") || node.attrs.alt || "";
      return !words;
    });
    return words;
  }
  /** Mark a passage and bring it into view. The caret and the focus stay where they are. */
  point(id: string | null, scroll = true) {
    const { state } = this.#view;
    let place = -1;
    if (id)
      state.doc.descendants((node, pos) => {
        if (node.attrs.id === id) place = pos;
        return place < 0;
      });
    const node = place < 0 ? null : state.doc.nodeAt(place);
    const marks = node
      ? DecorationSet.create(state.doc, [
          Decoration.node(place, place + node.nodeSize, { class: "pointed" }),
        ])
      : DecorationSet.empty;
    this.#view.updateState(state.apply(state.tr.setMeta(pointing, marks)));
    if (!node || !scroll) return;
    const calm = still();
    (this.#view.nodeDOM(place) as HTMLElement | null)?.scrollIntoView({
      block: "center",
      behavior: calm || state.doc.childCount > 400 ? "auto" : "smooth",
    });
  }

  /** Mark every place with these words. Returns how many there are and which one is current. */
  find(query: Query, step = 0) {
    const { state } = this.#view;
    const old = finding.getState(state)!;
    let at = 0;
    const same = (["text", "capitals", "whole"] as const).every(
      (key) => query[key] === old.query[key],
    );
    if (same && old.all.length)
      at = (old.at + step + old.all.length) % old.all.length;
    else {
      const from = state.selection.from;
      at = Math.max(
        search(state.doc, query).findIndex(([start]) => start >= from),
        0,
      );
    }
    const { tr } = state;
    this.#view.dispatch(tr.setMeta(finding, { query, at, all: [] }));
    const now = finding.getState(this.#view.state)!;
    const hit = now.all[now.at];
    if (hit) {
      const near = this.#view.domAtPos(hit[0], 1).node;
      const block = near instanceof HTMLElement ? near : near.parentElement;
      block?.scrollIntoView({ block: "center" });
    }
    return { at: now.all.length ? now.at + 1 : 0, all: now.all.length };
  }
  /** Put other words at the place shown, or everywhere, in one step to undo. */
  replace(words: string, everywhere: boolean) {
    const { state } = this.#view;
    const { query, all, at } = finding.getState(state)!;
    const places = (everywhere ? all : all.slice(at, at + 1)).filter(
      ([from]) => state.doc.nodeAt(from)?.type !== type.object,
    );
    if (!places.length || !this.editable) return 0;
    const { tr } = state;
    for (const [from, to] of [...places].reverse())
      tr.insertText(words, from, to);
    const end = tr.mapping.map(places[0][1]);
    // The new words may hold the old ones. The search goes on after them.
    const next = search(tr.doc, query).findIndex(([start]) => start >= end);
    tr.setMeta(finding, { query, at: Math.max(next, 0), all: [] });
    // Each replacement is undone alone.
    this.#view.dispatch(closeHistory(tr));
    return places.length;
  }
  /** The words of the document, and those of the selection when there is one. */
  get wordCount() {
    const { doc, selection } = this.#view.state;
    return {
      all: countWords(doc),
      chosen: selection.empty
        ? 0
        : countWords(doc, selection.from, selection.to),
    };
  }
  get editable() {
    return this.#view.editable;
  }
  /** Close the search, with the caret on the place it showed. */
  found() {
    const { all, at } = finding.getState(this.#view.state)!;
    const { tr } = this.#view.state;
    if (all[at])
      tr.setSelection(
        tr.doc.nodeAt(all[at][0])?.type === type.object
          ? NodeSelection.create(tr.doc, all[at][0])
          : TextSelection.create(tr.doc, ...all[at]),
      );
    this.#view.dispatch(tr.setMeta(finding, nothing));
    this.#view.focus();
  }
}
