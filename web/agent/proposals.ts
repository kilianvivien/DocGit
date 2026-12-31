// A draft is replayed over the live document. Dependent changes in a passage travel together.
import { EditorState } from "prosemirror-state";
import type { Node } from "prosemirror-model";
import { type Edit, plainOf, Refusal, replaceWords } from "../passages.js";

type Item = {
  passage: string;
  before: string;
  words: string;
  after: string;
  edits: Edit[];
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

function passage(doc: Node, id: string) {
  let found: Node | undefined;
  doc.descendants((n) => {
    if (n.attrs.id === id) found = n;
    return !found;
  });
  if (!found) throw new Refusal("The passage is no longer available.");
  return { before: JSON.stringify(found.toJSON()), words: plainOf(found) };
}
export function draft(doc: Node, set: Proposals) {
  const tr = EditorState.create({ doc }).tr;
  for (const item of set.items) {
    if (item.skip) continue;
    if (passage(doc, item.passage).before !== item.before)
      throw new Refusal(
        "The draft is out of date. Wait for the person to review it.",
      );
    replaceWords(tr, item.edits);
  }
  return tr.doc;
}
export function propose(
  doc: Node,
  branch: string,
  edits: Edit[],
  previous?: Proposals,
): Proposals {
  const set: Proposals = previous
    ? structuredClone(previous)
    : { kind: "proposals", branch, items: [] };
  if (set.branch !== branch || !edits.length)
    throw new Refusal("Check the branch and the list of edits.");
  for (const edit of edits) {
    let item = set.items.find((i) => i.passage === edit.passage);
    if (!item) {
      item = {
        passage: edit.passage,
        ...passage(doc, edit.passage),
        after: "",
        edits: [],
      };
      set.items.push(item);
    }
    if (item.skip) throw new Refusal("The person excluded this passage.");
    item.edits.push(edit);
  }
  const next = draft(doc, set);
  for (const item of set.items)
    if (!item.skip) item.after = passage(next, item.passage).words;
  return set;
}
export function review(doc: Node, set: Proposals) {
  let current = true;
  for (const item of set.items) {
    if (item.skip) continue;
    try {
      const live = passage(doc, item.passage);
      if (live.before === item.before) continue;
      const tr = EditorState.create({ doc }).tr;
      replaceWords(tr, item.edits);
      Object.assign(item, live, {
        after: passage(tr.doc, item.passage).words,
        changed: true,
      });
    } catch {
      item.changed = true;
      set.problem = true;
    }
    current = false;
  }
  return current;
}
