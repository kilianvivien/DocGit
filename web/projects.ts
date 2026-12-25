const en = {
  projects: "My projects",
  newProject: "New project",
  openProject: "Open project",
  busy: "Projects are open in another DocGit tab. Close it to use them here.",
  unavailable:
    "This browser cannot store projects here. Private windows often prevent it. Comparisons still work.",
  loading: "Loading projects…",
  unreadable: "Unreadable project",
  branch: "Branch",
  commit: "Commit changes",
  download: "Download project",
  more: "More",
  newBranch: "New branch",
  deleteBranch: "Delete branch",
  undo: "Undo",
  undoCommit: "Undo commit",
  undoBranch: "Undo new branch",
  undoDelete: "Undo branch deletion",
  writing: "Document text",
  history: "Commits on this branch",
  saving: "Saving…",
  saved: "Saved in this browser",
  uncommitted: "Saved in this browser · Uncommitted changes",
  unsaved: "Not saved",
  readonly:
    "A newer version of DocGit made this project. You can read and download it.",
  committed:
    "Changes committed. Use Download project to keep a copy outside this browser.",
  deleted: "Branch deleted. Use Undo in the More menu to bring it back.",
  damagedCommits: "Damaged items in this project",
  damagedHint: "Commits that need them cannot be read. The others still open.",
  title: "Title",
  text: "Text",
  name: "Your name",
  nameHint: "Your name is recorded with each commit.",
  message: "What changed?",
  first: "First version",
  branchName: "Branch name",
  branchHint:
    "The branch starts from the last commit. Uncommitted changes stay where they are.",
  create: "Create",
  cancel: "Cancel",
  close: "Close",
  moved: "Moved",
  someone: "Unknown",
  used: "Storage used by DocGit",
  kept: "The browser has agreed to keep your projects.",
  clearable:
    "The browser may clear your projects. Download them to keep a copy.",
  errors: {
    damaged: "Part of this project is damaged. Nothing was changed.",
    unknown: "This item no longer exists.",
    exists: "This name is already used.",
    name: "Check the fields. Names of branches cannot contain spaces or special characters such as : ? * ~ ^.",
    moved: "The project has changed since the preview. Try again.",
    nothing: "There is nothing to commit.",
    uncommitted: "Commit your changes first.",
    last: "A project needs at least one branch.",
    undo: "This action cannot be undone now.",
    readonly: "This project is read-only.",
    project: "This file is not a DocGit project.",
    unsupported:
      "This version cannot show the content of this project. You can download it.",
    limit: "The text is too long. The limit is 2 MB.",
    storage:
      "The browser could not store or read the project. It may be out of space. Copy your text before leaving.",
  } as Record<string, string>,
};
const fr: typeof en = {
  projects: "Mes projets",
  newProject: "Nouveau projet",
  openProject: "Ouvrir un projet",
  busy: "Vos projets sont ouverts dans un autre onglet DocGit. Fermez-le pour les utiliser ici.",
  unavailable:
    "Ce navigateur ne peut pas enregistrer de projets ici. C’est souvent le cas en navigation privée. Les comparaisons restent possibles.",
  loading: "Chargement des projets…",
  unreadable: "Projet illisible",
  branch: "Branche",
  commit: "Valider les modifications",
  download: "Télécharger le projet",
  more: "Plus",
  newBranch: "Nouvelle branche",
  deleteBranch: "Supprimer la branche",
  undo: "Annuler l’action",
  undoCommit: "Annuler le commit",
  undoBranch: "Annuler la nouvelle branche",
  undoDelete: "Annuler la suppression de la branche",
  writing: "Texte du document",
  history: "Commits de cette branche",
  saving: "Enregistrement…",
  saved: "Enregistré dans ce navigateur",
  uncommitted: "Enregistré dans ce navigateur · Modifications non validées",
  unsaved: "Non enregistré",
  readonly:
    "Ce projet vient d’une version plus récente de DocGit. Vous pouvez le lire et le télécharger.",
  committed:
    "Modifications validées. Téléchargez le projet pour en garder une copie hors du navigateur.",
  deleted:
    "Branche supprimée. Pour la rétablir, ouvrez le menu Plus et annulez la suppression.",
  damagedCommits: "Éléments endommagés dans ce projet",
  damagedHint:
    "Les commits qui en dépendent sont illisibles. Les autres s’ouvrent.",
  title: "Titre",
  text: "Texte",
  name: "Votre nom",
  nameHint: "Votre nom est inscrit dans chaque commit.",
  message: "Qu’est-ce qui change ?",
  first: "Première version",
  branchName: "Nom de la branche",
  branchHint:
    "La branche part du dernier commit. Les modifications non validées restent à leur place.",
  create: "Créer",
  cancel: "Annuler",
  close: "Fermer",
  moved: "Déplacé",
  someone: "Inconnu",
  used: "Espace utilisé par DocGit",
  kept: "Le navigateur a accepté de conserver vos projets.",
  clearable:
    "Le navigateur peut effacer vos projets. Téléchargez-les pour en garder une copie.",
  errors: {
    damaged: "Une partie de ce projet est endommagée. Rien n’a été modifié.",
    unknown: "Cet élément n’existe plus.",
    exists: "Ce nom est déjà utilisé.",
    name: "Vérifiez les champs. Un nom de branche ne peut contenir ni espace ni caractère spécial comme : ? * ~ ^.",
    moved: "Le projet a changé depuis l’aperçu. Réessayez.",
    nothing: "Il n’y a rien à valider.",
    uncommitted: "Validez d’abord vos modifications.",
    last: "Un projet doit garder au moins une branche.",
    undo: "Cette action ne peut pas être annulée maintenant.",
    readonly: "Ce projet est en lecture seule.",
    project: "Ce fichier n’est pas un projet DocGit.",
    unsupported:
      "Cette version ne peut pas afficher le contenu de ce projet. Vous pouvez le télécharger.",
    limit: "Le texte est trop long. La limite est de 2 Mo.",
    storage:
      "Le navigateur n’a pas pu enregistrer ou lire le projet. L’espace est peut-être insuffisant. Copiez votre texte avant de quitter la page.",
  },
};

