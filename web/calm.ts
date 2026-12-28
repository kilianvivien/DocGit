/**
 * The page alone, for writing. Its few tools come with the mouse or with a selection, and leave as
 * soon as somebody types. Everything else stays where it was, behind the page.
 */
const root = document.getElementById("window")!;
const REST = 2600;
let timer = 0;
let last = [0, 0];
let on = false;

/** Something here is being used: a tool, a menu, or words that were just selected. */
function used() {
  const chosen = getSelection();
  const text = document.querySelector("#writing .text");
  return (
    !!document.querySelector(
      "#format:hover, #focusTools:hover, #format :focus, #focusTools :focus-visible, #format details[open], dialog[open]",
    ) ||
    (!!chosen && !chosen.isCollapsed && !!text?.contains(chosen.anchorNode))
  );
}
function hush() {
  clearTimeout(timer);
  root.toggleAttribute("data-quiet", on);
}
function show() {
  root.removeAttribute("data-quiet");
  clearTimeout(timer);
  const rest = () => (used() ? (timer = window.setTimeout(rest, 700)) : hush());
  timer = window.setTimeout(rest, REST);
}
document.addEventListener("pointermove", (event) => {
  if (!on) return;
  // The page moves under a mouse that lies still.
  const [x, y] = last;
  last = [event.clientX, event.clientY];
  if (Math.hypot(event.clientX - x, event.clientY - y) > 3) show();
});
document.addEventListener("pointerdown", () => on && show());
document.addEventListener("focusin", () => {
  if (on && document.querySelector("#format :focus, #focusTools :focus"))
    show();
});
document.addEventListener("selectionchange", () => {
  if (on && !getSelection()?.isCollapsed && used()) show();
});
document.addEventListener("beforeinput", (event) => {
  if (on && (event.target as Element).closest?.("#writing")) hush();
});

export function calm(next: boolean) {
  on = next;
  if (on) show();
  else hush();
}
