// Each operation runs on the preceding draft. Keep its inputs, not positions:
// the person may type elsewhere or decline an independent part of the task.
import { EditorState, type Transaction } from "prosemirror-state";
import type { Node } from "prosemirror-model";
import { count, fresh, partAt } from "../editor.js";
import {
  type Edit,
  type Format,
  type NewPassage,
  type Place,
  plainOf,
  Refusal,
  replaceWords,
  insertPassages,
  deletePassages,
  movePassage,
  stylePassages,
  formatPassage,
  editTable,
} from "../passages.js";

type Action =
  | { kind: "replace"; edit: Edit }
  | ({ kind: "insert"; passages: NewPassage[] } & Place)
  | { kind: "delete"; passage: string }
  | ({ kind: "move"; passage: string; section?: boolean } & Place)
  | { kind: "style"; passage: string; style: string; level?: number }
  | { kind: "format"; format: Format }
  | { kind: "table"; cell: string; action: string };

type Operation = {
  targets?: string[];
  action: Action;
  ids: string[];
  order: number;
};
type Item = {
  article?: string;
  keys: string[];
  before: string;
  words: string;
  after: string;
  operations: Operation[];
  skip?: boolean;
  changed?: boolean;
};
export type Proposals = {
  kind: "proposals";
  branch: string;
  items: Item[];
  state?: "applied" | "discarded";
  problem?: boolean;
};

// Arguments have passed the same schema check as an immediate edit.
export function actions(name: string, args: any): Action[] | undefined {
  switch (name) {
    case "docgit_replace_text":
      return args.edits.map((edit: Edit) => ({ kind: "replace", edit }));
    case "docgit_insert":
      return [{ ...args, kind: "insert" }];
    case "docgit_move":
      return [{ ...args, kind: "move" }];
    case "docgit_delete":
      return args.passages.map((passage: string) => ({
        kind: "delete",
        passage,
      }));
    case "docgit_set_style":
      return args.passages.map((passage: string) => ({
        kind: "style",
        passage,
        style: args.style,
        level: args.level,
      }));
    case "docgit_format":
      return args.formats.map((format: Format) => ({ kind: "format", format }));
    case "docgit_edit_table":
      return [{ ...args, kind: "table" }];
  }
}

function run(target: Transaction, op: Operation) {
  // A move maps its destination through its own deletion only.
  const state = EditorState.create({ doc: target.doc });
  const tr = state.tr;
  const a = op.action;
  if (
    op.targets &&
    JSON.stringify(affected(state.doc, a)) !== JSON.stringify(op.targets)
  )
    throw new Refusal("The section or destination changed. Review it again.");
  switch (a.kind) {
    case "replace":
      replaceWords(tr, [a.edit]);
      break;
    case "insert":
      insertPassages(tr, a, a.passages);
      break;
    case "delete":
      deletePassages(tr, [a.passage]);
      break;
    case "style":
      stylePassages(tr, [a.passage], a.style, a.level);
      break;
    case "format":
      formatPassage(tr, a.format);
      break;
    case "move":
      movePassage(tr, a.passage, a, !!a.section);
      break;
    case "table":
      editTable(tr, state, a.cell, a.action);
      break;
  }
  if (!tr.docChanged) throw new Refusal("Nothing to change.");
  // New passages and cells must keep the IDs returned by docgit_read,
  // even when a conversation is reopened or some earlier items are skipped.
  if (["insert", "delete", "table"].includes(a.kind)) {
    const known = new Set<string>();
    state.doc.descendants((n) => {
      if (n.attrs.id) known.add(n.attrs.id);
    });
    let i = 0;
    tr.doc.descendants((node, pos) => {
      if (!("id" in node.attrs) || known.has(node.attrs.id)) return;
      const id = op.ids[i++] ?? fresh();
      if (known.has(id)) throw new Refusal("The draft has conflicting IDs.");
      tr.setNodeAttribute(pos, "id", id);
      op.ids[i - 1] = id;
    });
    if (i !== op.ids.length) throw new Refusal("The structure changed.");
  }
  for (const step of tr.steps) target.step(step);
}

