export {};
const en = {
  paste: "Compare texts",
  pasteTitle: "Compare two texts",
  personal: "My comparison",
  privacy:
    "Plain text only. Each line is a block. Text stays in this tab and is lost on reload.",
  source: "Original text",
  returned: "Returned text",
  cancel: "Cancel",
  compare: "Compare",
  empty: "Enter both texts.",
  limit:
    "Each text can have up to 80 lines, 512 characters per line and 8 KiB in UTF-8.",
  invalid: "Comparison failed. Your input is still here.",
  busy: "Comparing…",
  omissions: "Unmatched original lines · Check for omissions or rewrites",
  local: "Local comparison",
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
  paste: "Comparer des textes",
  pasteTitle: "Comparer deux textes",
  personal: "Ma comparaison",
  privacy:
    "Texte brut uniquement. Chaque ligne forme un bloc. Les textes restent dans cet onglet et sont perdus au rechargement.",
  source: "Texte original",
  returned: "Texte reçu",
  cancel: "Annuler",
  compare: "Comparer",
  empty: "Saisissez les deux textes.",
  limit:
    "Chaque texte est limité à 80 lignes, 512 caractères par ligne et 8 Kio en UTF-8.",
  invalid:
    "Échec de la comparaison. Vos textes sont conservés dans le formulaire.",
  busy: "Comparaison en cours…",
  omissions:
    "Lignes originales sans correspondance · Vérifier les omissions ou reformulations",
  local: "Comparaison locale",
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
let personal: Draft | undefined;
const editor = document.querySelector<HTMLDialogElement>("#editor")!;
const [source, returned] = editor.querySelectorAll("textarea");
const submit = document.querySelector<HTMLButtonElement>("#compare")!;
const unmatched = el("unmatched").querySelector("ol")!;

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
    "paste",
    "pasteTitle",
    "personal",
    "source",
    "returned",
    "privacy",
    "cancel",
    "compare",
    "omissions",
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
    : (personal && draft === personal ? copy.local : copy.status) +
      " · " +
      copy[view];
  if (!draft) return;
  article.lang = draft.lang;
  const title = document.createElement("h1");
  el("personal").setAttribute("aria-pressed", String(draft === personal));
  title.textContent = draft === personal ? copy.personal : draft.title;
  unmatched.replaceChildren();
  if (view === "changes") {
    const paired = new Set(draft.rows.map((row) => row.from));
    draft.before.forEach((text, index) => {
      if (paired.has(index)) return;
      const item = document.createElement("li");
      item.value = index + 1;
      item.lang = draft!.lang;
      item.textContent = text;
      unmatched.append(item);
    });
  }
  el("unmatched").hidden = !unmatched.childElementCount;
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
  const { instance, module } = await WebAssembly.instantiateStreaming(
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
  el("paste").removeAttribute("disabled");
  el("paste").onclick = () => {
    source.value = personal?.before.join("\n") ?? "";
    returned.value = personal?.after.join("\n") ?? "";
    editor.showModal();
  };
  el("personal").onclick = () => select(personal!);
  el("cancel").onclick = () => editor.close();

  let worker: Worker | undefined;
  function stop(message = "") {
    worker?.terminate();
    worker = undefined;
    submit.disabled = source.readOnly = returned.readOnly = false;
    el("feedback").textContent = message;
  }
  editor.onclose = () => {
    stop();
    source.value = returned.value = "";
  };
  editor.querySelector("form")!.onsubmit = (event) => {
    event.preventDefault();
    if (worker) return;
    if (source.value.length > 8192 || returned.value.length > 8192) {
      stop(copy.limit);
      return;
    }
    submit.disabled = source.readOnly = returned.readOnly = true;
    el("feedback").textContent = copy.busy;
    try {
      const task = new Worker("worker.js", { type: "module" });
      worker = task;
      task.onerror = () => {
        if (task === worker) stop(copy.invalid);
      };
      task.onmessage = ({ data }) => {
        if (task !== worker || !editor.open) return;
        if (data.error) {
          stop(
            data.error === "empty"
              ? copy.empty
              : data.error === "limit"
                ? copy.limit
                : copy.invalid,
          );
          return;
        }
        personal = { ...data, lang: "", title: "" };
        el("personal").hidden = false;
        view = "changes";
        select(personal!);
        editor.close();
      };
      task.postMessage({ module, before: source.value, after: returned.value });
    } catch {
      stop(copy.invalid);
    }
  };
} catch {
  failed = true;
  render();
}
