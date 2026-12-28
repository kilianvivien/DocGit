/**
 * Every shortcut, once: the settings, the guide and the menus show this list, and the page obeys
 * it. The editor and the comparison table answer for their own keys.
 */
import { native } from "./native.js";

const mac = /Mac|iPhone|iPad/.test(navigator.platform);
/** The Mac app has a menu bar, with a few keys of its own. */
const menus = native && mac;

type Shortcut = {
  en: string;
  fr: string;
  keys: string;
  /** In the menu bar of the Mac app. */
  menu?: string;
  /** The button that does the same, or a name that the page knows. */
  does?: string;
  only?: "web" | "app" | "menus";
};
/** `view` is the key that a browser leaves free beside a digit. */
const groups: { en: string; fr: string; all: Shortcut[] }[] = [
  {
    en: "Get around",
    fr: "Se déplacer",
    all: [
      {
        en: "Write",
        fr: "Rédiger",
        keys: "view 1",
        menu: "mod 1",
        does: "write",
      },
      {
        en: "Tracks",
        fr: "Pistes",
        keys: "view 2",
        menu: "mod 2",
        does: "showTracks",
      },
      {
        en: "Compare",
        fr: "Comparer",
        keys: "view 3",
        menu: "mod 3",
        does: "showCompare",
      },
      {
        en: "Pane beside the text",
        fr: "Volet à côté du texte",
        keys: "view 4",
        menu: "mod alt I",
        does: "openPoints",
      },
      { en: "Comments", fr: "Commentaires", keys: "view 5", does: "comments" },
      {
        en: "Sidebar",
        fr: "Volet latéral",
        keys: "view 0",
        menu: "ctrl mod S",
        does: "toggle",
      },
      {
        en: "Focus mode",
        fr: "Mode concentration",
        keys: "mod shift F",
        does: "focusMode",
      },
      {
        en: "All commands",
        fr: "Toutes les commandes",
        keys: "mod shift P",
        menu: "F1",
      },
      {
        en: "Keyboard shortcuts",
        fr: "Raccourcis clavier",
        keys: "mod /",
        does: "shortcuts",
      },
      { en: "Settings", fr: "Réglages", keys: "mod ,", does: "settings" },
    ],
  },
  {
    en: "Versions and files",
    fr: "Versions et fichiers",
    all: [
      { en: "Commit", fr: "Valider", keys: "mod shift Enter", does: "commit" },
      {
        en: "New branch",
        fr: "Nouvelle branche",
        keys: "mod shift B",
        does: "newBranch",
      },
      {
        en: "Save now",
        fr: "Enregistrer maintenant",
        keys: "mod S",
        does: "save",
      },
      {
        en: "Import a returned copy",
        fr: "Importer une copie renvoyée",
        keys: "mod shift I",
        only: "menus",
      },
      {
        en: "Export a Word copy",
        fr: "Exporter une copie Word",
        keys: "mod shift E",
        does: "exportWord",
      },
      { en: "Print", fr: "Imprimer", keys: "mod P", does: "print" },
      { en: "Undo", fr: "Annuler", keys: "mod Z" },
      { en: "Redo", fr: "Rétablir", keys: "mod shift Z" },
    ],
  },
  {
    en: "Write",
    fr: "Rédiger",
    all: [
      { en: "Bold", fr: "Gras", keys: "mod B" },
      { en: "Italic", fr: "Italique", keys: "mod I" },
      { en: "Underline", fr: "Souligné", keys: "mod U" },
      { en: "Strikethrough", fr: "Barré", keys: "mod shift X" },
      { en: "Text", fr: "Texte", keys: "mod alt 0" },
      { en: "Heading 1, 2 or 3", fr: "Titre 1, 2 ou 3", keys: "mod alt 1–3" },
      { en: "Numbered article", fr: "Article numéroté", keys: "mod alt 4" },
      { en: "Numbered list", fr: "Liste numérotée", keys: "mod shift 7" },
      { en: "Bulleted list", fr: "Liste à puces", keys: "mod shift 8" },
      { en: "Quote", fr: "Citation", keys: "mod shift 9" },
      {
        en: "Level of a list item",
        fr: "Niveau d’un élément de liste",
        keys: "Tab",
      },
      {
        en: "Move the paragraph",
        fr: "Déplacer le paragraphe",
        keys: "alt ↑↓",
      },
      { en: "Line break", fr: "Saut de ligne", keys: "shift Enter" },
      {
        en: "Start on a new page",
        fr: "Commencer sur une nouvelle page",
        keys: "mod Enter",
      },
      { en: "Link", fr: "Lien", keys: "mod K" },
      { en: "Footnote", fr: "Note de bas de page", keys: "mod alt F" },
    ],
  },
  {
    en: "Review",
    fr: "Relire",
    all: [
      {
        en: "Comment on the selection",
        fr: "Commenter la sélection",
        keys: "mod alt M",
      },
      { en: "Find and replace", fr: "Rechercher et remplacer", keys: "mod F" },
      {
        en: "Next result",
        fr: "Résultat suivant",
        keys: "mod G",
        does: "findNext",
      },
      {
        en: "Previous result",
        fr: "Résultat précédent",
        keys: "mod shift G",
        does: "findPrevious",
      },
      {
        en: "Menu of the system, with its spelling",
        fr: "Menu du système, avec son orthographe",
        keys: "shift click",
      },
    ],
  },
  {
    en: "Comparison table and room",
    fr: "Tableau comparatif et salle",
    all: [
      {
        en: "Go from cell to cell",
        fr: "Aller d’une cellule à l’autre",
        keys: "↑↓←→",
      },
      {
        en: "Use the passage in the final text",
        fr: "Reprendre le passage dans le texte final",
        keys: "Enter",
      },
      {
        en: "Move a column, from its name",
        fr: "Déplacer une colonne, depuis son nom",
        keys: "alt ←→",
      },
      {
        en: "Empty the room screen",
        fr: "Vider l’écran de la salle",
        keys: "mod alt B",
      },
    ],
  },
];
const here = groups.map((group) => ({
  ...group,
  all: group.all.filter(
    ({ only }) =>
      !only || (only === "menus" ? menus : (only === "app") === native),
  ),
}));

