// New versions of the desktop app: the part of the settings, and the notice beside the text. The
// host looks, checks and downloads. See desktop/src/update.rs.
import { call, native, tell } from "./native.js";
import { mayLeave } from "./projects.js";

type State = {
  version: string;
  /** Whether this app has a key to check new versions with. */
  set: boolean;
  phase?: "" | "checking" | "none" | "available" | "downloading" | "ready";
  error?: string | null;
  failed?: string | null;
  /** Whether the app can replace itself where it is. */
  here?: boolean;
  next?: {
    version: string;
    date: string;
    notes: { en: string; fr: string };
    size: number;
    got: number;
  };
};
const en = {
  title: "Desktop app",
  auto: "Check for updates of the desktop app",
  now: "Check now",
  this: (version: string) => `This is DocGit ${version}.`,
  hint: "DocGit asks GitHub for the list of versions, and sends nothing about you or your documents. You decide when to download and when to install.",
  soon: "Not available yet. New versions are on GitHub.",
  browser: "Only in the desktop app. New versions are on GitHub.",
  checking: "Looking for a new version…",
  none: "DocGit is up to date.",
  news: "What’s new",
  download: "Download",
  downloading: "Downloading…",
  stop: "Cancel",
  ready:
    "Ready. DocGit saves your work, closes its windows and opens them again.",
  password: "The system asks for your password.",
  restart: "Restart and update",
  drafts:
    "A comment or a point is not finished, and would be lost. Restart anyway?",
  anyway: "Restart anyway",
  github: "Open GitHub",
  failed: (version: string) =>
    `Version ${version} could not be installed or did not start. DocGit is back at this version. Your projects have not changed.`,
  found: (version: string) => `DocGit ${version} is available.`,
  show: "What’s new",
  later: "Later",
  errors: {
    offline:
      "The new version could not be fetched. Check the connection, then try again.",
    invalid:
      "This version could not be verified, so DocGit did not install it.",
    storage: "There is not enough room, or the disk cannot be written.",
    manual:
      "DocGit cannot replace itself here. Download the new version from GitHub.",
    busy: "DocGit could not save your work. Finish it, then try again.",
  } as Record<string, string>,
};
const fr: typeof en = {
  title: "Application de bureau",
  auto: "Rechercher les mises à jour de l’application de bureau",
  now: "Rechercher maintenant",
  this: (version) => `Vous utilisez DocGit ${version}.`,
  hint: "DocGit demande à GitHub la liste des versions, et n’envoie rien sur vous ni sur vos documents. Vous décidez quand télécharger et quand installer.",
  soon: "Pas encore disponible. Les nouvelles versions sont sur GitHub.",
  browser:
    "Seulement dans l’application de bureau. Les nouvelles versions sont sur GitHub.",
  checking: "Recherche d’une nouvelle version…",
  none: "DocGit est à jour.",
  news: "Nouveautés",
  download: "Télécharger",
  downloading: "Téléchargement…",
  stop: "Annuler",
  ready:
    "Prêt. DocGit enregistre votre travail, ferme ses fenêtres et les rouvre.",
  password: "Le système demande votre mot de passe.",
  restart: "Redémarrer et mettre à jour",
  drafts:
    "Un commentaire ou un point n’est pas terminé et serait perdu. Redémarrer quand même ?",
  anyway: "Redémarrer quand même",
  github: "Ouvrir GitHub",
  failed: (version) =>
    `La version ${version} n’a pas pu être installée ou n’a pas démarré. DocGit est revenu à cette version-ci. Vos projets n’ont pas changé.`,
  found: (version) => `DocGit ${version} est disponible.`,
  show: "Nouveautés",
  later: "Plus tard",
  errors: {
    offline:
      "La nouvelle version n’a pas pu être récupérée. Vérifiez la connexion, puis réessayez.",
    invalid:
      "Cette version n’a pas pu être vérifiée : DocGit ne l’a pas installée.",
    storage: "La place manque, ou le disque est protégé en écriture.",
    manual:
      "DocGit ne peut pas se remplacer à cet endroit. Téléchargez la nouvelle version sur GitHub.",
    busy: "DocGit n’a pas pu enregistrer votre travail. Terminez-le, puis réessayez.",
  },
};
const el = <T extends HTMLElement>(id: string) =>
  document.getElementById(id) as T;
