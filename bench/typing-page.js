// A 150,000-word document in ProseMirror, typed into while a comparison runs in a worker.
import { Schema } from "prosemirror-model";
import { EditorState, Plugin, TextSelection } from "prosemirror-state";
import { EditorView, Decoration, DecorationSet } from "prosemirror-view";
import { history, undo, redo } from "prosemirror-history";
import { keymap } from "prosemirror-keymap";
import { baseKeymap } from "prosemirror-commands";
import { tableNodes, tableEditing, goToNextCell } from "prosemirror-tables";

const BLOCKS = 6000;
const id = { id: { default: null } };
const withId = (spec) => ({ ...spec, attrs: { ...spec.attrs, ...id } });
const dom = (tag) => ({
  parseDOM: [{ tag, getAttrs: (e) => ({ id: e.dataset.id ?? null }) }],
  toDOM: (n) => [tag, { "data-id": n.attrs.id }, 0],
});
const tables = tableNodes({ tableGroup: "block", cellContent: "paragraph+" });
const schema = new Schema({
  nodes: {
    doc: { content: "block+" },
    paragraph: withId({ group: "block", content: "text*", ...dom("p") }),
    heading: withId({ group: "block", content: "text*", ...dom("h2") }),
    ...tables,
    text: {},
  },
});

// Every block that holds text has one ID, and no two share it. The first holder keeps it,
// so a split keeps the ID on the first part and a pasted copy gets a new one.
let next = 0;
const fresh = () => "n" + (next++).toString(36);
const identities = new Plugin({
  appendTransaction(transactions, before, state) {
    if (!transactions.some((t) => t.docChanged)) return null;
    const seen = new Set();
    let fix = null;
    state.doc.descendants((node, pos) => {
      if (!node.isTextblock) return true;
      if (node.attrs.id && !seen.has(node.attrs.id)) seen.add(node.attrs.id);
      else {
        fix ??= state.tr;
        const value = fresh();
        seen.add(value);
        fix.setNodeAttribute(pos, "id", value);
      }
      return false;
    });
    return fix;
  },
});

// Pasted blocks never keep the ID they were copied with, even if the original was cut.
const pasted = new Plugin({
  props: {
    transformPasted(slice) {
      const strip = (fragment) => {
        const nodes = [];
        fragment.forEach((node) => {
          const inner = node.copy(strip(node.content));
          nodes.push(
            node.isTextblock
              ? node.type.create({ ...node.attrs, id: null }, inner.content)
              : node.isText
                ? node
                : inner,
          );
        });
        return fragment.constructor.from(nodes);
      };
      return new slice.constructor(
        strip(slice.content),
        slice.openStart,
        slice.openEnd,
      );
    },
  },
});

const word = (i, j) => "mot" + ((i * 7919 + j * 239 + i * j * 17) % 8000);
const text = (i) =>
  schema.text(Array.from({ length: 25 }, (_, j) => word(i, j)).join(" "));
const block = (i, type = "paragraph") =>
  schema.node(type, { id: "b" + i }, text(i));

function fixture() {
  const nodes = [];
  let i = 0;
  while (i < BLOCKS) {
    // 100 tables of four cells, spread through the text.
    if (nodes.length % 56 === 40 && i + 4 <= BLOCKS && i < 5900) {
      const cell = () => schema.node("table_cell", null, [block(i++)]);
      const row = () => schema.node("table_row", null, [cell(), cell()]);
      nodes.push(schema.node("table", null, [row(), row()]));
    } else nodes.push(block(i++, i % 20 === 1 ? "heading" : "paragraph"));
  }
  return schema.node("doc", null, nodes);
}

// One changed word in every fifth block, as the Changes view would mark them.
const marks = new Plugin({
  state: {
    init(_, { doc }) {
      const found = [];
      let n = 0;
      doc.descendants((node, pos) => {
        if (!node.isTextblock) return true;
        if (n++ % 5 === 0)
          found.push(Decoration.inline(pos + 1, pos + 8, { class: "changed" }));
        return false;
      });
      return DecorationSet.create(doc, found);
    },
    apply: (tr, set) => set.map(tr.mapping, tr.doc),
  },
  props: {
    decorations(state) {
      return this.getState(state);
    },
  },
});

const started = performance.now();
const view = new EditorView(document.querySelector("#editor"), {
  state: EditorState.create({
    doc: fixture(),
    plugins: [
      history(),
      identities,
      pasted,
      marks,
      keymap({ "Mod-z": undo, "Mod-y": redo, Tab: goToNextCell(1) }),
      keymap(baseKeymap),
      tableEditing(),
    ],
  }),
  // Time spent in the editor itself, without layout and paint.
  dispatchTransaction(tr) {
    const start = performance.now();
    this.updateState(this.state.apply(tr));
    updates.push(performance.now() - start);
  },
});

const samples = [];
const updates = [];
const channel = new MessageChannel();
const painted = [];
channel.port1.onmessage = () => {
  const now = performance.now();
  for (const start of painted.splice(0)) samples.push(now - start);
};
// From the moment the browser received the input to the first task after the next frame.
const measure = (e) => {
  painted.push(e.timeStamp);
  requestAnimationFrame(() => channel.port2.postMessage(0));
};
for (const kind of ["keydown", "compositionstart", "compositionupdate"])
  view.dom.addEventListener(kind, measure, { capture: true });

const blocks = () => {
  const found = [];
  view.state.doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    found.push({ id: node.attrs.id, text: node.textContent, pos });
    return false;
  });
  return found;
};

let worker,
  comparisons = 0;
window.bench = {
  samples,
  updates,
  ready: new Promise((done) =>
    requestAnimationFrame(() =>
      setTimeout(() => done(performance.now() - started)),
    ),
  ),
  blocks,
  comparisons: () => comparisons,
  caret(blockId, offset) {
    const found = blocks().find((b) => b.id === blockId);
    const at = found.pos + 1 + (offset < 0 ? found.text.length : offset);
    view.dispatch(
      view.state.tr
        .setSelection(TextSelection.create(view.state.doc, at))
        .scrollIntoView(),
    );
    view.focus();
  },
  select(first, last) {
    const all = blocks();
    const [a, b] = [first, last].map((x) => all.find((y) => y.id === x));
    view.dispatch(
      view.state.tr.setSelection(
        TextSelection.create(
          view.state.doc,
          a.pos + 1,
          b.pos + 1 + b.text.length,
        ),
      ),
    );
    view.focus();
  },
  // Keep the real comparison core busy in its worker for as long as people type.
  async compare() {
    const side = (shift) =>
      Array.from({ length: 80 }, (_, i) =>
        Array.from({ length: 12 }, (_, j) => word(i, j + (j === 5) * shift)),
      )
        .map((words) => words.join(" "))
        .join("\n");
    const module = await WebAssembly.compileStreaming(
      fetch("./docgit_core.wasm"),
    );
    worker = new Worker("./worker.js", { type: "module" });
    const send = () =>
      worker.postMessage({ module, before: side(0), after: side(1) });
    worker.onmessage = ({ data }) => {
      if (data.rows?.length !== 80) throw Error("Comparison failed");
      comparisons++;
      send();
    };
    send();
  },
};
