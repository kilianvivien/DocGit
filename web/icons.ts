// The icons of the page. They are drawn once, in its HTML.

/** An icon of the page. */
export function iconOf(icon: string) {
  const space = "http://www.w3.org/2000/svg";
  const image = document.createElementNS(space, "svg");
  image.setAttribute("class", "ic");
  image.setAttribute("aria-hidden", "true");
  const use = document.createElementNS(space, "use");
  use.setAttribute("href", "#i-" + icon);
  image.append(use);
  return image;
}
/** A round button that shows only an icon of the page. */
export function iconButton(icon: string, name: string, action: () => void) {
  const b = document.createElement("button");
  b.type = "button";
  b.onclick = action;
  b.className = "round";
  b.title = name;
  b.setAttribute("aria-label", name);
  b.append(iconOf(icon));
  return b;
}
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