const names = (french: boolean): Record<string, string> => ({
  mod: mac ? "⌘" : "Ctrl",
  view: mac ? "⌃" : "Alt",
  ctrl: mac ? "⌃" : "Ctrl",
  alt: mac ? "⌥" : "Alt",
  shift: mac ? "⇧" : french ? "Maj" : "Shift",
  Enter: mac ? "↩" : french ? "Entrée" : "Enter",
  Tab: mac ? "⇥" : "Tab",
  click: french ? "clic droit" : "right click",
});
const parts = ({ keys, menu }: Shortcut, french: boolean) =>
  ((menus && menu) || keys)
    .split(" ")
    .map((part) => names(french)[part] ?? part);

/** The whole list, as it is shown in the settings and in the guide. */
export function shortcutList(french: boolean) {
  return here.map((group) => {
    const section = document.createElement("section");
    const title = document.createElement("h4");
    title.textContent = french ? group.fr : group.en;
    const list = document.createElement("dl");
    for (const shortcut of group.all) {
      const row = document.createElement("div");
      const what = document.createElement("dt");
      what.textContent = french ? shortcut.fr : shortcut.en;
      const press = document.createElement("dd");
      press.append(
        ...parts(shortcut, french).map((part) => {
          const cap = document.createElement("kbd");
          cap.textContent = part;
          return cap;
        }),
      );
      row.append(what, press);
      list.append(row);
    }
    section.append(title, list);
    return section;
  });
}

/** The menus and the list of commands show the keys beside the name. */
export function markShortcuts(french: boolean) {
  for (const shortcut of here.flatMap(({ all }) => all)) {
    const button = shortcut.does && document.getElementById(shortcut.does);
    if (button)
      button.dataset.keys = parts(shortcut, french).join(mac ? "" : "+");
  }
}

/** What these keys ask for. A letter is the one that is written on the key, in every layout. */
export function asked(event: KeyboardEvent): string | undefined {
  // AltGr writes a character.
  if (event.getModifierState("AltGraph")) return;
  const mod = mac
    ? event.metaKey && !event.ctrlKey
    : event.ctrlKey && !event.metaKey;
  const view = mac
    ? event.ctrlKey && !event.metaKey
    : event.altKey && !event.ctrlKey;
  const { keyCode, key, shiftKey } = event;
  return here
    .flatMap(({ all }) => all)
    .find(({ keys, does }) => {
      if (!does) return false;
      const all = keys.split(" ");
      const last = all.at(-1)!;
      if (all[0] === "view")
        return (
          view &&
          !shiftKey &&
          event.altKey === !mac &&
          event.code === "Digit" + last
        );
      if (!mod || event.altKey !== all.includes("alt")) return false;
      // On some keyboards these need the shift key.
      if (last === "/" || last === ",") return key === last;
      if (shiftKey !== all.includes("shift")) return false;
      return last.length === 1
        ? String.fromCharCode(keyCode) === last
        : key === last;
    })?.does;
}
