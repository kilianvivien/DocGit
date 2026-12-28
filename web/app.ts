import { keepStill, still, system } from "./motion.js";
import { native, tell } from "./native.js";
import { textFormat, versioned } from "./preflight.js";
import { drawSettings } from "./agent/settings.js";
import { drawAbout } from "./about.js";
import { iconOf } from "./points.js";
import { cancelRestart, drawUpdates, startUpdates } from "./updates.js";
import {
  agentPane,
  agentTurned,
  describeStorage,
  listStored,
  setLanguage,
  startProjects,
} from "./projects.js";

const en = {
  versionNamesTitle: "Add the version ID to file names",
  textCopiesLabel: "Text copies",
  plainText: "Plain text",
  magnifyTitle: "Zoom",
  markingTitle: "Comparison table",
  markingLabel: "Differences",
  markings: ["DocGit colours", "Bold italics, as in EU documents"],
  markingSample: ["Pay within ", "30", "45", " days"],
  motionTitle: "Motion",
  motionLabel: "Reduce motion",
  motionHint: "The setting of your system is always followed.",
  storedTitle: "Projects",
  webUpdates: "Web app",
  updatesTitle: "Check for web updates",
  defaultsTitle: "New documents",
  defaultPaperLabel: "Paper",
  exportsTitle: "Exports",
  categories: {
    general: "General",
    look: "Appearance",
    documents: "Documents",
    agent: "AI agent",
    storage: "Storage",
    keys: "Shortcuts",
    updates: "Updates",
    about: "About",
  },
  textLabel: "Text size",
  settings: "Settings…",
  heading: "Settings",
  nameTitle: "Sign commits and comments as",
  keysTitle: "Keyboard shortcuts",
  keys: [
    ["Comment on the selection", "mod alt M"],
    ["Footnote", "mod alt F"],
    ["Link", "mod K"],
    ["Find and replace", "mod F"],
    ["All commands", "mod shift P"],
    ["Start on a new page", "mod Enter"],
    ["Empty the room screen", "mod alt B"],
    ["Menu of the system, with its spelling", "shift click"],
  ],
  click: "right click",
  languageTitle: "Language",
  lookTitle: "Appearance",
  auto: "Automatic",
  light: "Light",
  dark: "Dark",
  storageTitle: "Storage",
  more: "More",
  done: "Done",
  sidebar: "Sidebar",
  zoom: "Zoom",
  zoomIn: "Zoom in",
  zoomOut: "Zoom out",
  zoomReset: "Back to 100%",
  repository: "DocGit on GitHub",
};
const fr: typeof en = {
  versionNamesTitle: "Ajouter l’identifiant de version aux noms des fichiers",
  textCopiesLabel: "Copies en texte",
  plainText: "Texte brut",
  magnifyTitle: "Zoom",
  markingTitle: "Tableau comparatif",
  markingLabel: "Différences",
  markings: ["Couleurs de DocGit", "Gras italique, comme dans l’UE"],
  markingSample: ["Payer sous ", "30", "45", " jours"],
  motionTitle: "Animations",
  motionLabel: "Réduire les animations",
  motionHint: "Le réglage de votre système est toujours respecté.",
  storedTitle: "Projets",
  webUpdates: "Application web",
  updatesTitle: "Rechercher les mises à jour web",
  defaultsTitle: "Nouveaux documents",
  defaultPaperLabel: "Papier",
  exportsTitle: "Exports",
  categories: {
    general: "Général",
    look: "Apparence",
    documents: "Documents",
    agent: "Agent IA",
    storage: "Stockage",
    keys: "Raccourcis",
    updates: "Mises à jour",
    about: "À propos",
  },
  textLabel: "Corps du texte",
  settings: "Réglages…",
  heading: "Réglages",
  nameTitle: "Signer les commits et les commentaires",
  keysTitle: "Raccourcis clavier",
  keys: [
    ["Commenter la sélection", "mod alt M"],
    ["Note de bas de page", "mod alt F"],
    ["Lien", "mod K"],
    ["Rechercher et remplacer", "mod F"],
    ["Toutes les commandes", "mod shift P"],
    ["Commencer sur une nouvelle page", "mod Enter"],
    ["Vider l’écran de la salle", "mod alt B"],
    ["Menu du système, avec son orthographe", "shift click"],
  ],
  click: "clic droit",
  languageTitle: "Langue",
  lookTitle: "Apparence",
  auto: "Automatique",
  light: "Clair",
  dark: "Sombre",
  storageTitle: "Stockage",
  more: "Plus",
  done: "Fermer",
  sidebar: "Volet latéral",
  zoom: "Zoom",
  zoomIn: "Agrandir",
  zoomOut: "Réduire",
  zoomReset: "Revenir à 100\u00a0%",
  repository: "DocGit sur GitHub",
};
const el = <T extends HTMLElement>(id: string) =>
  document.getElementById(id) as T;
