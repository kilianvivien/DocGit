import {
  type History,
  type Label,
  drawTracks,
  workingCopies,
} from "./tracks.js";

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
  workingBranches: "Branches",
  welcome: "Keep every version of your text",
  welcomeText:
    "Projects are saved in this browser and never leave this computer unless you download them.",
  startNew: "New project",
  startOpen: "Open project",
  readOnly: "Read only.",
  branchOld: "New branch from here",
  back: "Back to today",
  commit: "Commit",
  commitTo: "Commit to",
  download: "Download project",
  newBranch: "New branch",
  deleteBranch: "Delete branch",
  undo: "Undo",
  undoCommit: "Undo commit",
  undoBranch: "Undo new branch",
  undoDelete: "Undo branch deletion",
  undoRename: "Undo renaming",
  undoTag: "Undo tag",
  undoUntag: "Undo tag removal",
  undoRestore: "Undo restore",
  renameBranch: "Rename branch",
  rename: "Rename",
  deleteProject: "Delete project",
  deleteThis: "Delete this project?",
  deleteHint:
    "The text, every branch and the whole history will be erased from this browser. This cannot be undone. Download the project first to keep a copy.",
  remove: "Delete",
  projectDeleted: "Project deleted",
  tag: "Tag",
  tagTitle: "Tag this commit",
  tagName: "Tag name",
  tagHint: "A tag is a fixed name for a commit, such as proposal or session-2.",
  untag: "Remove tag",
  restore: "Restore",
  restoreOn: "Restore on",
  restoreHint:
    "This text comes back as a new commit. The commits made since stay in the history.",
  restored: "Restored",
  already: "The branch already has this text.",
  writing: "Document text",
  write: "Write",
  showTracks: "Tracks",
  map: "History of the project, in time order",
  workingCopy: "Working copy",
  changed: "Uncommitted changes",
  unchanged: "Nothing to commit",
  onLine: "Branch",
  deletedLine: "deleted branch",
  startsFrom: "Starts from",
  takesIn: "Takes in",
  read: "Read it",
  today: "Compare with today",
  branchHere: "New branch",
  startsAt: "The branch starts from this commit",
  author: "Author",
  committer: "Committed by",
  date: "Date",
  parents: "Parents",
  parent: "Parent",
  noParent: "None, first commit",
  tags: "Tags",
  workingHint:
    "What you write on this branch is saved here. A commit adds it to the history.",
  differences: "Changes",
  from: "From",
  to: "To",
  nothing: "Nothing",
  same: "No change to the text.",
  saving: "Saving…",
  saved: "Saved, all committed",
  uncommitted: "Saved, not committed",
  unsaved: "Not saved",
  readonly:
    "A newer version of DocGit made this project. You can read and download it.",
  committed:
    "Changes committed. Use Download project to keep a copy outside this browser.",
  deleted:
    "Branch deleted. To bring it back, open the ⋯ menu and undo the deletion.",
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
    name: "Check the fields. Names of branches and tags cannot contain spaces or special characters such as : ? * ~ ^.",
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
  workingBranches: "Branches",
  welcome: "Gardez chaque version de votre texte",
  welcomeText:
    "Les projets sont enregistrés dans ce navigateur. Ils ne quittent cet ordinateur que si vous les téléchargez.",
  startNew: "Nouveau projet",
  startOpen: "Ouvrir un projet",
  readOnly: "Lecture seule.",
  branchOld: "Nouvelle branche d’ici",
  back: "Revenir à aujourd’hui",
  commit: "Valider",
  commitTo: "Valider sur",
  download: "Télécharger le projet",
  newBranch: "Nouvelle branche",
  deleteBranch: "Supprimer la branche",
  undo: "Annuler l’action",
  undoCommit: "Annuler le commit",
  undoBranch: "Annuler la nouvelle branche",
  undoDelete: "Annuler la suppression de la branche",
  undoRename: "Annuler le changement de nom",
  undoTag: "Annuler l’étiquette",
  undoUntag: "Annuler le retrait de l’étiquette",
  undoRestore: "Annuler la restauration",
  renameBranch: "Renommer la branche",
  rename: "Renommer",
  deleteProject: "Supprimer le projet",
  deleteThis: "Supprimer ce projet ?",
  deleteHint:
    "Le texte, toutes les branches et tout l’historique seront effacés de ce navigateur. Cette action est définitive. Téléchargez d’abord le projet pour en garder une copie.",
  remove: "Supprimer",
  projectDeleted: "Projet supprimé",
  tag: "Étiqueter",
  tagTitle: "Étiqueter ce commit",
  tagName: "Nom de l’étiquette",
  tagHint:
    "Une étiquette est un nom fixe donné à un commit, par exemple proposition ou séance-2.",
  untag: "Retirer l’étiquette",
  restore: "Restaurer",
  restoreOn: "Restaurer sur",
  restoreHint:
    "Ce texte revient sous la forme d’un nouveau commit. Les commits faits depuis restent dans l’historique.",
  restored: "Restauré",
  already: "La branche contient déjà ce texte.",
  writing: "Texte du document",
  write: "Rédiger",
  showTracks: "Pistes",
  map: "Historique du projet, par ordre chronologique",
  workingCopy: "Copie de travail",
  changed: "Modifications non validées",
  unchanged: "Rien à valider",
  onLine: "Branche",
  deletedLine: "branche supprimée",
  startsFrom: "Part de",
  takesIn: "Intègre",
  read: "Lire",
  today: "Comparer avec aujourd’hui",
  branchHere: "Nouvelle branche",
  startsAt: "La branche part de ce commit",
  author: "Auteur",
  committer: "Validé par",
  date: "Date",
  parents: "Parents",
  parent: "Parent",
  noParent: "Aucun, premier commit",
  tags: "Étiquettes",
  workingHint:
    "Ce que vous écrivez sur cette branche est enregistré ici. Un commit l’ajoute à l’historique.",
  differences: "Modifications",
  from: "De",
  to: "À",
  nothing: "Rien",
  same: "Aucun changement dans le texte.",
  saving: "Enregistrement…",
  saved: "Enregistré, tout est validé",
  uncommitted: "Enregistré, non validé",
  unsaved: "Non enregistré",
  readonly:
    "Ce projet vient d’une version plus récente de DocGit. Vous pouvez le lire et le télécharger.",
  committed:
    "Modifications validées. Téléchargez le projet pour en garder une copie hors du navigateur.",
  deleted:
    "Branche supprimée. Pour la rétablir, ouvrez le menu ⋯ et annulez la suppression.",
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
    name: "Vérifiez les champs. Un nom de branche ou d’étiquette ne peut contenir ni espace ni caractère spécial comme : ? * ~ ^.",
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
  undo: { kind: string; name: string } | null;
  readonly: boolean;
};
type Change = { moved: boolean; runs: ["same" | "ins" | "del", string][] };
type Entry = { file: string; title?: string; error?: string };
type Field = { key: string; label: string; value?: string; rows?: number };

