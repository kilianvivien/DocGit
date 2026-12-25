export {};
const en = {
  before: "Original",
  changes: "Changes",
  after: "Returned",
  settings: "Settings",
  heading: "Appearance",
  dark: "Dark mode",
  done: "Done",
  examples: "Sample drafts",
  language: "Français",
  sidebar: "Sidebar",
  status: "Read-only sample",
  review: "Duplicate or uncertain match · Review required",
  error: "Could not load sample drafts. Reload to try again.",
};
const fr: typeof en = {
  before: "Original",
  changes: "Modifications",
  after: "Retour",
  settings: "Réglages",
  heading: "Apparence",
  dark: "Mode sombre",
  done: "Fermer",
  examples: "Exemples de projets",
  language: "English",
  sidebar: "Volet latéral",
  status: "Exemple en lecture seule",
  review: "Correspondance incertaine ou multiple · À vérifier",
  error:
    "Impossible de charger les exemples. Rechargez la page pour réessayer.",
};
type Row = {
  from?: number;
  review?: boolean;
  runs?: ["same" | "ins" | "del", string][];
};
type Draft = {
  title: string;
  lang: string;
  before: string[];
  after: string[];
  rows: Row[];
};
const el = (id: string) => document.getElementById(id)!;
const article = document.querySelector("article")!;
const dialog = document.querySelector("dialog")!;
const views = ["before", "changes", "after"] as const;
let view: (typeof views)[number] = "changes";
let copy = navigator.language.startsWith("fr") ? fr : en;
let draft: Draft | undefined;
let failed = false;

function select(next: Draft) {
  draft = next;
  for (const button of el("list").children) {
    button.setAttribute(
      "aria-pressed",
      String(button.textContent === next.title),
    );
  }
  render();
}

function render() {
  document.documentElement.lang = copy === en ? "en" : "fr";
  for (const key of [
    ...views,
    "settings",
    "heading",
    "dark",
    "done",
    "examples",
    "language",
  ] as const) {
    el(key).textContent = copy[key];
  }
  el("toggle").setAttribute("aria-label", copy.sidebar);
  el("language").lang = copy === en ? "fr" : "en";
  for (const key of views)
    el(key).setAttribute("aria-pressed", String(view === key));
  el("status").textContent = failed
    ? copy.error
    : copy.status + " · " + copy[view];
  if (!draft) return;
  article.lang = draft.lang;
  const title = document.createElement("h1");
  title.textContent = draft.title;
  article.replaceChildren(title);
  const lines = view === "before" ? draft.before : draft.after;
  for (const [i, text] of lines.entries()) {
    const block = document.createElement(
      text.startsWith("Article ") ? "h2" : "p",
    );
    const row = draft.rows[i];
    if (view === "changes" && row.runs) {
      for (const [kind, value] of row.runs) {
        const part = document.createElement(kind === "same" ? "span" : kind);
        part.textContent = value;
        block.append(part);
      }
    } else {
      block.textContent = text;
      if (view === "changes" && row.review) {
        const note = document.createElement("small");
        note.lang = document.documentElement.lang;
        note.textContent = copy.review;
        block.append(note);
      }
    }
    article.append(block);
  }
}

function sidebar(show: boolean) {
  el("sidebar").hidden = !show;
  el("toggle").setAttribute("aria-expanded", String(show));
}
function theme(dark: boolean) {
  document.documentElement.dataset.theme = dark ? "dark" : "light";
  el("dark").setAttribute("aria-pressed", String(dark));
}
sidebar(!matchMedia("(max-width: 760px)").matches);
theme(matchMedia("(prefers-color-scheme: dark)").matches);
el("toggle").onclick = () => sidebar(el("sidebar").hidden);
el("dark").onclick = () =>
  theme(document.documentElement.dataset.theme !== "dark");
el("settings").onclick = () => dialog.showModal();
el("language").onclick = () => {
  copy = copy === en ? fr : en;
  render();
};
for (const key of views)
  el(key).onclick = () => {
    view = key;
    render();
  };
render();

try {
  const { instance } = await WebAssembly.instantiateStreaming(
    fetch("docgit_core.wasm"),
  );
  const wasm = instance.exports as {
    memory: WebAssembly.Memory;
    samples_ptr(): number;
    samples_len(): number;
  };
  const address = wasm.samples_ptr();
  const data = new Uint8Array(wasm.memory.buffer, address, wasm.samples_len());
  const samples: Draft[] = JSON.parse(new TextDecoder().decode(data));
  for (const sample of samples) {
    const button = document.createElement("button");
    button.textContent = sample.title;
    button.lang = sample.lang;
    button.onclick = () => select(sample);
    el("list").append(button);
  }
  select(samples[0]);
} catch {
  failed = true;
  render();
}
