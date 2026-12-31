// The text as a list of passages, for whoever works on it from outside the page: what each one says,
// and edits of the passages by their IDs. An edit keeps the IDs, the marks and the footnotes.
import type { Node } from "prosemirror-model";
import {
  type Command,
  type EditorState,
  TextSelection,
  type Transaction,
} from "prosemirror-state";
import {
  addColumnAfter,
  addRowAfter,
  deleteColumn,
  deleteRow,
  deleteTable,
} from "prosemirror-tables";
import {
  type Block,
  type Editor,
  bodiesOf,
  BREAK,
  count,
  fresh,
  holds,
  NOTE,
  numbersOf,
  offsetIn,
  partAt,
  put,
  safe,
  said,
  schema,
  setStyle,
  styleOf,
  styles,
  toDocument,
} from "./editor.js";

/** Something that cannot be done, in words for the one who asked. */
export class Refusal extends Error {}
const refuse = (why: string): never => {
  throw new Refusal(why);
};

export type Passage = {
  id: string;
  style: string;
  /** The number that the page shows before it. */
  number?: string;
  level?: number;
  text?: string;
  rows?: { id: string; text: string }[][];
  notes?: { id: string; text: string }[];
  align?: string;
  new_page?: true;
  format?: { text: string; marks: string[] }[];
};

/** The words of a passage. A footnote shows as its place alone, and a line break as a new line. */
export const plainOf = (node: Node) =>
  said(node, 0, node.content.size)
    .replaceAll(NOTE, "⟦note⟧")
    .replaceAll(BREAK, "\n");

export const asDocument = (blocks: Block[]) => toDocument(blocks);

export function passagesOf(doc: Node, format = false): Passage[] {
  const bodies = bodiesOf(doc);
  const labels = new Map(numbersOf(doc).map(({ id, n }) => [id, n]));
  const notesOf = (node: Node) => {
    const notes: { id: string; text: string }[] = [];
    node.descendants((ref) => {
      const body = ref.type.name === "ref" && bodies.get(ref.attrs.id);
      if (body) notes.push({ id: ref.attrs.id, text: plainOf(body) });
    });
    return notes.length ? { notes } : {};
  };
  return doc.children.slice(0, count(doc)).map((node) => {
    const { id, align, page, level } = node.attrs;
    const about = {
      ...(align && { align }),
      ...(page && { new_page: true as const }),
    };
    if (node.type.name === "table")
      return {
        id,
        style: "table",
        rows: node.children.map((row) =>
          row.children.map((cell) => ({
            id: cell.firstChild!.attrs.id as string,
            text: plainOf(cell.firstChild!),
          })),
        ),
        ...notesOf(node),
      };
    if (!node.isTextblock)
      return {
        id,
        style: node.type.name,
        ...(node.attrs.alt && { text: node.attrs.alt }),
        ...(node.type.name === "object" && { text: node.attrs.words }),
        ...about,
      };
    const number = labels.get(id);
    const style = styleOf(node) || node.type.name;
    const marked: { text: string; marks: string[] }[] = [];
    if (format)
      node.forEach((child) => {
        if (child.isText && child.marks.length)
          marked.push({
            text: child.text!,
            marks: child.marks.map(
              (m) => m.type.name + (m.attrs.to ? ":" + m.attrs.to : ""),
            ),
          });
      });
    return {
      id,
      style,
      ...(number && { number }),
      ...(level > 1 && !/^heading/.test(style) && { level }),
      text: plainOf(node),
      ...about,
      ...notesOf(node),
      ...(marked.length && { format: marked }),
    };
  });
}