function keep(key: string, value?: string) {
  try {
    if (value !== undefined) localStorage.setItem("docgit-" + key, value);
    return localStorage.getItem("docgit-" + key);
  } catch {
    return null;
  }
}

let french = false;
let state: State | undefined;
/** What this window itself could not do. */
let wrong = "";
/** The person has unfinished words, and was asked once. */
let asked = false;
let timer: number | undefined;
let bar: HTMLElement | undefined;

/** The version of the app, for the page about it. Nothing in a browser. */
export const appVersion = () => state?.version;

async function act(action: string) {
  clearTimeout(timer);
  const reply = await call(action);
  if (reply.error && !("version" in reply)) {
    wrong = reply.error;
    return draw();
  }
  // Another window can still refuse to close. Let the user try again.
  if (reply.restart) return draw();
  state = reply;
  draw();
  if (busy()) timer = setTimeout(() => void act("update"), 300);
}
const busy = () =>
  state?.phase === "checking" || state?.phase === "downloading";

export function cancelRestart() {
  if (!asked) return;
  asked = false;
  draw();
}

async function restart() {
  const install = el<HTMLButtonElement>("updateInstall");
  if (install.getAttribute("aria-disabled") === "true") return;
  install.setAttribute("aria-disabled", "true");
  wrong = "";
  const reason = await mayLeave();
  install.removeAttribute("aria-disabled");
  if (!install.isConnected || !install.getClientRects().length) return;
  if (reason === "drafts" && !asked) {
    asked = true;
    return draw();
  }
  asked = false;
  if (reason === "busy") wrong = "busy";
  else {
    install.setAttribute("aria-disabled", "true");
    return act("updateInstall");
  }
  draw();
}

function button(id: string, label: string, run: () => void) {
  const made = document.createElement("button");
  made.type = "button";
  made.id = id;
  made.className = "plain";
  made.textContent = label;
  made.onclick = run;
  return made;
}
function line(text: string, className = "") {
  const made = document.createElement("p");
  made.textContent = text;
  made.className = className;
  return made;
}

/** The found version, and the one thing to do next. */
function offer(t: typeof en) {
  const next = state?.next;
  if (!next || state!.phase === "none") return [];
  const name = document.createElement("strong");
  name.textContent = `DocGit ${next.version}`;
  const about = document.createElement("small");
  const day = new Date(next.date + "T12:00:00");
  const language = french ? "fr" : "en-GB";
  const size = new Intl.NumberFormat(language, {
    style: "unit",
    unit: "megabyte",
    maximumFractionDigits: 0,
  }).format(Math.max(1, next.size / 1e6));
  about.textContent = [
    isNaN(+day) ? "" : day.toLocaleDateString(language, { dateStyle: "long" }),
    next.size ? size : "",
  ]
    .filter(Boolean)
    .join(" · ");
  const news = document.createElement("details");
  const head = document.createElement("summary");
  head.textContent = t.news;
  // Text only. It is shown as it is, and never as a part of the page.
  news.append(head, line(String(next.notes[french ? "fr" : "en"] ?? "")));
  news.open = newsOpen;
  news.ontoggle = () => (newsOpen = news.open);
  const card = document.createElement("div");
  card.className = "newVersion";
  card.append(name, about, news);
  if (state!.phase === "downloading") {
    const bar = document.createElement("progress");
    bar.max = next.size;
    bar.value = next.got;
    bar.setAttribute("aria-label", t.downloading);
    card.append(
      bar,
      button("updateStop", t.stop, () => void act("updateStop")),
    );
  } else if (state!.phase === "ready") {
    const linux = document.documentElement.dataset.host === "linux";
    card.append(
      line(asked ? t.drafts : t.ready + (linux ? " " + t.password : "")),
      button("updateInstall", asked ? t.anyway : t.restart, restart),
    );
  } else if (state!.here)
    card.append(
      button("updateDownload", t.download, () => void act("updateDownload")),
    );
  else
    card.append(
      line(t.errors.manual),
      button("updateGithub", t.github, () => tell({ action: "repository" })),
    );
  return [card];
}
let newsOpen = true;

