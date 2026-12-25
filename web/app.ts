import {
  describeStorage,
  hideProject,
  setLanguage,
  startProjects,
} from "./projects.js";
const en = {
  space: "Space",
  nbsp: "Nonbreaking space",
  narrow: "Narrow nonbreaking space",
  tab: "Tab",
  reviewTitle: "Review matches",
  reviewHint:
    "Choose an original line for each uncertain match or addition. Each original can be used once. Automatic restores the initial comparison.",
  automatic: "Automatic",
  added: "New line",
  manual: "Linked to original line",
  line: "Returned line",
  blank: "Blank line",
  apply: "Apply matches",
  pending: "Unresolved",
  reviewError:
    "Could not apply matches. Your previous comparison is unchanged.",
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
  settings: "Settings…",
  heading: "Settings",
  languageTitle: "Language",
  lookTitle: "Appearance",
  auto: "Automatic",
  light: "Light",
  dark: "Dark",
  storageTitle: "Storage",
  more: "More",
  compareTexts: "Compare two texts",
  done: "Done",
  examples: "Sample drafts",
  sidebar: "Sidebar",
  status: "Read-only sample",
  review: "Duplicate or uncertain match · Review required",
  error: "Could not load sample drafts. Reload to try again.",
};
const fr: typeof en = {
  space: "Espace",
  nbsp: "Espace insécable",
  narrow: "Espace fine insécable",
  tab: "Tabulation",
  reviewTitle: "Vérifier les correspondances",
  reviewHint:
    "Choisissez une ligne originale pour chaque correspondance incertaine ou ajout. Chaque ligne originale ne peut servir qu’une fois. Automatique rétablit la comparaison initiale.",
  automatic: "Automatique",
  added: "Nouvelle ligne",
  manual: "Liée à la ligne originale",
  line: "Ligne reçue",
  blank: "Ligne vide",
  apply: "Appliquer",
  pending: "À vérifier",
  reviewError:
    "Impossible d’appliquer les correspondances. La comparaison précédente reste inchangée.",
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
  settings: "Réglages…",
  heading: "Réglages",
  languageTitle: "Langue",
  lookTitle: "Apparence",
  auto: "Automatique",
  light: "Clair",
  dark: "Sombre",
  storageTitle: "Stockage",
  more: "Plus",
  compareTexts: "Comparer deux textes",
  done: "Fermer",
  examples: "Exemples de projets",
  sidebar: "Volet latéral",
  status: "Exemple en lecture seule",
  review: "Correspondance incertaine ou multiple · À vérifier",
  error:
    "Impossible de charger les exemples. Rechargez la page pour réessayer.",
};
type Row = {
  choice?: number;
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
/** A choice kept on this device. Some browsers refuse, and the page still works. */
function keep(key: string, value?: string) {
  try {
    if (value !== undefined) localStorage.setItem("docgit-" + key, value);
    return localStorage.getItem("docgit-" + key);
  } catch {
    return null;
  }
}
const article = document.querySelector("article")!;
const dialog = document.querySelector<HTMLDialogElement>("#preferences")!;
const views = ["before", "changes", "after"] as const;
let view: (typeof views)[number] = "changes";
let copy = (keep("language") ?? navigator.language).startsWith("fr") ? fr : en;
let draft: Draft | undefined;
let failed = false;
let personal: Draft | undefined;
const editor = document.querySelector<HTMLDialogElement>("#editor")!;
const [source, returned] = editor.querySelectorAll("textarea");
const submit = document.querySelector<HTMLButtonElement>("#compare")!;
const reviewDialog =
  document.querySelector<HTMLDialogElement>("#reviewDialog")!;
const decisions = el("decisions");
const apply = document.querySelector<HTMLButtonElement>("#apply")!;
const newLine = 255;
const unmatched = el("unmatched").querySelector("ol")!;

function showComparison(visible: boolean) {
  el("comparison").hidden = el("views").hidden = !visible;
  if (visible) el("start").hidden = true;
}
function select(next: Draft) {
  hideProject();
  showComparison(true);
  draft = next;
  for (const button of el("list").children) {
    button.setAttribute(
      "aria-pressed",
      String(button.textContent === next.title),
    );
  }
  render();
}

// Keep the actual whitespace in the DOM for copying and reconstructing the draft.
function describeSpace(value: string) {
  const first = value[0];
  if (!first || first.repeat(value.length) !== value) return;
  const name = {
    " ": copy.space,
    "\u00a0": copy.nbsp,
    "\u202f": copy.narrow,
    "\t": copy.tab,
  }[first];
  if (name) return value.length === 1 ? name : name + " × " + value.length;
}

function render() {
  document.documentElement.lang = copy === en ? "en" : "fr";
  for (const key of [
    ...views,
    "reviewTitle",
    "reviewHint",
    "apply",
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
    "languageTitle",
    "lookTitle",
    "auto",
    "light",
    "dark",
    "storageTitle",
    "compareTexts",
    "done",
    "examples",
  ] as const) {
    // A button with an icon keeps its words in a span.
    (el(key).querySelector("span") ?? el(key)).textContent = copy[key];
  }
  el("more").setAttribute("aria-label", copy.more);
  el("english").setAttribute("aria-pressed", String(copy === en));
  el("french").setAttribute("aria-pressed", String(copy === fr));
  el("toggle").setAttribute("aria-label", copy.sidebar);
  for (const key of views)
    el(key).setAttribute("aria-pressed", String(view === key));
  if (failed) {
    el("start").hidden = true;
    el("comparison").hidden = false;
  }
  el("status").textContent = failed
    ? copy.error
    : (personal && draft === personal ? copy.local : copy.status) +
      " · " +
      copy[view];
  if (!draft) return;
  el("discard").textContent = copy.cancel;
  const openCount = draft.rows.filter((row) => row.review).length;
  el("reviewMatches").hidden =
    view !== "changes" ||
    !draft.rows.some((row) => row.from === undefined || row.choice);
  el("reviewMatches").textContent =
    copy.reviewTitle +
    (openCount ? " · " + copy.pending + " (" + openCount + ")" : "");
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
        const description = kind === "same" ? undefined : describeSpace(value);
        if (description) {
          part.lang = document.documentElement.lang;
          part.setAttribute("aria-label", description);
          part.className = "spacing";
        }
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
    if (view === "changes" && row.choice) {
      const label = document.createElement("small");
      label.lang = document.documentElement.lang;
      label.className = "resolved";
      label.textContent =
        row.choice === newLine ? copy.added : copy.manual + " " + row.choice;
      block.append(label);
    }
    article.append(block);
  }
}

