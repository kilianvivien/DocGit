// What DocGit is, what it is made with, and the licences of all of it.
import { iconOf } from "./points.js";
import { appVersion } from "./updates.js";

/** What each does here. */
const made: [string, string, string][] = [
  ["Rust", "History, comparison, files", "Historique, comparaison, fichiers"],
  ["ProseMirror", "Text editor", "Éditeur de texte"],
  ["SQLite", "Project files", "Fichiers de projet"],
  ["TypeScript, esbuild", "Interface", "Interface"],
  ["WebAssembly", "The core, in the browser", "Le cœur, dans le navigateur"],
  ["Swift, AppKit, WebKit", "Mac app", "Application Mac"],
  ["tao, wry, rfd", "Linux and Windows apps", "Applications Linux et Windows"],
  ["Liberation Serif", "Font of the pages", "Police des pages"],
  ["ACP, MCP", "Link with the agents", "Lien avec les agents"],
];
/** The licence that DocGit uses, where a component offers a choice. */
const family = (licence: string) => {
  const names: Record<string, string> = {
    "Apache-2.0": "Apache 2.0",
    "BSD-3-Clause": "BSD",
    "MPL-2.0": "Mozilla 2.0",
    "OFL-1.1": "SIL Open Font 1.1",
    "Unicode-3.0": "Unicode 3.0",
  };
  return licence
    .split(" AND ")
    .map((one) => one.replace(/[()]/g, "").split(" OR "))
    .map((some) => (some.includes("MIT") ? "MIT" : some[0]))
    .map((name) => names[name] ?? name)
    .sort()
    .join(" + ");
};

const words = {
  en: {
    version: (version: string) => `Version ${version}, preview`,
    browser: "Web prototype, preview",
    what: "Version control for documents. Your projects stay on your device.",
    free: "DocGit is open source, under the Apache License 2.0.",
    open: "Licences and acknowledgements…",
    title: "Licences and acknowledgements",
    thanks: "Thank you to everyone who writes and maintains this work.",
    made: "Made with",
    agents:
      "Mistral Vibe, Codex, Antigravity, Claude Code and Albert API are separate products of their makers, not affiliated with DocGit.",
    parts: "Open source components",
    all: "Each app uses some of them. Their source is on crates.io or npm.",
    other: "Other licences",
    pick: "Read a licence",
    choose: "Choose a component",
    loading: "Loading…",
    lost: "The licences could not be loaded. They are also in LICENSES.txt, with the app.",
    done: "Done",
  },
  fr: {
    version: (version: string) => `Version ${version}, aperçu`,
    browser: "Prototype web, aperçu",
    what: "Le contrôle de version pour les documents. Vos projets restent sur votre appareil.",
    free: "DocGit est un logiciel libre, sous licence Apache 2.0.",
    open: "Licences et remerciements…",
    title: "Licences et remerciements",
    thanks:
      "Merci à toutes les personnes qui écrivent et entretiennent ce travail.",
    made: "Conçu avec",
    agents:
      "Mistral Vibe, Codex, Antigravity, Claude Code et Albert API sont des produits distincts de leurs éditeurs, sans lien avec DocGit.",
    parts: "Composants open source",
    all: "Chaque application en utilise une partie. Le code source est sur crates.io ou npm.",
    other: "Autres licences",
    pick: "Lire une licence",
    choose: "Choisir un composant",
    loading: "Chargement…",
    lost: "Les licences n’ont pas pu être chargées. Elles sont aussi dans LICENSES.txt, avec l’application.",
    done: "Fermer",
  },
};
const make = <K extends keyof HTMLElementTagNameMap>(
  tag: K,
  ...inside: (string | Node)[]
) => {
  const element = document.createElement(tag);
  element.append(...inside);
  return element;
};

export function drawAbout(root: HTMLElement, french: boolean) {
  const t = french ? words.fr : words.en;
  const version = appVersion();
  const open = make("button", t.open);
  open.type = "button";
  open.id = "openCredits";
  open.className = "plain";
  open.onclick = () => void credits(french);
  const head = make(
    "div",
    iconOf("branch"),
    make(
      "div",
      make("strong", "DocGit"),
      make("small", version ? t.version(version) : t.browser),
    ),
  );
  head.className = "aboutHead";
  root.replaceChildren(head, make("p", t.what), make("p", t.free), open);
}

async function credits(french: boolean) {
  const t = french ? words.fr : words.en;
  const dialog = document.getElementById("credits") as HTMLDialogElement;
  const title = make("h2", t.title);
  title.id = "creditsTitle";
  const list = make("dl");
  for (const [name, english, inFrench] of made)
    list.append(
      make("div", make("dt", name), make("dd", french ? inFrench : english)),
    );
  const parts = make("div", make("p", t.loading));
  const done = make("button", t.done);
  const form = make("form", done);
  form.method = "dialog";
  const body = make(
    "div",
    make("p", t.thanks),
    make("h3", t.made),
    list,
    make("p", t.agents),
    parts,
  );
  body.className = "creditsBody";
  // It scrolls, so the keyboard must be able to reach it.
  body.tabIndex = 0;
  body.setAttribute("role", "region");
  body.setAttribute("aria-labelledby", title.id);
  dialog.replaceChildren(title, body, form);
  dialog.showModal();
  done.focus();
  try {
    const { parts: all, texts } = await import("./licences.js");
    const groups = new Map<string, Set<string>>();
    for (const { name, licence } of all) {
      const key = family(licence);
      groups.set(key, (groups.get(key) ?? new Set()).add(name));
    }
    // A licence that hardly anything uses gets no line of its own.
    const other = new Set<string>();
    for (const [name, users] of groups)
      if (users.size < 3) {
        groups.delete(name);
        for (const user of users) other.add(`${user} (${name})`);
      }
    const rows = [...groups].sort(([, a], [, b]) => b.size - a.size);
    rows.push([t.other, other]);
    const pick = make("select");
    pick.id = "licenceOf";
    pick.add(new Option(t.choose, ""));
    all.forEach(({ name, version }, at) =>
      pick.add(new Option(`${name} ${version}`.trim(), String(at))),
    );
    const text = make("div");
    text.id = "licenceText";
    text.lang = "en";
    pick.onchange = () => {
      const part = all[Number(pick.value)];
      text.replaceChildren(
        ...(pick.value ? part.texts : []).flatMap((at) => flow(texts[at])),
      );
    };
    parts.replaceChildren(
      make("h3", t.parts),
      make("p", t.all),
      ...rows.map(([name, users]) => {
        const count = make("small", String(users.size));
        return make(
          "details",
          make("summary", make("strong", name), count),
          make("p", [...users].join(", ")),
        );
      }),
      make("label", make("span", t.pick), pick),
      text,
    );
  } catch {
    parts.replaceChildren(make("p", t.lost));
  }
}

/** A licence as ordinary paragraphs. The files are broken into short lines and drawn rules. */
function flow(text: string) {
  return text
    .replace(/^[\s=*#\/_-]{3,}$/gm, "")
    .split(/\n\s*\n/)
    .map((part) => part.replace(/\s+/g, " ").trim())
    .filter(Boolean)
    .map((part) => make("p", part));
}
