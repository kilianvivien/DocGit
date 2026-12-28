import { signOf } from "./commands.js";
import { still } from "./motion.js";
import { native } from "./native.js";

/** One action of a menu, or a line between two groups. */
export type Item =
  | {
      label: string;
      run(): void;
      off?: boolean;
      icon?: string | Element;
      keys?: string;
      /** It takes something away. */
      danger?: boolean;
      /** One of several, and whether it is the one in use. */
      on?: boolean;
      /** A few words beside the name. */
      note?: string;
    }
  | "line";

let close: (() => void) | undefined;

/** It is no menu any more, and fades from where it was. */
function vanish(menu: HTMLElement) {
  if (still()) return menu.remove();
  menu.removeAttribute("id");
  menu.removeAttribute("role");
  menu.setAttribute("aria-hidden", "true");
  menu.inert = true;
  menu.animate(
    { opacity: [1, 0] },
    { duration: 110, fill: "forwards" },
  ).onfinish = () => menu.remove();
}

/** Show a menu where the person clicked, or beside the button when it came from the keyboard. */
function show(
  from: HTMLElement,
  x: number,
  y: number,
  items: Item[],
  mouse = true,
) {
  close?.();
  const menu = document.createElement("div");
  menu.id = "context";
  menu.className = "menu glass context";
  menu.tabIndex = -1;
  menu.setAttribute("role", "menu");
  const leave = (back: boolean) => {
    if (close !== end) return;
    close = undefined;
    vanish(menu);
    for (const kind of ["pointerdown", "wheel", "blur", "resize"])
      removeEventListener(kind, outside, true);
    if (back) from.focus();
  };
  const end = () => leave(false);
  const outside = (event: Event) => {
    if (event.type === "blur" && event.target !== window) return;
    if (!(event.target instanceof Node && menu.contains(event.target))) end();
  };
  for (const item of items) {
    if (item === "line") {
      menu.append(document.createElement("hr"));
      continue;
    }
    const button = document.createElement("button");
    button.setAttribute(
      "role",
      item.on === undefined ? "menuitem" : "menuitemradio",
    );
    if (item.on !== undefined)
      button.setAttribute("aria-checked", String(item.on));
    const name = document.createElement("span");
    name.textContent = item.label;
    button.append(signOf(item.icon), name);
    if (item.note) {
      const note = document.createElement("small");
      note.textContent = item.note;
      button.append(note);
    }
    if (item.keys) {
      const keys = document.createElement("kbd");
      keys.setAttribute("aria-hidden", "true");
      keys.textContent = item.keys;
      button.append(keys);
    }
    button.classList.toggle("danger", !!item.danger);
    button.disabled = !!item.off;
    // A sheet it opens then gives the focus back to the row.
    button.onclick = () => {
      leave(true);
      item.run();
    };
    menu.append(button);
  }
  menu.oncontextmenu = (event) => event.preventDefault();
  menu.onkeydown = (event) => {
    event.stopPropagation();
    if (event.key === "Tab") return leave(true);
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (event.key !== "Escape" && !step) return;
    event.preventDefault();
    if (!step) return leave(true);
    const all = [...menu.querySelectorAll<HTMLButtonElement>("button:enabled")];
    const at = all.indexOf(document.activeElement as HTMLButtonElement);
    all.at(at < 0 && step < 0 ? -1 : (at + step) % all.length)?.focus();
  };
  // One action is marked at a time, whether the mouse or the keys chose it.
  menu.onpointermove = (event) => {
    const button = (event.target as Element).closest("button");
    if (button?.disabled === false) {
      if (button !== document.activeElement) button.focus();
    } else if (document.activeElement !== menu) menu.focus();
  };
  menu.onpointerleave = () => close === end && menu.focus();
  document.body.append(menu);
  // Its own size, not the one it has while it unfolds.
  const { offsetWidth: wide, offsetHeight: high } = menu;
  const left = Math.max(6, Math.min(x, innerWidth - wide - 6));
  const top = Math.max(6, Math.min(y, innerHeight - high - 6));
  menu.style.left = left + "px";
  menu.style.top = top + "px";
  // It grows from the pointer.
  menu.style.transformOrigin = `${x - left}px ${y - top}px`;
  close = end;
  for (const kind of ["pointerdown", "wheel", "blur", "resize"])
    addEventListener(kind, outside, true);
  const first = menu.querySelector<HTMLButtonElement>("button:enabled");
  (mouse ? menu : (first ?? menu)).focus();
}

/** A menu that a button opens, under it. */
export function menuUnder(button: HTMLElement, name: string, items: Item[]) {
  const box = button.getBoundingClientRect();
  show(button, box.left, box.bottom + 4, items, false);
  const menu = document.getElementById("context")!;
  menu.setAttribute("aria-label", name);
  menu.querySelector<HTMLElement>('[aria-checked="true"]:enabled')?.focus();
}

export type Spot = { from: HTMLElement; x: number; y: number; items: Item[] };

/**
 * `menuOf` gives the menu of a button, or nothing where it has none, and `pageOf` that of the
 * text. With Shift, the text gives the menu of the system, with its spelling.
 */
export function contextMenus(
  menuOf: (button: HTMLButtonElement) => Item[] | undefined,
  pageOf: (event: MouseEvent) => Spot | undefined,
) {
  addEventListener("contextmenu", (event) => {
    const target = event.target as Element;
    const button = target.closest?.<HTMLButtonElement>("button");
    const items = button && menuOf(button);
    if (items?.length) {
      event.preventDefault();
      const box = button!.getBoundingClientRect();
      const mouse = event.clientX || event.clientY;
      // The menu key may report the corner of the window.
      return show(
        button!,
        mouse ? event.clientX : box.left + 20,
        mouse ? event.clientY : box.bottom,
        items,
        event.button === 2,
      );
    }
    // Text keeps the menu of the system, with its spelling. Elsewhere, in an app, that menu
    // would only offer to load the page again.
    const page = !event.shiftKey && pageOf(event);
    if (page && page.items.length) {
      event.preventDefault();
      return show(page.from, page.x, page.y, page.items, event.button === 2);
    }
    const text = target.closest?.("input, textarea, [contenteditable=true], a");
    if (native && !text && getSelection()?.isCollapsed !== false)
      event.preventDefault();
  });
}