/** A choice kept on this device. Some browsers refuse, and the page still works. */
function keep(key: string, value?: string) {
  try {
    if (value !== undefined) localStorage.setItem("docgit-" + key, value);
    return localStorage.getItem("docgit-" + key);
  } catch {
    return null;
  }
}
for (const id of ["defaultPaper", "defaultText"]) {
  const input = el<HTMLSelectElement>(id);
  const saved = keep(id);
  if (
    saved &&
    [...Array.from(input.options)].some((option) => option.value === saved)
  )
    input.value = saved;
  input.onchange = () => {
    keep(id, input.value);
  };
}
// The dialogs of the exports keep the same choices, so they are read again each time.
const textCopies = el<HTMLSelectElement>("textCopies");
textCopies.onchange = () => textFormat(textCopies.value);
const formats = ["docx", "odt", "pdf", "md", "txt"].map((format) => {
  const label = document.createElement("label");
  const input = document.createElement("input");
  input.type = "checkbox";
  input.dataset.format = format;
  input.onchange = () => versioned(format, input.checked);
  label.append(input, document.createElement("span"));
  return label;
});
el("versionNames").append(...formats);
function drawExports() {
  const plain = `${copy.plainText} (.txt)`;
  textCopies.options[1].text = plain;
  textCopies.value = textFormat();
  const names = ["Word", "Writer", "PDF", "Markdown", copy.plainText];
  formats.forEach((label, i) => {
    const input = label.querySelector("input")!;
    input.checked = versioned(input.dataset.format!);
    label.lastElementChild!.textContent = names[i];
  });
}
// How the comparison table shows what is new, on screen and in its copies.
const marking = el<HTMLSelectElement>("marking");
const marked = (how: string) => {
  document.documentElement.dataset.marking = how;
};
marking.value = keep("marking") === "eu" ? "eu" : "colours";
marked(marking.value);
marking.onchange = () => {
  keep("marking", marking.value);
  marked(marking.value);
};
function drawMarking() {
  copy.markings.forEach((name, i) => (marking.options[i].text = name));
  const [before, old, now, after] = copy.markingSample;
  const words = document.createElement("span");
  words.className = "words";
  words.dataset.hue = "1";
  const part = (tag: "del" | "ins", text: string) => {
    const element = document.createElement(tag);
    element.textContent = text;
    return element;
  };
  words.append(before, part("del", old), part("ins", now), after);
  el("markingSample").replaceChildren(words);
}
const motion = el<HTMLInputElement>("motion");
function drawMotion() {
  motion.checked = still();
  motion.disabled = system.matches;
}
keepStill(keep("still") === "on");
drawMotion();
system.addEventListener("change", drawMotion);
motion.onchange = () => {
  keep("still", motion.checked ? "on" : "off");
  keepStill(motion.checked);
};
const updates = el<HTMLInputElement>("updates");
updates.parentElement!.hidden = el("webUpdates").hidden = native;
updates.checked = keep("updates") !== "off";
updates.onchange = () => {
  keep("updates", updates.checked ? "on" : "off");
};
const dialog = document.querySelector<HTMLDialogElement>("#preferences")!;
let copy = (keep("language") ?? navigator.language).startsWith("fr") ? fr : en;