type State = {
  title: string;
  branch: string;
  branches: string[];
  text: string;
  uncommitted: boolean;
  history: { id: string; message: string; who: string; time: number }[];
  undo: { kind: string; name: string } | null;
  readonly: boolean;
};
type Change = { moved: boolean; runs: ["same" | "ins" | "del", string][] };
type Entry = { file: string; title?: string; error?: string };
type Field = { key: string; label: string; value?: string; rows?: number };

const el = <T extends HTMLElement = HTMLElement>(id: string) =>
  document.getElementById(id) as T;
const branches = el<HTMLSelectElement>("branches");
const writing = el<HTMLTextAreaElement>("writing");
const ask = el<HTMLDialogElement>("ask");
const picker = el<HTMLInputElement>("picker");
const buttons = [
  "commit",
  "newBranch",
  "deleteBranch",
  "undo",
  "download",
] as const;

let copy = en;
let status: "loading" | "ready" | "busy" | "failed" = "loading";
let entries: Entry[] = [];
let file: string | undefined;
let state: State | undefined;
let shown = false;
let working = false;
/** The text the store has. Anything else in the text box still has to be saved. */
let stored = "";
let saveError = "";
let notice: (() => string) | undefined;
let onShow = () => {};

let worker: Worker | undefined;
let count = 0;
const waiting = new Map<number, (reply: any) => void>();
function send(action: string, message: object = {}, transfer: any[] = []) {
  return new Promise<any>((done) => {
    if (!worker) return done({ error: "storage" });
    waiting.set(++count, done);
    worker.postMessage({ ...message, action, id: count }, transfer);
  });
}
function lost() {
  worker?.terminate();
  worker = undefined;
  status = "failed";
  for (const done of waiting.values()) done({ error: "storage" });
  waiting.clear();
  render();
}

const errorText = (code: string) => copy.errors[code] ?? copy.errors.storage;
const remembered = () => {
  try {
    return localStorage.getItem("docgit-name") ?? "";
  } catch {
    return "";
  }
};
function remember(name: string) {
  try {
    localStorage.setItem("docgit-name", name);
  } catch {}
}
/** What only the page knows: who, when and random bytes for new IDs. */
function stamp(who = remembered()) {
  const now = new Date();
  return {
    who: who.trim() || copy.someone,
    time: Math.floor(now.getTime() / 1000),
    offset: -now.getTimezoneOffset(),
    seed: (crypto.randomUUID() + crypto.randomUUID()).replaceAll("-", ""),
  };
}

// Save after a pause of 0.8 s, and every 8 s while typing goes on.
let pause: number | undefined;
let latest: number | undefined;
let saving: Promise<boolean> | undefined;
const dirty = () => !!state && !state.readonly && writing.value !== stored;