function review(current: Draft) {
  decisions.replaceChildren();
  const locked = new Set(
    current.rows.filter((row) => !row.choice).map((row) => row.from),
  );
  const controls: HTMLSelectElement[] = [];
  function refresh() {
    const taken = new Set(controls.map((select) => Number(select.value)));
    for (const select of controls) {
      for (const option of select.options) {
        const n = Number(option.value);
        option.disabled =
          n !== 0 && n !== newLine && !option.selected && taken.has(n);
      }
    }
  }
  current.rows.forEach((row, i) => {
    if (row.from !== undefined && !row.choice) return;
    const label = document.createElement("label");
    label.textContent = copy.line + " " + (i + 1);
    const text = document.createElement("span");
    text.lang = current.lang;
    text.textContent = current.after[i] || copy.blank;
    const select = document.createElement("select");
    select.dataset.index = String(i);
    select.add(new Option(copy.automatic, "0"));
    select.add(new Option(copy.added, String(newLine)));
    current.before.forEach((line, j) => {
      if (!locked.has(j))
        select.add(
          new Option(j + 1 + " · " + (line || copy.blank), String(j + 1)),
        );
    });
    select.value = String(row.choice ?? 0);
    const preview = document.createElement("span");
    preview.lang = current.lang;
    function update() {
      const original = current.before[Number(select.value) - 1];
      preview.hidden = original === undefined;
      preview.textContent = original || copy.blank;
    }
    update();
    select.onchange = () => {
      update();
      refresh();
    };
    controls.push(select);
    label.append(text, select);
    decisions.append(label, preview);
  });
  refresh();
  reviewDialog.showModal();
}
el("reviewMatches").onclick = () => {
  if (draft) review(draft);
};
el("discard").onclick = () => reviewDialog.close();

const narrow = matchMedia("(max-width: 760px)");
function sidebar(show: boolean) {
  el("sidebar").hidden = !show;
  el("window").classList.toggle("bare", !show);
  el("toggle").setAttribute("aria-expanded", String(show));
}
function look(choice: string) {
  if (choice === "light" || choice === "dark")
    document.documentElement.dataset.theme = choice;
  else delete document.documentElement.dataset.theme;
  for (const key of ["auto", "light", "dark"])
    el(key).setAttribute("aria-pressed", String(key === (choice || "auto")));
}
sidebar(!narrow.matches);
look(keep("look") ?? "auto");
el("toggle").onclick = () => sidebar(el("sidebar").hidden);
for (const key of ["auto", "light", "dark"])
  el(key).onclick = () => look(keep("look", key) ?? key);
el("settings").onclick = () => {
  describeStorage();
  dialog.showModal();
};
for (const [key, next] of [
  ["english", en],
  ["french", fr],
] as const)
  el(key).onclick = () => {
    copy = next;
    keep("language", copy === fr ? "fr" : "en");
    setLanguage(copy === fr);
    render();
    describeStorage();
  };