// The size of the page on screen. The document does not change.
const zooms = [0.75, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2];
let zoom = zooms.indexOf(Number(keep("zoom") ?? 1));
function magnify(to: number) {
  zoom = to < 0 ? 2 : Math.min(to, zooms.length - 1);
  keep("zoom", String(zooms[zoom]));
  document.documentElement.style.setProperty("--zoom", String(zooms[zoom]));
  const percent = new Intl.NumberFormat(copy === fr ? "fr" : "en", {
    style: "percent",
  });
  // On the page and in the settings.
  for (const at of ["zoom", "magnify"]) {
    el(at + "Reset").textContent = percent.format(zooms[zoom]);
    el<HTMLButtonElement>(at + "Out").disabled = !zoom;
    el<HTMLButtonElement>(at + "In").disabled = zoom === zooms.length - 1;
  }
}

// The settings, one category at a time.
type Category = keyof typeof en.categories;
const icons: Record<Category, string> = {
  general: "sliders",
  look: "ink",
  documents: "page",
  agent: "agent",
  storage: "folder",
  keys: "keys",
  updates: "down-to",
  about: "help",
};
const tabs = (Object.keys(icons) as Category[]).map((name) => {
  const tab = document.createElement("button");
  const part = document.querySelector<HTMLElement>(
    `#category [data-category="${name}"]`,
  )!;
  part.id ||= "category-" + name;
  part.setAttribute("role", "tabpanel");
  tab.id = "tab-" + name;
  tab.setAttribute("role", "tab");
  tab.setAttribute("aria-controls", part.id);
  part.setAttribute("aria-labelledby", tab.id);
  tab.append(iconOf(icons[name]), document.createElement("span"));
  tab.onclick = () => categorize(name);
  return [name, tab, part] as const;
});
el("categories").append(...tabs.map(([, tab]) => tab));
/** Open the settings at one of their parts, for example from the agent's pane. */
function categorize(name: Category) {
  if (name !== "updates") cancelRestart();
  for (const [each, tab, part] of tabs) {
    part.hidden = each !== name;
    tab.setAttribute("aria-selected", String(each === name));
    tab.tabIndex = each === name ? 0 : -1;
  }
  el("category").scrollTop = 0;
  if (name === "agent")
    drawSettings(el("agentSettings"), copy === fr, agentPane, agentTurned);
  if (name === "about") drawAbout(el("about"), copy === fr);
  if (name === "documents") drawExports();
  if (name === "storage") void listStored();
}
el("categories").onkeydown = (event) => {
  const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[
    event.key
  ];
  const at = tabs.findIndex(([, tab]) => tab === document.activeElement);
  if (!step || at < 0) return;
  event.preventDefault();
  const [name, tab] = tabs.at((at + step) % tabs.length)!;
  categorize(name);
  tab.focus();
};
categorize("general");

