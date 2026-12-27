/** Movement is left out when the system asks for it, or the person does in the settings. */
export const system = matchMedia("(prefers-reduced-motion: reduce)");
const root = document.documentElement;
export const still = () => system.matches || root.hasAttribute("data-still");
export function keepStill(on: boolean) {
  root.toggleAttribute("data-still", on);
  dispatchEvent(new Event("motionchange"));
}

const glide = "cubic-bezier(0.3, 1.15, 0.4, 1)";
/** What was just put on the screen rises into its place. */
export function arrive(node: Element, delay = 0) {
  if (still()) return;
  node.animate(
    { opacity: [0, 1], translate: ["0 8px", "0 0"] },
    { duration: 240, delay, easing: "ease-out", fill: "backwards" },
  );
}

/** A ring leaves the button whose work is done. */
export function done(button: Element) {
  if (still()) return;
  const ring = "color-mix(in srgb, var(--accent)";
  button.animate(
    {
      boxShadow: [
        `0 0 0 0 ${ring} 55%, transparent)`,
        `0 0 0 12px transparent`,
      ],
      scale: ["0.96", "1"],
    },
    { duration: 520, easing: "cubic-bezier(0.2, 0.8, 0.2, 1)" },
  );
}

/**
 * The mark of the chosen button travels to the next one. The style sheet draws it in `::before`,
 * so nothing is added to the page and the mark is right without this.
 */
const groups = ".seg, .pair, .reviewNav, #categories, #outline";
const chosen = ["aria-pressed", "aria-selected", "aria-current"];
new MutationObserver((changes) => {
  if (still()) return;
  const left = new Map<Element, HTMLElement>();
  const taken = new Map<Element, HTMLElement>();
  for (const { target, attributeName, oldValue } of changes) {
    const button = target as HTMLElement;
    const on = button.getAttribute(attributeName!) === "true";
    if (on === (oldValue === "true")) continue;
    const group = button.closest(groups);
    if (group) (on ? taken : left).set(group, button);
  }
  for (const [group, to] of taken) {
    const from = left.get(group);
    if (!from) continue;
    const a = from.getBoundingClientRect();
    const b = to.getBoundingClientRect();
    if (!a.width || !b.width) continue;
    const inset = [
      a.top - b.top,
      b.right - a.right,
      b.bottom - a.bottom,
      a.left - b.left,
    ];
    to.animate(
      { inset: [inset.map((n) => n + "px").join(" "), "0px"] },
      { duration: 280, easing: glide, pseudoElement: "::before" },
    );
  }
}).observe(root, {
  subtree: true,
  attributes: true,
  attributeOldValue: true,
  attributeFilter: chosen,
});
