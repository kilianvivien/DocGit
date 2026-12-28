// Things that are carried with the mouse or a finger. The browser's own drag and drop shows a frozen
// picture and does not work with a finger, so this follows the pointer itself.
import { still } from "./motion.js";

type Drag = {
  /** Whether it can be carried now. Without this, always. */
  when?: () => boolean;
  /** What follows the pointer. */
  ghost: () => HTMLElement;
  start?: () => void;
  move: (x: number, y: number) => void;
  /** `dropped` is false when the person gave up, with Escape for example. */
  end: (dropped: boolean, x: number, y: number) => void;
};
const FAR = 5;

/** Let this handle carry something. A press that does not move stays a click. */
export function drag(handle: HTMLElement, what: Drag) {
  if (!what.when) handle.classList.add("handle");
  handle.addEventListener("pointerdown", (down) => {
    if (down.button || !down.isPrimary || what.when?.() === false) return;
    const at = down.target as HTMLElement;
    if (at.closest("input, textarea, select")) return;
    let ghost: HTMLElement | undefined;
    let [x, y] = [down.clientX, down.clientY];
    const box = handle.getBoundingClientRect();
    const grip = [x - box.left, y - box.top];
    const place = () => {
      if (ghost) ghost.style.translate = `${x - grip[0]}px ${y - grip[1]}px`;
    };
    const move = (event: PointerEvent) => {
      if (event.pointerId !== down.pointerId) return;
      [x, y] = [event.clientX, event.clientY];
      if (!ghost) {
        if (Math.hypot(x - down.clientX, y - down.clientY) < FAR) return;
        ghost = what.ghost();
        ghost.setAttribute("aria-hidden", "true");
        document.body.append(ghost);
        if (ghost.classList.contains("passage")) grip.splice(0, 2, 14, 14);
        document.documentElement.classList.add("carrying");
        getSelection()?.removeAllRanges();
        what.start?.();
      }
      event.preventDefault();
      place();
      what.move(x, y);
    };
    const over = (dropped: boolean) => {
      removeEventListener("pointermove", move);
      removeEventListener("pointerup", up);
      removeEventListener("pointercancel", cancel);
      removeEventListener("keydown", key, true);
      if (!ghost) return;
      document.documentElement.classList.remove("carrying");
      const carried = ghost;
      ghost = undefined;
      if (still()) carried.remove();
      else
        carried.animate(
          { opacity: [1, 0], scale: ["1", "0.96"] },
          { duration: 140, easing: "ease-out", fill: "forwards" },
        ).onfinish = () => carried.remove();
      // The click that follows a drag must not open anything.
      const quiet = (event: Event) => {
        event.preventDefault();
        event.stopPropagation();
      };
      addEventListener("click", quiet, { capture: true, once: true });
      setTimeout(() => removeEventListener("click", quiet, true), 0);
      what.end(dropped, x, y);
    };
    const up = (event: PointerEvent) =>
      event.pointerId === down.pointerId && over(true);
    const cancel = () => over(false);
    const key = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || !ghost) return;
      event.preventDefault();
      event.stopPropagation();
      over(false);
    };
    addEventListener("pointermove", move);
    addEventListener("pointerup", up);
    addEventListener("pointercancel", cancel);
    addEventListener("keydown", key, true);
  });
}

/** A copy of a passage goes from its place to another one. */
export function fly(from: HTMLElement, to: HTMLElement | null) {
  if (still() || !to) return;
  const [a, b] = [from.getBoundingClientRect(), to.getBoundingClientRect()];
  const words = from.querySelector(".words") ?? from;
  const copy = document.createElement("div");
  copy.className = "carried flying";
  copy.setAttribute("aria-hidden", "true");
  copy.append(words.cloneNode(true));
  copy.style.width = a.width + "px";
  copy.style.translate = `${a.left}px ${a.top}px`;
  document.body.append(copy);
  copy.animate(
    {
      translate: [`${a.left}px ${a.top}px`, `${b.left}px ${b.top}px`],
      width: [a.width + "px", b.width + "px"],
      opacity: [0.95, 1, 0.4],
    },
    { duration: 300, easing: "cubic-bezier(0.3, 0.9, 0.3, 1)" },
  ).onfinish = () => copy.remove();
}

/** Something slides from where it was, `by` pixels away. */
export const shift = (cell: HTMLElement, by: number) =>
  cell.animate(
    { translate: [`${by}px 0`, "0 0"] },
    { duration: 260, easing: "cubic-bezier(0.2, 0.8, 0.2, 1)" },
  );