function schedule() {
  clearTimeout(pause);
  pause = setTimeout(flush, 800);
  latest ??= setTimeout(flush, 8000);
}
/** Save now. True once the store has everything that is in the text box. */
function flush(): Promise<boolean> {
  clearTimeout(pause);
  clearTimeout(latest);
  latest = undefined;
  saving ??= (async () => {
    while (dirty()) {
      const text = writing.value;
      const request = { ...stamp(), do: "save", branch: state!.branch, text };
      const reply = await send("run", { file, request });
      saveError = reply.error ?? "";
      if (saveError) break;
      stored = text;
      state!.uncommitted = reply.uncommitted;
    }
    saving = undefined;
    // Room may come back without another key being pressed.
    if (saveError) latest ??= setTimeout(flush, 8000);
    render();
    return !dirty();
  })();
  render();
  return saving;
}

function show(next: State) {
  state = next;
  stored = next.text;
  saveError = "";
  // Setting the value moves the cursor, so leave it when nothing changed.
  if (writing.value !== next.text) writing.value = next.text;
}

/** Save, then do something with the project. Typing waits meanwhile, so nothing is overwritten. */
async function act(run: () => Promise<string | void>): Promise<string> {
  // A second click while the first is at work must not undo or delete twice.
  if (working) return "moved";
  working = true;
  notice = undefined;
  render();
  let error = "";
  try {
    if (dirty() && !(await flush())) error = saveError;
    else error = (await run()) || "";
  } finally {
    working = false;
  }
  if (error) notice = () => errorText(error);
  const used = document.activeElement;
  render();
  if (used instanceof HTMLButtonElement && used.disabled) writing.focus();
  return error;
}

/** Send one request. Its answer is the new state of the project. */
async function change(request: object, who?: string) {
  const branch = state!.branch;
  const reply = await send("run", {
    file,
    request: { branch, ...stamp(who), ...request },
  });
  if (reply.error) return reply.error as string;
  show(reply);
}

async function open(entry: Entry) {
  await act(async () => {
    const reply = await send("run", {
      file: entry.file,
      request: { do: "state", branch: entry.file === file && state?.branch },
    });
    file = entry.file;
    shown = true;
    onShow();
    if (!reply.error) return show(reply);
    state = undefined;
    writing.value = stored = "";
    return reply.error;
  });
}

async function refresh() {
  const reply = await send("list");
  if (reply.error) return lost();
  entries = reply.projects;
  render();
}

async function added(reply: any) {
  file = reply.file;
  show(reply);
  shown = true;
  onShow();
  await refresh();
  // Only the page can ask, and some browsers ask the person.
  await navigator.storage?.persist?.().catch(() => false);
}

function line(change: Change) {
  const block = document.createElement("p");
  for (const [kind, value] of change.runs) {
    const part = document.createElement(kind === "same" ? "span" : kind);
    part.textContent = value;
    block.append(part);
  }
  if (change.moved) {
    const note = document.createElement("small");
    note.textContent = copy.moved;
    block.append(note);
  }
  return block;
}

function dialog(
  options: {
    title: string;
    hint?: string;
    preview?: Node[];
    fields?: Field[];
    ok?: string;
  },
  submit?: (values: Record<string, string>) => Promise<string | void>,
) {
  el("askTitle").textContent = options.title;
  el("askHint").textContent = options.hint ?? "";
  el("askPreview").replaceChildren(...(options.preview ?? []));
  el("askPreview").hidden = !options.preview;
  el("askFeedback").textContent = "";
  el("askCancel").textContent = submit ? copy.cancel : copy.close;
  const ok = el<HTMLButtonElement>("askOk");
  ok.hidden = !submit;
  ok.disabled = false;
  ok.textContent = options.ok ?? "";
  const inputs = new Map<string, HTMLInputElement | HTMLTextAreaElement>();
  el("askFields").replaceChildren(
    ...(options.fields ?? []).map((field) => {
      const label = document.createElement("label");
      const text = document.createElement("span");
      text.textContent = field.label;
      const input = document.createElement(field.rows ? "textarea" : "input");
      if (input instanceof HTMLTextAreaElement) input.rows = field.rows!;
      else input.required = true;
      input.value = field.value ?? "";
      inputs.set(field.key, input);
      label.append(text, input);
      return label;
    }),
  );
  ask.querySelector("form")!.onsubmit = async (event) => {
    event.preventDefault();
    if (!submit || ok.disabled) return;
    ok.disabled = true;
    const values: Record<string, string> = {};
    for (const [key, input] of inputs) values[key] = input.value;
    const error = await submit(values);
    ok.disabled = false;
    if (error) el("askFeedback").textContent = errorText(error);
    else ask.close();
  };
  ask.showModal();
  [...inputs.values()].find((input) => !input.value)?.focus();
}