function blocks(doc: Node) {
  const nodes = doc.children.slice(0, count(doc));
  const notes = doc.childCount > nodes.length ? doc.lastChild!.children : [];
  return [...nodes, ...notes];
}
function key(doc: Node, id: string): string {
  for (const node of blocks(doc)) {
    if (node.attrs.id === id) return id;
    if (node.type.name === "table") {
      let found = false;
      node.descendants((n) => {
        found ||= n.attrs.id === id;
      });
      if (found) return node.attrs.id;
    }
  }
  throw new Refusal("The passage is no longer available.");
}
function affected(doc: Node, a: Action) {
  const ids: string[] = [];
  if (a.kind === "insert" || a.kind === "move") {
    const anchor = a.after || a.before || doc.child(count(doc) - 1).attrs.id;
    ids.push(key(doc, anchor));
  }
  if (a.kind === "move" && a.section) {
    const id = key(doc, a.passage);
    const i = doc.children.findIndex((n) => n.attrs.id === id);
    ids.push(
      ...doc.children.slice(i, partAt(doc, i).end).map((n) => n.attrs.id),
    );
  } else if (a.kind !== "insert") {
    ids.push(
      key(
        doc,
        a.kind === "replace"
          ? a.edit.passage
          : a.kind === "format"
            ? a.format.passage
            : a.kind === "table"
              ? a.cell
              : a.passage,
      ),
    );
  }
  return ids;
}
function snapshot(doc: Node, keys: string[]) {
  const nodes = blocks(doc).filter((n) => keys.includes(n.attrs.id));
  return {
    before: JSON.stringify(nodes.map((n) => n.toJSON())),
    words: nodes
      .map((n) =>
        n.type.name === "table"
          ? n.children
              .map((row) => row.children.map((c) => c.textContent).join(" | "))
              .join("\n")
          : n.isTextblock
            ? plainOf(n)
            : n.attrs.words || n.attrs.alt || "◇",
      )
      .join("\n"),
  };
}

export function replay(tr: Transaction, set: Proposals) {
  for (const item of set.items) {
    if (item.skip) continue;
    if (snapshot(tr.before, item.keys).before !== item.before)
      throw new Refusal(
        "The draft is out of date. Wait for the person to review it.",
      );
  }
  const ops = set.items
    .filter((i) => !i.skip)
    .flatMap((i) => i.operations)
    .sort((a, b) => a.order - b.order);
  for (const op of ops) run(tr, op);
}
export function draft(doc: Node, set: Proposals) {
  const tr = EditorState.create({ doc }).tr;
  replay(tr, set);
  return tr.doc;
}
export function propose(
  doc: Node,
  branch: string,
  edits: Action[],
  previous?: Proposals,
): Proposals {
  const set: Proposals = previous
    ? structuredClone(previous)
    : { kind: "proposals", branch, items: [] };
  if (set.branch !== branch || !edits.length)
    throw new Refusal("Check the branch and the list of edits.");
  const tr = EditorState.create({ doc }).tr;
  replay(tr, set);
  let order = set.items.reduce((n, i) => n + i.operations.length, 0);
  for (const action of edits) {
    const ids = affected(tr.doc, action);
    const joined = set.items.filter((i) => i.keys.some((k) => ids.includes(k)));
    if (joined.some((i) => i.skip))
      throw new Refusal("The person excluded this passage.");
    const op: Operation = { action, order: order++, ids: [], targets: ids };
    run(tr, op);
    const keys = [
      ...new Set([...joined.flatMap((i) => i.keys), ...ids, ...op.ids]),
    ];
    const operations = [...joined.flatMap((i) => i.operations), op].sort(
      (a, b) => a.order - b.order,
    );
    const article = articleOf(tr.doc, keys) ?? articleOf(doc, keys);
    const item = {
      article,
      keys,
      operations,
      ...snapshot(doc, keys),
      after: snapshot(tr.doc, keys).words,
    };
    if (joined.length) {
      Object.assign(joined[0], item);
      set.items = set.items.filter(
        (i) => i === joined[0] || !joined.includes(i),
      );
    } else set.items.push(item);
  }
  return set;
}
export function review(doc: Node, set: Proposals) {
  let current = true;
  for (const item of set.items) {
    if (item.skip) continue;
    try {
      const live = snapshot(doc, item.keys);
      const tr = EditorState.create({ doc }).tr;
      for (const op of item.operations) {
        if (affected(tr.doc, op.action).some((id) => !item.keys.includes(id)))
          throw new Refusal("The section changed.");
        run(tr, op);
      }
      const after = snapshot(tr.doc, item.keys).words;
      if (live.before === item.before && after === item.after) continue;
      Object.assign(item, live, { after, changed: true });
    } catch {
      item.changed = true;
      set.problem = true;
    }
    current = false;
  }
  return current;
}

// Conversations saved by earlier builds of the branch contained only substitutions.
export function upgradeDraft(set: Proposals) {
  let order = 0;
  for (const item of set.items) {
    const old = item as Item & { edits?: Edit[]; passage?: string };
    if (!item.operations && old.edits && old.passage) {
      item.keys = [old.passage];
      item.before = "[" + item.before + "]";
      item.operations = old.edits.map((edit) => ({
        order: order++,
        ids: [],
        action: { kind: "replace", edit },
      }));
      delete old.edits;
      delete old.passage;
    }
  }
}

function articleOf(doc: Node, keys: string[]) {
  let title: string | undefined;
  for (const node of doc.children) {
    if (node.type.name === "heading") title = plainOf(node);
    if (keys.includes(node.attrs.id)) return title;
  }
}
