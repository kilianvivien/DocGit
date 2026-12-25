import { describeStorage, setLanguage, startProjects } from "./projects.js";

const en = {
  settings: "Settings…",
  heading: "Settings",
  languageTitle: "Language",
  lookTitle: "Appearance",
  auto: "Automatic",
  light: "Light",
  dark: "Dark",
  storageTitle: "Storage",
  more: "More",
  done: "Done",
  sidebar: "Sidebar",
};
const fr: typeof en = {
  settings: "Réglages…",
  heading: "Réglages",
  languageTitle: "Langue",
  lookTitle: "Apparence",
  auto: "Automatique",
  light: "Clair",
  dark: "Sombre",
  storageTitle: "Stockage",
  more: "Plus",
  done: "Fermer",
  sidebar: "Volet latéral",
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
const dialog = document.querySelector<HTMLDialogElement>("#preferences")!;
let copy = (keep("language") ?? navigator.language).startsWith("fr") ? fr : en;

function render() {
  document.documentElement.lang = copy === en ? "en" : "fr";
  for (const key of [
    "settings",
    "heading",
    "languageTitle",
    "lookTitle",
    "auto",
    "light",
    "dark",
    "storageTitle",
    "done",
  ] as const)
    el(key).textContent = copy[key];
  el("more").setAttribute("aria-label", copy.more);
  el("toggle").setAttribute("aria-label", copy.sidebar);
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
sidebar(!narrow.matches);
look(keep("look") ?? "auto");
/** Slide the sidebar in or out, where the browser can and the person wants motion. */
function slide(show: boolean) {
  const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (calm || !document.startViewTransition) sidebar(show);
  else document.startViewTransition(() => sidebar(show));
}
el("toggle").onclick = () => slide(el("sidebar").hidden);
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
  if (chosen && narrow.matches && !chosen.closest(".heading, #historyActions"))
    slide(false);
});
setLanguage(copy === fr);
render();
startProjects();