el("newProject").onclick = () =>
  dialog(
    {
      title: copy.newProject,
      hint: copy.nameHint,
      ok: copy.create,
      fields: [
        { key: "title", label: copy.title },
        { key: "who", label: copy.name, value: remembered() },
        { key: "text", label: copy.text, rows: 8 },
      ],
    },
    ({ title, who, text }) =>
      act(async () => {
        const request = { ...stamp(who), title, text, message: copy.first };
        const reply = await send("create", { request });
        if (reply.error) return reply.error;
        remember(who);
        await added(reply);
      }),
  );
el("openProject").onclick = () => picker.click();
picker.onchange = async () => {
  const chosen = picker.files?.[0];
  // Choosing the same file again must still count as a change.
  const read = chosen?.arrayBuffer();
  if (!chosen || !read) return;
  await act(async () => {
    const bytes = await read.catch(() => undefined);
    picker.value = "";
    if (!bytes) return "storage";
    const reply = await send("import", { bytes }, [bytes]);
    if (reply.error) return reply.error;
    await added(reply);
    if (reply.damaged)
      notice = () =>
        `${copy.damagedCommits}: ${reply.damaged}. ${copy.damagedHint}`;
  });
  // The message is shown next to the project, or in the sidebar without one.
};
el("commit").onclick = async () => {
  let changes: Change[] = [];
  const error = await act(async () => {
    const request = { do: "prepare", branch: state!.branch };
    const reply = await send("run", { file, request });
    if (reply.error) return reply.error;
    changes = reply.changes;
  });
  if (error || !changes.length) return;
  dialog(
    {
      title: copy.commit,
      ok: copy.commit,
      preview: changes.map(line),
      fields: [
        { key: "message", label: copy.message },
        { key: "who", label: copy.name, value: remembered() },
      ],
    },
    ({ message, who }) =>
      act(async () => {
        const error = await change({ do: "commit", message }, who);
        if (error) return error;
        remember(who);
        notice = () => copy.committed;
      }),
  );
};
el("newBranch").onclick = () =>
  dialog(
    {
      title: copy.newBranch,
      hint: copy.branchHint,
      ok: copy.create,
      fields: [{ key: "name", label: copy.branchName }],
    },
    ({ name }) => act(() => change({ do: "branch", name })),
  );
el("deleteBranch").onclick = () =>
  act(async () => {
    const error = await change({ do: "delete" });
    if (error) return error;
    notice = () => copy.deleted;
  });
el("undo").onclick = () =>
  act(async () => {
    const undone = state!.undo;
    const error = await change({ do: "undo" });
    if (error) return error;
    // Show the branch that came back.
    if (undone?.kind === "delete")
      return change({ do: "state", branch: undone.name });
  });