/** A block of text with this ID: a paragraph, a cell or a footnote. */
function textAt(doc: Node, id: string) {
  let found: { node: Node; pos: number } | undefined;
  doc.descendants((node, pos) => {
    if (holds(node) && node.attrs.id === id) found = { node, pos };
    return !found;
  });
  return (
    found ??
    refuse(
      `There is no passage of text with the ID ${JSON.stringify(id)}. Read the text again: IDs come from docgit_read.`,
    )
  );
}
/** The block of the page that has this passage, or is it. */
function blockAt(doc: Node, id: string) {
  let pos = 0;
  for (let i = 0; i < count(doc); i++) {
    const node = doc.child(i);
    let inside = node.attrs.id === id;
    if (!inside && node.type.name === "table")
      node.descendants((cell) => {
        inside ||= cell.attrs.id === id;
      });
    if (inside) return { node, pos, index: i };
    pos += node.nodeSize;
  }
  return refuse(
    `There is no passage with the ID ${JSON.stringify(id)}. Read the text again: IDs come from docgit_read.`,
  );
}
const clean = (text: string) =>
  text.replace(/\r\n?/g, "\n").replace(/[\0\ufffc]/g, "");
const pieces = (text: string, marks: Node["marks"] = []) =>
  clean(text)
    .split(/[\n\u2028]/)
    .flatMap((line, i) => [
      ...(i ? [schema.nodes.break.create()] : []),
      ...(line ? [schema.text(line, marks)] : []),
    ]);

/** Where these words are in the passage. They must be there exactly once. */
export function wordsAt(node: Node, words: string): [number, number] {
  const text = said(node, 0, node.content.size);
  const wanted = clean(words).replaceAll("\n", BREAK);
  if (!wanted) {
    if (text)
      refuse("`old` is empty, but the passage has text. Give words of it.");
    return [0, 0];
  }
  if (wanted.includes("⟦note⟧"))
    refuse(
      "Leave the footnote marker ⟦note⟧ out of the words to change. Change the words before and after it one by one.",
    );
  const at = text.indexOf(wanted);
  if (at < 0)
    refuse(
      `The passage does not have the words ${JSON.stringify(words)}. It says: ${JSON.stringify(plainOf(node))}`,
    );
  if (text.indexOf(wanted, at + 1) >= 0)
    refuse(
      `The words ${JSON.stringify(words)} are more than once in the passage. Give more of the words around them.`,
    );
  return [at, at + wanted.length];
}

export type Edit = { passage: string; old: string; new: string };
export function replaceWords(tr: Transaction, edits: Edit[]) {
  for (const { passage, old, new: next } of edits) {
    const { node, pos } = textAt(tr.doc, passage);
    let [from, to] = wordsAt(node, old);
    const was = said(node, from, to);
    let now = clean(next).replaceAll("\n", BREAK);
    if (now.includes("⟦note⟧"))
      refuse("A footnote cannot be written this way. Leave ⟦note⟧ out.");
    // Only what differs is replaced, so the rest keeps its marks and its comments.
    let same = 0;
    while (same < was.length && same < now.length && was[same] === now[same])
      same++;
    // Never between the two halves of one character.
    if (/[\ud800-\udbff]/.test(was[same - 1] ?? "")) same--;
    let end = 0;
    while (
      end < was.length - same &&
      end < now.length - same &&
      was[was.length - 1 - end] === now[now.length - 1 - end]
    )
      end++;
    if (/[\udc00-\udfff]/.test(was[was.length - end] ?? "")) end--;
    from += same;
    to -= end;
    now = now.slice(same, now.length - end);
    const [start, stop] = [from, to].map((n) => pos + 1 + offsetIn(node, n));
    const marks =
      start < stop
        ? (tr.doc.resolve(start).marksAcross(tr.doc.resolve(stop)) ?? [])
        : tr.doc.resolve(start).marks();
    if (start < stop || now) put(tr, start, stop, now, marks);
  }
  return edits.map(({ passage }) => passage);
}

export type NewPassage = {
  style?: string;
  text?: string;
  level?: number;
  rows?: string[][];
};
export const styleNames = Object.keys(styles);
const checkStyle = (name: string) =>
  name in styles ||
  refuse(
    `There is no style ${JSON.stringify(name)}. The styles are: ${styleNames.join(", ")}.`,
  );