const el = <T extends HTMLElement = HTMLElement>(id: string) =>
  document.getElementById(id) as T;
const writing = el<HTMLTextAreaElement>("writing");
const ask = el<HTMLDialogElement>("ask");
const picker = el<HTMLInputElement>("picker");
const buttons = [
  "commit",
  "newBranch",
  "renameBranch",
  "deleteBranch",
  "undo",
  "download",
  "tag",
  "restore",
  "restoreOld",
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
let view: "write" | "tracks" = "write";
/** An old commit on the page, in place of the text being written. */
let reading:
  | { id: string; title: string; time: number; text: string }
  | undefined;
let map: History | undefined;
/** A commit, or `=` and the branch of a working copy. */
let selected = "";
let sides = { from: "", to: "" };
let changes: Change[] | undefined;
let compareError = "";
let comparison = 0;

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
async function change(request: object, who?: string, stay = false) {
  const branch = state!.branch;
  const reply = await send("run", {
    file,
    request: { branch, ...stamp(who), ...request },
  });
  if (reply.error) return reply.error as string;
  show(reply);
  reading = undefined;
  if (view === "tracks") return loadMap(!stay);
}

/** Read the history again. After an action, the map shows where the branch now is. */
async function loadMap(moved = false) {
  const reply = await send("run", { file, request: { do: "map" } });
  if (reply.error) return reply.error as string;
  map = reply as History;
  const line = map.lines.find(
    (line) => line.live && line.name === state!.branch,
  );
  const known = stops().includes(selected);
  if (moved || !known) {
    const head = line && map.stations[line.head!].id;
    select(!head || line.uncommitted ? "=" + state!.branch : head);
  } else compare(sides.from, sides.to);
}

const stops = () => [
  ...map!.stations.map((station) => station.id),
  ...workingCopies(map!, state!.branch).map((line) => "=" + line.name),
];

function select(key: string) {
  selected = key;
  const line = map!.lines.find((line) => "=" + line.name === key && line.live);
  const parent = line
    ? map!.stations[line.head!].id
    : map!.stations.find((station) => station.id === key)?.parents[0];
  compare(parent ?? "", key);
}

/** Show what changes from one side to the other. Only the latest request counts. */
async function compare(from: string, to: string) {
  sides = { from, to };
  changes = undefined;
  compareError = "";
  const turn = ++comparison;
  render();
  const side = (key: string) =>
    key.startsWith("=")
      ? { branch: key.slice(1) }
      : key
        ? { commit: key }
        : null;
  const request = { do: "compare", from: side(from), to: side(to) };
  const reply = await send("run", { file, request });
  if (turn !== comparison) return;
  compareError = reply.error ?? "";
  changes = reply.changes;
  render();
}

/** Another project starts on its text, not on the history of the last one. */
function forget() {
  view = "write";
  map = changes = reading = undefined;
  selected = "";
  comparison++;
}

async function open(entry: Entry) {
  await act(async () => {
    const reply = await send("run", {
      file: entry.file,
      request: { do: "state", branch: entry.file === file && state?.branch },
    });
    if (file !== entry.file) forget();
    file = entry.file;
    shown = true;
    onShow();
    if (!reply.error) {
      show(reply);
      return view === "tracks" ? loadMap() : undefined;
    }
    forget();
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
  forget();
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
    extra?: { label: string; run: () => void };
  },
  submit?: (values: Record<string, string>) => Promise<string | void>,
) {
  el("askTitle").textContent = options.title;
  el("askHint").textContent = options.hint ?? "";
  el("askPreview").replaceChildren(...(options.preview ?? []));
  el("askPreview").hidden = !options.preview;
  el("askFeedback").textContent = "";
  el("askExtra").hidden = !options.extra;
  el("askExtra").textContent = options.extra?.label ?? "";
  el("askExtra").onclick = () => options.extra?.run();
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
  const all = [...inputs.values()];
  const next = all.find((input) => !input.value) ?? all[0];
  // Without a field, the safe answer comes first.
  if (next) (next.focus(), next.select());
  else el("askCancel").focus();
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
el("openProject").onclick = el("startOpen").onclick = () => picker.click();
el("startNew").onclick = () => el("newProject").click();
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
      title: `${copy.commitTo} ${state!.branch}`,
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
function newBranch(hint: string, at?: string) {
  dialog(
    {
      title: copy.newBranch,
      hint,
      ok: copy.create,
      fields: [{ key: "name", label: copy.branchName }],
    },
    ({ name }) => act(() => change({ do: "branch", name, at })),
  );
}
el("newBranch").onclick = () => newBranch(copy.branchHint);
el("write").onclick = () => {
  view = "write";
  reading = undefined;
  render();
};
el("showTracks").onclick = async () => {
  await act(async () => {
    const error = await loadMap();
    if (error) return error;
    view = "tracks";
    reading = undefined;
  });
  if (view === "tracks")
    document
      .querySelector("#stations [aria-pressed=true]")
      ?.scrollIntoView({ block: "nearest", inline: "center" });
};
/** The first line of a message. A restored commit names the one it came from. */
function subject(commit: { message: string }): string {
  const first = commit.message.split("\n", 1)[0];
  const id = /^Restore ([0-9a-f]{64})$/.exec(first)?.[1];
  if (!id) return first;
  const from = map?.stations.find((station) => station.id === id);
  // Restoring twice still shows the text that came back, not the steps in between.
  const name = from ? subject(from) : id.slice(0, 10);
  const prefix = `${copy.restored}: `;
  return name.startsWith(prefix) ? name : prefix + name;
}
const station = () => map?.stations.find((station) => station.id === selected);
el("read").onclick = () =>
  act(async () => {
    const commit = station();
    if (!commit) return;
    const request = { do: "read", commit: commit.id };
    const reply = await send("run", { file, request });
    if (reply.error) return reply.error;
    const { id, time } = commit;
    reading = { id, title: subject(commit), time, text: reply.text };
    view = "write";
    el("project").scrollTop = 0;
  });
el("back").onclick = () => {
  reading = undefined;
  render();
  writing.focus({ preventScroll: true });
};
el("branchOld").onclick = () => {
  if (reading) newBranch(`${copy.startsAt}: ${reading.title}`, reading.id);
};
el("today").onclick = () => compare(selected, "=" + state!.branch);
el("branchHere").onclick = () => {
  const commit = station();
  if (commit) newBranch(`${copy.startsAt}: ${subject(commit)}`, commit.id);
  else newBranch(copy.branchHint);
};
for (const key of ["from", "to"] as const) {
  const choice = el<HTMLSelectElement>(key);
  choice.onchange = () => {
    const next = { ...sides, [key]: choice.value };
    compare(next.from, next.to);
  };
}
el("renameBranch").onclick = () =>
  dialog(
    {
      title: copy.renameBranch,
      ok: copy.rename,
      fields: [{ key: "name", label: copy.branchName, value: state!.branch }],
    },
    ({ name }) => act(() => change({ do: "rename", name })),
  );
el("tag").onclick = () => {
  const commit = station()?.id;
  if (!commit) return;
  dialog(
    {
      title: copy.tagTitle,
      hint: copy.tagHint,
      ok: copy.tag,
      fields: [{ key: "name", label: copy.tagName }],
    },
    ({ name }) =>
      act(() => change({ do: "tag", name, commit }, undefined, true)),
  );
};
async function untag(name: string) {
  await act(() => change({ do: "untag", name }, undefined, true));
  el("tag").focus();
}
/** Show what comes back before adding it to the history. */
async function restore(commit: string) {
  let changes: Change[] = [];
  const { branch } = state!;
  const error = await act(async () => {
    if (state!.uncommitted) return "uncommitted";
    const [from, to] = [{ branch }, { commit }];
    const reply = await send("run", {
      file,
      request: { do: "compare", from, to },
    });
    if (reply.error) return reply.error;
    changes = reply.changes;
    if (!changes.length) notice = () => copy.already;
  });
  if (error || !changes.length) return;
  dialog(
    {
      title: `${copy.restoreOn} ${branch}`,
      hint: copy.restoreHint,
      ok: copy.restore,
      preview: changes.map(line),
      fields: [{ key: "who", label: copy.name, value: remembered() }],
    },
    ({ who }) =>
      act(async () => {
        const error = await change({ do: "restore", commit }, who);
        if (error) return error;
        remember(who);
      }),
  );
}
el("restore").onclick = () => {
  const commit = station();
  if (commit) restore(commit.id);
};
el("restoreOld").onclick = () => {
  if (reading) restore(reading.id);
};
el("deleteProject").onclick = () => {
  const gone = file;
  const title = state?.title;
  dialog(
    {
      title: copy.deleteThis,
      hint: copy.deleteHint,
      preview: title ? [new Text(title)] : undefined,
      ok: copy.remove,
      extra: { label: copy.download, run: () => el("download").click() },
    },
    async () => {
      // Its last words need no saving, and a full disk must not prevent this.
      if (working) return "moved";
      working = true;
      render();
      await saving;
      const reply = await send("delete", { file: gone });
      working = false;
      if (reply.error) {
        render();
        return reply.error;
      }
      clearTimeout(pause);
      clearTimeout(latest);
      latest = undefined;
      forget();
      file = state = undefined;
      writing.value = stored = saveError = "";
      hideProject();
      notice = () => copy.projectDeleted;
      el("start").hidden = false;
      await refresh();
    },
  );
};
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
/** One row for each branch, in the sidebar and in the menu that replaces it. */
function branchRows(list: HTMLElement) {
  const names = state?.branches ?? [];
  while (list.children.length > names.length) list.lastChild!.remove();
  names.forEach((name, i) => {
    const button = row(list, i, "branch");
    set(button, name);
    button.setAttribute("aria-current", String(name === state!.branch));
    button.onclick = () => act(() => change({ do: "state", branch: name }));
  });
}
/** The button at this place in a list, kept so that the focus stays on it. */
function row(list: HTMLElement, i: number, icon: string) {
  const known = list.children[i];
  if (known) return known as HTMLButtonElement;
  const button = document.createElement("button");
  button.className = "row";
  const space = "http://www.w3.org/2000/svg";
  const image = document.createElementNS(space, "svg");
  image.setAttribute("class", "ic");
  image.setAttribute("aria-hidden", "true");
  const use = document.createElementNS(space, "use");
  use.setAttribute("href", "#i-" + icon);
  image.append(use);
  button.append(image, document.createElement("span"));
  return list.appendChild(button);
}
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
  // A button with an icon keeps its words in a span.
  node = node.querySelector<HTMLElement>(":scope > span") ?? node;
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
    "workingBranches",
    "welcome",
    "welcomeText",
    "startNew",
    "startOpen",
    "branchOld",
    "back",
    "newBranch",
    "renameBranch",
    "deleteBranch",
    "deleteProject",
    "tag",
    "restore",
    "write",
    "showTracks",
    "read",
    "today",
    "branchHere",
    "differences",
  ] as const)
    set(el(key), copy[key]);
  set(el("restoreOld"), copy.restore);
  writing.setAttribute("aria-label", copy.writing);
  // The buttons stay enabled while working, because disabling one drops the focus.
  const ready = status === "ready";
  el<HTMLButtonElement>("newProject").disabled = !ready;
  el<HTMLButtonElement>("openProject").disabled = !ready;
  el<HTMLButtonElement>("startNew").disabled = !ready;
  el<HTMLButtonElement>("startOpen").disabled = !ready;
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
    const button = row(list, i, "page");
    set(button, entry.title ?? copy.unreadable);
    button.setAttribute("aria-current", String(shown && entry.file === file));
    button.onclick = () => open(entry);
  });

  el("project").hidden = !shown || view !== "write";
  el("branchPart").hidden = el("branchMenu").hidden = !shown || !state;
  el("projectActions").hidden = el("commit").hidden = !shown;
  branchRows(el("branchList"));
  branchRows(el("branchChoices"));
  set(el("branchName"), state?.branch ?? "");
  set(el("projectTitle"), state?.title ?? copy.unreadable);
  const editable = !!state && !state.readonly && ready;
  for (const key of buttons) el<HTMLButtonElement>(key).disabled = !editable;
  el<HTMLButtonElement>("download").disabled = !ready;
  el<HTMLButtonElement>("deleteProject").disabled = !ready;
  el<HTMLButtonElement>("undo").disabled = !editable || !state?.undo;
  if ((state?.branches.length ?? 0) < 2)
    el<HTMLButtonElement>("deleteBranch").disabled = true;
  const undo: Record<string, string> = {
    commit: copy.undoCommit,
    branch: copy.undoBranch,
    delete: copy.undoDelete,
    rename: copy.undoRename,
    tag: copy.undoTag,
    untag: copy.undoUntag,
    restore: copy.undoRestore,
  };
  set(el("undo"), undo[state?.undo?.kind ?? ""] ?? copy.undo);
  // The text on screen is an old one, so there is nothing here to commit.
  if (reading) el<HTMLButtonElement>("commit").disabled = true;
  writing.readOnly = !state || state.readonly || working;
  writing.hidden = !state || !!reading;
  if (!CSS.supports("field-sizing", "content") && !writing.hidden) {
    writing.style.height = "auto";
    writing.style.height = writing.scrollHeight + "px";
  }
  const old = el("old");
  el("reading").hidden = !shown || !reading;
  old.hidden = !reading;
  if (!reading) old.replaceChildren();
  else {
    if (old.dataset.commit !== reading.id || !old.firstChild)
      old.replaceChildren(
        ...reading.text.split("\n").map((text) => {
          const block = document.createElement("p");
          block.textContent = text;
          return block;
        }),
      );
    old.dataset.commit = reading.id;
    const day = new Intl.DateTimeFormat(copy === en ? "en" : "fr", {
      dateStyle: "medium",
    });
    set(
      el("readingWhat"),
      `${reading.title}, ${day.format(reading.time * 1000)}. ${copy.readOnly}`,
    );
  }
  const progress = saveError
    ? copy.unsaved
    : dirty()
      ? copy.saving
      : state?.uncommitted
        ? copy.uncommitted
        : copy.saved;
  set(el("saved"), shown && state && !state.readonly ? progress : "");
  const locked = state?.readonly ? copy.readonly : "";
  const problem = saveError ? errorText(saveError) : message || locked;
  set(el("notice"), shown ? problem : "");
  el("notice").hidden = !shown || !problem;

  el("projectViews").hidden = !shown || !state;
  el("write").setAttribute("aria-pressed", String(view === "write"));
  el("showTracks").setAttribute("aria-pressed", String(view === "tracks"));
  el("tracks").hidden = !shown || !state || view !== "tracks";
  if (shown && state && map && view === "tracks") renderTracks(editable);
}