el("download").onclick = () =>
  act(async () => {
    const reply = await send("export", { file });
    if (reply.error) return reply.error;
    const link = document.createElement("a");
    const type = "application/vnd.sqlite3";
    link.href = URL.createObjectURL(new Blob([reply.bytes], { type }));
    const title = state?.title ?? "DocGit";
    link.download =
      title.replace(/[\\/:*?"<>|\p{Cc}]+/gu, "-").slice(0, 80) + ".docgit";
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 60_000);
  });
branches.onchange = () => {
  const branch = branches.value;
  act(() => change({ do: "state", branch }));
};
el("askCancel").onclick = () => ask.close();
ask.onclose = () => {
  // Leave no document text behind in a closed dialog.
  el("askPreview").replaceChildren();
  el("askFields").replaceChildren();
};
let drawn = false;
writing.oninput = () => {
  notice = undefined;
  schedule();
  // Reading a long text takes time, so do it once per frame and not once per key.
  if (!drawn) requestAnimationFrame(() => ((drawn = false), render()));
  drawn = true;
};
document.addEventListener("visibilitychange", () => {
  if (document.hidden && dirty()) flush();
});
addEventListener("beforeunload", (event) => {
  if (dirty()) event.preventDefault();
});

function set(node: HTMLElement, text: string) {
  // Writing the same text again would make screen readers repeat it.
  if (node.textContent !== text) node.textContent = text;
}

function render() {
  for (const key of [
    "projects",
    "newProject",
    "openProject",
    "commit",
    "download",
    "more",
    "newBranch",
    "deleteBranch",
    "history",
  ] as const)
    set(el(key), copy[key]);
  set(el("branchLabel"), copy.branch);
  writing.setAttribute("aria-label", copy.writing);
  // The buttons stay enabled while working, because disabling one drops the focus.
  const ready = status === "ready";
  el<HTMLButtonElement>("newProject").disabled = !ready;
  el<HTMLButtonElement>("openProject").disabled = !ready;
  const about = {
    ready: "",
    loading: copy.loading,
    busy: copy.busy,
    failed: copy.unavailable,
  }[status];
  const message = notice?.() ?? "";
  const beside = shown ? "" : message;
  set(el("projectsNote"), about || beside);
  el("projectsNote").hidden = !(about || beside);

  // Keep the buttons in place, so the focus stays on the one just used.
  const list = el("projectList");
  while (list.children.length > entries.length) list.lastChild!.remove();
  entries.forEach((entry, i) => {
    const button = (list.children[i] ??
      list.appendChild(document.createElement("button"))) as HTMLButtonElement;
    set(button, entry.title ?? copy.unreadable);
    button.setAttribute("aria-pressed", String(shown && entry.file === file));
    button.onclick = () => open(entry);
  });

  el("project").hidden = !shown;
  set(el("projectTitle"), state?.title ?? copy.unreadable);
  const editable = !!state && !state.readonly && ready;
  for (const key of buttons) el<HTMLButtonElement>(key).disabled = !editable;
  el<HTMLButtonElement>("download").disabled = !ready;
  el<HTMLButtonElement>("undo").disabled = !editable || !state?.undo;
  if ((state?.branches.length ?? 0) < 2)
    el<HTMLButtonElement>("deleteBranch").disabled = true;
  const undo = { commit: copy.undoCommit, branch: copy.undoBranch };
  set(
    el("undo"),
    { ...undo, delete: copy.undoDelete }[state?.undo?.kind ?? ""] ?? copy.undo,
  );
  branches.disabled = !state || !ready;
  if (state) {
    branches.replaceChildren(
      ...state.branches.map((name) => new Option(name, name)),
    );
    branches.value = state.branch;
  }
  writing.readOnly = !state || state.readonly || working;
  writing.hidden = !state;
  const progress = saveError
    ? copy.unsaved
    : dirty()
      ? copy.saving
      : state?.uncommitted
        ? copy.uncommitted
        : copy.saved;
  set(el("saved"), state ? (state.readonly ? copy.readonly : progress) : "");
  const problem = saveError ? errorText(saveError) : message;
  set(el("notice"), shown ? problem : "");
  el("notice").hidden = !shown || !problem;

  const date = new Intl.DateTimeFormat(copy === en ? "en" : "fr", {
    dateStyle: "medium",
    timeStyle: "short",
  });
  el("past").hidden = !state;
  const past = el("commits");
  const commits = state?.history ?? [];
  while (past.children.length > commits.length) past.lastChild!.remove();
  commits.forEach((commit, i) => {
    const item =
      past.children[i] ?? past.appendChild(document.createElement("li"));
    const button = (item.firstChild ??
      item.appendChild(document.createElement("button"))) as HTMLElement;
    const when = date.format(commit.time * 1000);
    set(button, `${commit.message} · ${commit.who} · ${when}`);
    button.onclick = async () => {
      const request = { do: "read", commit: commit.id };
      let text = "";
      const error = await act(async () => {
        const reply = await send("run", { file, request });
        if (reply.error) return reply.error;
        text = reply.text;
      });
      if (error) return;
      dialog({
        title: commit.message,
        preview: [document.createTextNode(text)],
      });
    };
  });
}

/** Show how much the browser holds, and whether it may clear it. */
export async function describeStorage() {
  const node = el("storage");
  try {
    const { usage = 0 } = await navigator.storage.estimate();
    const kept = await navigator.storage.persisted();
    const size = new Intl.NumberFormat(copy === en ? "en" : "fr", {
      style: "unit",
      unit: "megabyte",
      maximumFractionDigits: 1,
    }).format(usage / 1e6);
    set(node, `${copy.used}: ${size}. ${kept ? copy.kept : copy.clearable}`);
  } catch {
    set(node, "");
  }
}

export function setLanguage(french: boolean) {
  copy = french ? fr : en;
  render();
}

/** Something else takes the page. Text still waiting is saved as usual. */
export function hideProject() {
  shown = false;
  notice = undefined;
  render();
}

export function startProjects(whenShown: () => void) {
  onShow = whenShown;
  try {
    worker = new Worker("projects-worker.js", { type: "module" });
    worker.onerror = lost;
    worker.onmessage = async ({ data }) => {
      if (data.status) {
        if (data.status === "failed") return lost();
        if (data.status === "ready") await refresh();
        if (worker) status = data.status;
        return render();
      }
      waiting.get(data.id)?.(data.reply);
      waiting.delete(data.id);
    };
  } catch {
    lost();
  }
  render();
}
