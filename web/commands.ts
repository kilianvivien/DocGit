/**
 * Every command in one list, found by typing. It presses the buttons of the page, so a command is
 * here only when it can be used, and does the same thing from both places.
 */
import { iconOf } from "./points.js";

export type Command = {
  label: string;
  note?: string;
  /** An icon of the page, or a drawing or letter taken from a button. */
  icon?: string | Element;
  keys?: string;
  run(): void;
};

/** The place of an icon, kept when there is none so that the words stay in line. */
export function signOf(icon?: string | Element) {
  const sign = document.createElement("i");
  sign.className = "sign";
  sign.setAttribute("aria-hidden", "true");
  if (typeof icon === "string") sign.append(iconOf(icon));
  else if (icon) {
    const drawing = icon.cloneNode(true) as Element;
    drawing.removeAttribute("id");
    sign.append(drawing);
  }
  return sign;
}

const el = <T extends HTMLElement>(id: string) =>
  document.getElementById(id) as T;
const groups = [
  "#bar",
  "#projectActions",
  "#moreMenu .menu",
  "#sidebar",
  "#format",
  "#zoom",
];
/** These change with the text, or only open what is listed here already. */
const left =
  "#projectList *, #branchList *, #branchChoices *, #outline *, summary, .swatch, #moreTools, #findOpen, .twin";

/** Lowercase and without accents, so that `editer` finds `Éditer`. */
const simple = (text: string) =>
  text
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .replaceAll("’", "'")
    .toLowerCase();

function pressable(): Command[] {
  const seen = new Set<string>();
  const out: Command[] = [];
  for (const group of groups)
    for (const button of document.querySelectorAll<HTMLButtonElement>(
      `${group} button`,
    )) {
      const label = (
        button.getAttribute("aria-label") ?? button.textContent!
      ).trim();
      const hidden = button.closest<HTMLElement>("[hidden]");
      // The tools work even when their bar is put away.
      const away =
        hidden && !(hidden.id === "format" && !el("formatOpen").hidden);
      if (!label || button.disabled || away || button.matches(left)) continue;
      if (hidden && hidden.id !== "format" && hidden.id !== "sidebar") continue;
      if (seen.has(label)) continue;
      seen.add(label);
      // The tooltip of a tool ends with its shortcut.
      const keys = button.title.startsWith(label + " (")
        ? button.title.slice(label.length + 2, -1)
        : button.dataset.keys;
      const icon =
        button.querySelector("svg") ??
        (button.textContent!.trim().length < 3
          ? button.firstElementChild
          : undefined) ??
        undefined;
      out.push({ label, keys, icon, run: () => button.click() });
    }
  return out;
}

let commands: Command[] = [];
let searchable: string[] = [];
let shown: Command[] = [];
let at = 0;

function draw(none: string) {
  const words = simple(el<HTMLInputElement>("commandWords").value)
    .split(/\s+/)
    .filter(Boolean);
  shown = commands.filter((_, i) =>
    words.every((word) => searchable[i].includes(word)),
  );
  at = 0;
  el("commandList").replaceChildren(
    ...shown.map(({ label, note, icon, keys }, i) => {
      const row = document.createElement("li");
      row.id = "command" + i;
      row.setAttribute("role", "option");
      const sign = signOf(icon);
      const name = document.createElement("span");
      name.textContent = label;
      row.append(sign, name);
      if (note) {
        const small = document.createElement("small");
        small.textContent = note;
        row.append(small);
      }
      if (keys) {
        const press = document.createElement("kbd");
        press.textContent = keys;
        row.append(press);
      }
      row.onclick = () => choose(i);
      return row;
    }),
  );
  el("commandNone").textContent = shown.length ? "" : none;
  mark();
}
function mark() {
  [...el("commandList").children].forEach((row, i) =>
    row.setAttribute("aria-selected", String(i === at)),
  );
  const words = el("commandWords");
  if (shown.length) words.setAttribute("aria-activedescendant", "command" + at);
  else words.removeAttribute("aria-activedescendant");
  el("commandList").children[at]?.scrollIntoView({ block: "nearest" });
}
function choose(i: number) {
  const command = shown[i];
  const dialog = el<HTMLDialogElement>("commands");
  if (!command) return;
  // A command may open a dialog of its own, or need the selection of the text.
  dialog.addEventListener("close", () => command.run(), { once: true });
  dialog.close();
}

/** `more` gives the places to go to, such as the branches and the headings. */
export function openCommands(
  text: { title: string; find: string; none: string },
  more: Command[],
) {
  const dialog = el<HTMLDialogElement>("commands");
  if (document.querySelector("dialog[open]")) return;
  commands = [...pressable(), ...more];
  searchable = commands.map(({ label, note }) =>
    simple(`${label} ${note ?? ""}`),
  );
  el("commandList").setAttribute("aria-label", text.title);
  dialog.setAttribute("aria-label", text.title);
  const words = el<HTMLInputElement>("commandWords");
  words.placeholder = text.find;
  words.setAttribute("aria-label", text.find);
  words.value = "";
  words.oninput = () => draw(text.none);
  dialog.onkeydown = (event) => {
    if (event.isComposing) return;
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (step && shown.length) {
      event.preventDefault();
      at = (at + step + shown.length) % shown.length;
      mark();
    }
    if (event.key === "Enter") {
      event.preventDefault();
      choose(at);
    }
  };
  // A press beside the list closes it, as with any menu.
  dialog.onclick = (event) => {
    if (event.target === dialog) dialog.close();
  };
  dialog.showModal();
  draw(text.none);
  words.focus();
}