function draw() {
  const t = french ? fr : en;
  const ready = native && !!state?.set;
  el("appUpdates").textContent = t.title;
  el("appUpdatesTitle").textContent = t.auto;
  el("appUpdatesNow").textContent = t.now;
  el<HTMLInputElement>("appUpdatesAuto").disabled = !ready;
  el<HTMLButtonElement>("appUpdatesNow").disabled =
    !ready || busy() || state!.phase === "ready";
  el("appUpdatesHint").textContent = !native
    ? t.browser
    : (state ? t.this(state.version) + " " : "") + (ready ? t.hint : t.soon);
  const root = el("appUpdate");
  const error = wrong || state?.error;
  const said =
    (error && (t.errors[error] ?? t.errors.storage)) ||
    (state?.phase === "checking" && t.checking) ||
    (state?.phase === "none" && t.none) ||
    (state?.failed && t.failed(state.failed)) ||
    "";
  const status = el("appUpdateStatus");
  if (status.textContent !== said) status.textContent = said;
  status.classList.toggle("why", !!(error || (said && state?.failed)));
  // The button that was used is replaced by the next one. The focus goes with it.
  const had = root.contains(document.activeElement);
  const summary = document.activeElement?.matches("summary");
  root.replaceChildren(...(ready ? offer(t) : []));
  if (had)
    (
      root.querySelector<HTMLElement>(summary ? "summary" : "button") ??
      el("appUpdatesNow")
    ).focus();
  notice(t);
}

/** Beside the text, only for a version that nobody has put off yet. */
function notice(t: typeof en) {
  const next = state?.phase === "available" ? state.next : undefined;
  if (!next || !automatic() || keep("updateLater") === next.version) {
    bar?.remove();
    bar = undefined;
    return;
  }
  const text = document.createElement("span");
  text.textContent = t.found(next.version);
  if (!bar) {
    bar = document.createElement("aside");
    bar.id = "upgrade";
    bar.setAttribute("role", "status");
    document.body.append(bar);
  }
  const later = () => {
    keep("updateLater", next.version);
    draw();
  };
  bar.replaceChildren(
    text,
    button("upgradeShow", t.show, () => {
      later();
      dispatchEvent(new CustomEvent("settings", { detail: "updates" }));
    }),
    button("upgradeLater", t.later, later),
  );
}

const automatic = () => keep("appUpdates") === "on";
export function drawUpdates(inFrench: boolean) {
  french = inFrench;
  draw();
}
export function startUpdates() {
  if (!native) return;
  el("preferences").addEventListener("close", cancelRestart);
  const auto = el<HTMLInputElement>("appUpdatesAuto");
  auto.checked = automatic();
  auto.onchange = () => {
    keep("appUpdates", auto.checked ? "on" : "off");
    if (auto.checked) void act("updateCheck");
    else draw();
  };
  el("appUpdatesNow").onclick = () => {
    wrong = "";
    void act("updateCheck");
  };
  void act(automatic() ? "updateCheck" : "update");
  // The app may stay open for days.
  setInterval(
    () => {
      if (automatic() && state?.set && !busy()) void act("updateCheck");
    },
    24 * 3600 * 1000,
  );
}