function made({ style = "paragraph", text = "", level, rows }: NewPassage) {
  if (style === "table") {
    const width = Math.max(0, ...(rows ?? []).map((row) => row.length));
    if (!rows?.length || !width || rows.length * width > 5000)
      return refuse(
        "A table needs `rows`: a list of rows, each a list of texts.",
      );
    const { table, table_row, table_header, table_cell, cell, line } =
      schema.nodes;
    const lines = (text: string) =>
      clean(text)
        .split(/[\n\u2028]/)
        .map((text) => line.create(null, pieces(text)));
    return table.create(
      { id: fresh() },
      rows.map((row, i) =>
        table_row.create(
          null,
          Array.from({ length: width }, (_, c) =>
            (i ? table_cell : table_header).create(
              null,
              cell.create({ id: fresh() }, lines(String(row[c] ?? ""))),
            ),
          ),
        ),
      ),
    );
  }
  checkStyle(style);
  const [kind, attrs] = styles[style];
  return schema.nodes[kind].create(
    {
      id: fresh(),
      level: Math.min(Math.max(level ?? (kind === "heading" ? 2 : 1), 1), 4),
      ...attrs,
    },
    pieces(text),
  );
}
export type Place = { after?: string; before?: string };
function placeOf(doc: Node, { after, before }: Place) {
  if (after && before) refuse("Give `after` or `before`, not both.");
  const id = after ?? before;
  // Without a place, at the end, before the footnotes.
  if (!id)
    return doc.children
      .slice(0, count(doc))
      .reduce((sum, node) => sum + node.nodeSize, 0);
  const { node, pos } = blockAt(doc, id);
  return after ? pos + node.nodeSize : pos;
}
export function insertPassages(
  tr: Transaction,
  place: Place,
  passages: NewPassage[],
) {
  if (!passages.length) refuse("There is nothing to insert.");
  const nodes = passages.map(made);
  const last = tr.doc.child(count(tr.doc) - 1);
  const only = count(tr.doc) === 1 && last.isTextblock && !last.content.size;
  // A project without a text yet has one empty paragraph.
  if (only) tr.replaceWith(0, last.nodeSize, nodes);
  else tr.insert(placeOf(tr.doc, place), nodes);
  return nodes.map((node) => node.attrs.id as string);
}
export function deletePassages(tr: Transaction, ids: string[]) {
  for (const id of ids) {
    const { node, pos } = blockAt(tr.doc, id);
    if (node.attrs.id !== id)
      refuse(
        "This is a cell of a table. Empty it with docgit_replace_text, or use docgit_edit_table.",
      );
    if (count(tr.doc) === 1)
      tr.replaceWith(
        pos,
        pos + node.nodeSize,
        schema.nodes.paragraph.create({ id: fresh() }),
      );
    else tr.delete(pos, pos + node.nodeSize);
  }
}
export function stylePassages(
  tr: Transaction,
  ids: string[],
  name: string,
  level?: number,
) {
  checkStyle(name);
  if (level !== undefined && !(level >= 1 && level <= 4))
    refuse("The level goes from 1 to 4.");
  for (const id of ids) {
    const { node, pos } = blockAt(tr.doc, id);
    if (!node.isTextblock) refuse("Only a passage of text has a style.");
    setStyle(tr, pos, pos + node.nodeSize, name, level);
  }
}
export const markNames = Object.keys(schema.marks);
export type Format = {
  passage: string;
  words?: string;
  mark?: string;
  value?: string;
  remove?: boolean;
  align?: string;
  new_page?: boolean;
};
export function formatPassage(tr: Transaction, format: Format) {
  const { passage, words, mark, value, remove, align, new_page } = format;
  const { node, pos } = textAt(tr.doc, passage);
  if (mark) {
    const kind =
      schema.marks[mark] ??
      refuse(
        `There is no mark ${mark}. The marks are: ${markNames.join(", ")}.`,
      );
    const [from, to] = words ? wordsAt(node, words) : [0, node.content.size];
    const [start, end] = [from, to].map((n) => pos + 1 + offsetIn(node, n));
    if (remove) tr.removeMark(start, end, kind);
    else {
      const needs = "to" in (kind.spec.attrs ?? {});
      if (needs && !value) refuse(`The mark ${mark} needs a \`value\`.`);
      if (mark === "link" && !safe(value!))
        refuse("A link starts with https://, http:// or mailto:.");
      // The page itself reads the value, as it does for a pasted text.
      const known = needs && (kind.spec as any).known;
      if (known && !known.test(value!))
        refuse(`${JSON.stringify(value)} is not a value of the mark ${mark}.`);
      tr.addMark(start, end, kind.create(needs ? { to: value } : null));
    }
  }
  if (align !== undefined) {
    if (!["left", "center", "right", "justify"].includes(align))
      refuse("The alignment is left, center, right or justify.");
    const to = { left: null, right: "end" }[align as "left"];
    const way = to === undefined ? align : to;
    if (node.type.name === "cell")
      node.forEach((_, at) => tr.setNodeAttribute(pos + 1 + at, "align", way));
    else if ("align" in node.attrs) tr.setNodeAttribute(pos, "align", way);
    else refuse("This passage cannot be aligned.");
  }
  if (new_page !== undefined) {
    if (!("page" in node.attrs)) refuse("A page cannot start here.");
    tr.setNodeAttribute(pos, "page", new_page);
  }
}
export function movePassage(
  tr: Transaction,
  id: string,
  place: Place,
  section: boolean,
) {
  const { doc } = tr;
  const { pos, index, node } = blockAt(doc, id);
  if (!place.after && !place.before)
    refuse("Give the passage to put it `after` or `before`.");
  const part = section ? partAt(doc, index) : { start: index, end: index + 1 };
  let end = pos;
  for (let i = part.start; i < part.end; i++) end += doc.child(i).nodeSize;
  const to = placeOf(doc, place);
  if (to > pos && to < end) refuse("The place is inside what is to be moved.");
  if (to === pos || to === end) return refuse("It is there already.");
  const moved = doc.slice(pos, end).content;
  tr.delete(pos, end).insert(tr.mapping.map(to), moved);
  return node.attrs.id as string;
}
export const tableActions = {
  add_row: addRowAfter,
  add_column: addColumnAfter,
  delete_row: deleteRow,
  delete_column: deleteColumn,
  delete_table: deleteTable,
} satisfies Record<string, Command>;
export function editTable(
  tr: Transaction,
  state: EditorState,
  cell: string,
  action: string,
) {
  const run =
    tableActions[action as keyof typeof tableActions] ??
    refuse(`The actions are: ${Object.keys(tableActions).join(", ")}.`);
  const { node, pos } = textAt(state.doc, cell);
  if (node.type.name !== "cell") refuse("Give the ID of a cell of the table.");
  const there = state.apply(
    state.tr.setSelection(TextSelection.create(state.doc, pos + 2)),
  );
  let done = false;
  run(there, (made) => {
    for (const step of made.steps) tr.step(step);
    done = true;
  });
  if (!done) refuse("The table cannot be changed this way.");
}

/** The range of these words as the core counts it, for a comment or a proposal. */
export function spotOf(editor: Editor, id: string, words?: string) {
  const { node } = (() => {
    const block = blockAt(editor.doc, id);
    if (words === undefined && !block.node.isTextblock) return block;
    return textAt(editor.doc, id);
  })();
  if (words === undefined)
    return { block: id, from: 0, to: 0, whole: true as const };
  const [from, to] = wordsAt(node, words);
  const text = said(node, 0, node.content.size);
  const chars = (end: number) => [...text.slice(0, end)].length;
  return { block: id, from: chars(from), to: chars(to) };
}

/** The passages under a heading, with the heading. Another passage is alone. */
export function sectionOf(doc: Node, id: string) {
  const { index } = blockAt(doc, id);
  const { start, end } = partAt(doc, index);
  return new Set(
    doc.children.slice(start, end).map((node) => node.attrs.id as string),
  );
}