function render() {
  document.documentElement.lang = copy === en ? "en" : "fr";
  // A button with an icon keeps its words in a span.
  for (const key of [
    "settings",
    "heading",
    "nameTitle",
    "keysTitle",
    "defaultsTitle",
    "defaultPaperLabel",
    "exportsTitle",
    "textLabel",
    "webUpdates",
    "updatesTitle",
    "versionNamesTitle",
    "textCopiesLabel",
    "magnifyTitle",
    "markingTitle",
    "markingLabel",
    "motionTitle",
    "motionLabel",
    "motionHint",
    "storedTitle",
    "languageTitle",
    "lookTitle",
    "auto",
    "light",
    "dark",
    "storageTitle",
    "done",
  ] as const)
    (el(key).querySelector(":scope > span") ?? el(key)).textContent = copy[key];
  drawMarking();
  for (const [name, tab] of tabs)
    tab.lastElementChild!.textContent = copy.categories[name];
  el("categories").setAttribute("aria-label", copy.heading);
  drawUpdates(copy === fr);
  drawAbout(el("about"), copy === fr);
  drawExports();
  const mac = /Mac/.test(navigator.platform);
  const names: Record<string, string> = {
    mod: mac ? "⌘" : "Ctrl",
    alt: mac ? "⌥" : "Alt",
    shift: mac ? "⇧" : copy === fr ? "Maj" : "Shift",
    Enter: mac ? "↩" : copy === fr ? "Entrée" : "Enter",
    click: copy.click,
  };
  el("keys").replaceChildren(
    ...copy.keys.flatMap(([what, keys]) => {
      const [term, press] = ["dt", "dd"].map((kind) =>
        document.createElement(kind),
      );
      term.textContent = what;
      const all = keys.split(" ").map((key) => names[key] ?? key);
      press.textContent = all.join(mac && !keys.includes("click") ? "" : " + ");
      return [term, press];
    }),
  );
  el("more").setAttribute("aria-label", copy.more);
  el("toggle").setAttribute("aria-label", copy.sidebar);
  const settings = copy.settings.replace("…", "");
  el("quickSettings").setAttribute("aria-label", settings);
  el("quickSettings").title = settings;
  for (const key of ["zoom", "zoomOut", "zoomIn", "repository"] as const)
    el(key).setAttribute("aria-label", copy[key]);
  el("zoomReset").title = el("magnifyReset").title = copy.zoomReset;
  el("magnifyOut").setAttribute("aria-label", copy.zoomOut);
  el("magnifyIn").setAttribute("aria-label", copy.zoomIn);
  el("repository").title = copy.repository;
  magnify(zoom);
  el("english").setAttribute("aria-pressed", String(copy === en));
  el("french").setAttribute("aria-pressed", String(copy === fr));
}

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
/** The sidebar folds when there is no room for it, and comes back when there is. */
let wanted = true;
let room = true;
function fit() {
  const beside = document.querySelector("main")!.classList.contains("paned");
  const next = !narrow.matches && (!beside || innerWidth >= 1050);
  if (next === room) return;
  room = next;
  el("window").classList.toggle("folded", !room && wanted && !narrow.matches);
  sidebar(room && wanted);
}
look(keep("look") ?? "auto");
fit();
addEventListener("resize", fit);
addEventListener("pane", fit);
el("toggle").onclick = () => {
  const show = el("sidebar").hidden;
  // Opened where there is no room, it is only for a moment.
  if (room) wanted = show;
  el("window").classList.remove("folded");
  sidebar(show);
};
for (const key of ["auto", "light", "dark"])
  el(key).onclick = () => look(keep("look", key) ?? key);
el("settings").onclick = () => {
  describeStorage();
  el<HTMLInputElement>("myName").value = keep("name") ?? "";
  categorize("general");
  dialog.showModal();
};
/** Open the settings at one of their parts. */
function openSettings(name: Category) {
  el("settings").click();
  categorize(name);
  tabs.find(([each]) => each === name)![1].focus();
}
addEventListener("agentsettings", () => openSettings("agent"));
addEventListener("settings", (event) =>
  openSettings((event as CustomEvent<Category>).detail),
);

el("myName").onchange = () =>
  keep("name", el<HTMLInputElement>("myName").value.trim());
for (const at of ["zoom", "magnify"]) {
  el(at + "Out").onclick = () => magnify(Math.max(zoom - 1, 0));
  el(at + "In").onclick = () => magnify(zoom + 1);
  el(at + "Reset").onclick = () => magnify(2);
}
el("repository").onclick = (event) => {
  // The page of a desktop app goes nowhere. The system opens its browser.
  if (!native) return;
  event.preventDefault();
  tell({ action: "repository" });
};
el("quickSettings").onclick = () => el("settings").click();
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
  // A part that was unfolded is folded again next time.
  menu.addEventListener("toggle", () => {
    const nest = menu.querySelector<HTMLDetailsElement>(".nest");
    if (nest && !menu.open) nest.open = false;
  });
  menu.onkeydown = (event) => {
    if (event.key === "Escape" && menu.open) {
      menu.open = false;
      button.focus();
    }
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (!step || !menu.open) return;
    event.preventDefault();
    const items = [
      ...menu.querySelectorAll<HTMLElement>("button:enabled, .nest > summary"),
    ].filter((item) => item.offsetParent);
    const at = items.indexOf(document.activeElement as HTMLElement);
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
  if (chosen && narrow.matches && !chosen.closest(".heading, #historyActions"))
    sidebar(false);
});
setLanguage(copy === fr);
render();
startProjects();
startUpdates();