// Menus close after a choice, on Escape and when something else is used.
const menus = [...document.querySelectorAll<HTMLDetailsElement>(".drop")];
for (const menu of menus) {
  const button = menu.querySelector("summary")!;
  // Before the action: a sheet it opens then gives the focus back to this button.
  const chosen = (event: Event) => {
    if (!(event.target as HTMLElement).closest("button")) return;
    button.focus();
    menu.open = false;
  };
  menu.addEventListener("click", chosen, true);
  menu.onkeydown = (event) => {
    if (event.key === "Escape" && menu.open) {
      menu.open = false;
      button.focus();
    }
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (!step || !menu.open) return;
    event.preventDefault();
    const items = [
      ...menu.querySelectorAll<HTMLButtonElement>("button:enabled"),
    ].filter((item) => item.offsetParent);
    const at = items.indexOf(document.activeElement as HTMLButtonElement);
    items.at((at + step) % items.length)?.focus();
  };
}
document.addEventListener("pointerdown", (event) => {
  for (const menu of menus)
    if (!menu.contains(event.target as Node)) menu.open = false;
});
// On a small screen the sidebar covers the page, so it leaves after a choice.
el("sidebar").addEventListener("click", (event) => {
  const chosen = (event.target as HTMLElement).closest("button");
  if (chosen && narrow.matches) sidebar(false);
});
for (const key of views)
  el(key).onclick = () => {
    view = key;
    render();
  };
setLanguage(copy === fr);
render();
startProjects(() => {
  showComparison(false);
  el("start").hidden = true;
  for (const button of document.querySelectorAll("#list button, #personal"))
    button.setAttribute("aria-pressed", "false");
});

try {
  const { instance, module } = await WebAssembly.instantiateStreaming(
    fetch("docgit_core.wasm"),
    // Only the projects worker has a database.
    { sqlite: { run: () => -1, take() {} } },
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
    button.className = "row";
    button.textContent = sample.title;
    button.lang = sample.lang;
    button.onclick = () => select(sample);
    el("list").append(button);
  }
  el("paste").removeAttribute("disabled");
  el("paste").onclick = () => {
    source.value = personal?.before.join("\n") ?? "";
    returned.value = personal?.after.join("\n") ?? "";
    editor.showModal();
  };
  el("personal").onclick = () => select(personal!);
  el("cancel").onclick = () => editor.close();

  function bindComparison(
    modal: HTMLDialogElement,
    button: HTMLButtonElement,
    feedback: HTMLElement,
    input: () => { before: string; after: string; choices?: number[] },
    accept: (result: Pick<Draft, "before" | "after" | "rows">) => void,
  ) {
    let worker: Worker | undefined;
    const form = modal.querySelector("form")!;
    function stop(message = "") {
      worker?.terminate();
      worker = undefined;
      button.disabled = false;
      for (const control of form.querySelectorAll("textarea,select"))
        control.removeAttribute("disabled");
      feedback.textContent = message;
    }
    modal.onclose = () => {
      stop();
      if (modal === editor) source.value = returned.value = "";
      else decisions.replaceChildren();
    };
    form.onsubmit = (event) => {
      event.preventDefault();
      if (worker) return;
      const request = input();
      if (request.before.length > 8192 || request.after.length > 8192) {
        stop(copy.limit);
        return;
      }
      button.disabled = true;
      for (const control of form.querySelectorAll("textarea,select"))
        control.setAttribute("disabled", "");
      feedback.textContent = copy.busy;
      const error = modal === editor ? copy.invalid : copy.reviewError;
      try {
        const task = new Worker("worker.js", { type: "module" });
        worker = task;
        task.onerror = () => {
          if (task === worker) stop(error);
        };
        task.onmessage = ({ data }) => {
          if (task !== worker || !modal.open) return;
          if (data.error) {
            stop(
              data.error === "empty"
                ? copy.empty
                : data.error === "limit"
                  ? copy.limit
                  : error,
            );
            return;
          }
          accept(data);
          modal.close();
        };
        task.postMessage({ module, ...request });
      } catch {
        stop(error);
      }
    };
  }
  bindComparison(
    editor,
    submit,
    el("feedback"),
    () => ({ before: source.value, after: returned.value }),
    (data) => {
      personal = { ...data, lang: "", title: "" };
      el("personal").hidden = false;
      view = "changes";
      select(personal);
    },
  );
  bindComparison(
    reviewDialog,
    apply,
    el("reviewFeedback"),
    () => {
      const current = draft!;
      const choices = current.rows.map(() => 0);
      for (const select of decisions.querySelectorAll("select"))
        choices[Number(select.dataset.index)] = Number(select.value);
      return {
        before: current.before.join("\n"),
        after: current.after.join("\n"),
        choices,
      };
    },
    (data) => {
      draft!.rows = data.rows;
      render();
    },
  );
} catch {
  failed = true;
  render();
}
