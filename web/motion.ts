/** Movement is left out when the system asks for it, or the person does in the settings. */
export const system = matchMedia("(prefers-reduced-motion: reduce)");
const root = document.documentElement;
export const still = () => system.matches || root.hasAttribute("data-still");
export function keepStill(on: boolean) {
  root.toggleAttribute("data-still", on);
  dispatchEvent(new Event("motionchange"));
}