function renderTracks(editable: boolean) {
  const { stations, lines } = map!;
  const language = copy === en ? "en" : "fr";
  const day = new Intl.DateTimeFormat(language, { dateStyle: "medium" });
  const moment = new Intl.DateTimeFormat(language, {
    dateStyle: "medium",
    timeStyle: "short",
  });
  const commit = (id: string) => stations.find((station) => station.id === id)!;
  const title = (key: string) =>
    key.startsWith("=") ? copy.workingCopy : subject(commit(key));
  const lineName = (row: number) =>
    lines[row].name + (lines[row].live ? "" : ` (${copy.deletedLine})`);

  function label(key: string): Label {
    if (key.startsWith("=")) {
      const line = lines.find((line) => line.live && "=" + line.name === key)!;
      return {
        title: copy.workingCopy,
        notes: [line.uncommitted ? copy.changed : copy.unchanged],
        spoken: `${copy.onLine} ${line.name}. ${copy.startsFrom} ${title(stations[line.head!].id)}.`,
      };
    }
    const station = commit(key);
    const spoken = [`${copy.onLine} ${lineName(station.line)}.`];
    station.parents.forEach((parent, i) => {
      if (i) spoken.push(`${copy.takesIn} ${title(parent)}.`);
      else if (commit(parent).line !== station.line)
        spoken.push(`${copy.startsFrom} ${title(parent)}.`);
    });
    return {
      title: title(key),
      notes: [day.format(station.time * 1000), ...station.tags],
      spoken: spoken.join(" "),
    };
  }
  el("map").setAttribute("aria-label", copy.map);
  drawTracks(
    { names: el("lines"), rail: el("rail"), list: el("stations") },
    map!,
    state!.branch,
    selected,
    label,
    select,
  );

  const live = selected.startsWith("=");
  set(el("stationTitle"), title(selected));
  el("read").hidden = live;
  el("today").hidden = live;
  el("tag").hidden = live;
  const head = lines.find((line) => line.live && line.name === state!.branch);
  el("restore").hidden = live || selected === stations[head!.head!].id;
  el<HTMLButtonElement>("branchHere").disabled = !editable;
  // Uncommitted text of another branch would not come along, so offer this only where it is clear.
  el("branchHere").hidden = live && selected !== "=" + state!.branch;
  const facts: [string, string][] = [];
  if (live) {
    facts.push([copy.branch, selected.slice(1)], ["", copy.workingHint]);
  } else {
    const station = commit(selected);
    facts.push(
      [copy.branch, lineName(station.line)],
      [copy.author, station.author],
    );
    if (station.who !== station.author)
      facts.push([copy.committer, station.who]);
    facts.push([copy.date, moment.format(station.time * 1000)]);
    for (const tag of station.tags) facts.push([copy.tags, tag]);
    facts.push(
      ["Commit", station.id.slice(0, 10)],
      [
        station.parents.length > 1 ? copy.parents : copy.parent,
        station.parents.map(title).join(", ") || copy.noParent,
      ],
    );
  }
  // Unchanged facts stay in place, so the focus stays on their buttons.
  const key = JSON.stringify([selected, editable, facts]);
  if (el("facts").dataset.key !== key)
    el("facts").replaceChildren(
      ...facts.flatMap(([name, value], i) => {
        const term = document.createElement("dt");
        term.textContent = name;
        const text = document.createElement("dd");
        text.textContent = value;
        if (name === copy.tags && editable) {
          const button = document.createElement("button");
          button.className = "untag";
          button.textContent = "×";
          button.setAttribute("aria-label", `${copy.untag} ${value}`);
          button.onclick = () => untag(value);
          text.append(button);
        }
        return name && name !== facts[i - 1]?.[0] ? [term, text] : [text];
      }),
    );
  el("facts").dataset.key = key;

  set(el("fromLabel"), copy.from);
  set(el("toLabel"), copy.to);
  const names = new Map<string, string>();
  for (const line of lines.filter((line) => line.live))
    names.set("=" + line.name, `${copy.workingCopy} · ${line.name}`);
  for (const station of [...stations].reverse())
    names.set(
      station.id,
      `${subject(station)} · ${lines[station.line].name} · ${moment.format(station.time * 1000)}`,
    );
  for (const key of ["from", "to"] as const) {
    const choice = el<HTMLSelectElement>(key);
    const options = [...names].map(([value, text]) => new Option(text, value));
    if (key === "from") options.push(new Option(copy.nothing, ""));
    choice.replaceChildren(...options);
    choice.value = sides[key];
  }
  const shownChanges = changes?.map(line) ?? [];
  if (compareError || changes?.length === 0) {
    const none = document.createElement("p");
    none.textContent = compareError ? errorText(compareError) : copy.same;
    shownChanges.push(none);
  }
  el("changed").replaceChildren(...shownChanges);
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
