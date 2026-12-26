import { native } from "./native.js";

/** One action of a menu, or a line between two groups. */
export type Item = { label: string; run(): void; off?: boolean } | "line";

let close: (() => void) | undefined;

/** Show a menu where the person clicked, or beside the button when it came from the keyboard. */
function show(from: HTMLElement, x: number, y: number, items: Item[]) {
  close?.();
  const menu = document.createElement("div");
  menu.id = "context";
  menu.className = "menu glass";
  menu.setAttribute("role", "menu");
  const leave = (back: boolean) => {
    if (close !== end) return;
    close = undefined;
    menu.remove();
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
    button.setAttribute("role", "menuitem");
    button.textContent = item.label;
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
    all.at((at + step) % all.length)?.focus();
  };
  document.body.append(menu);
  const box = menu.getBoundingClientRect();
  menu.style.left = Math.max(6, Math.min(x, innerWidth - box.width - 6)) + "px";
  menu.style.top =
    Math.max(6, Math.min(y, innerHeight - box.height - 6)) + "px";
  close = end;
  for (const kind of ["pointerdown", "wheel", "blur", "resize"])
    addEventListener(kind, outside, true);
  menu.querySelector<HTMLButtonElement>("button:enabled")?.focus();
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
      );
    }
    // Text keeps the menu of the system, with its spelling. Elsewhere, in an app, that menu
    // would only offer to load the page again.
    const page = !event.shiftKey && pageOf(event);
    if (page && page.items.length) {
      event.preventDefault();
      return show(page.from, page.x, page.y, page.items);
    }
    const text = target.closest?.("input, textarea, [contenteditable=true], a");
    if (native && !text && getSelection()?.isCollapsed !== false)
      event.preventDefault();
  });
}
