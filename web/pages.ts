// The document as pages. The core cuts it, and the PDF is drawn from the same places, so what is
// on screen is what will be printed.
import { call } from "./native.js";
import { add as addPicture, source, type Picture } from "./pictures.js";

export type Page = {
  paper: "a4" | "letter";
  landscape: boolean;
  /** Top, right, bottom and left, in twentieths of a point. */
  margins: number[];
  /** At the left, in the middle and at the right. */
  header: string[];
  footer: string[];
  /** One before the text at each place, if there are any. */
  headerPictures?: (Picture | null)[];
  footerPictures?: (Picture | null)[];
  /** The first page has no header and no footer. */
  cover: boolean;
  /** The font and the size of the text, in half points. Without a name, it is that of DocGit. */
  font: string;
  text: number;
};
export const usualPage: Page = {
  paper: "a4",
  landscape: false,
  margins: [1417, 1417, 1417, 1417],
  header: ["", "", ""],
  footer: ["", "", ""],
  cover: false,
  font: "",
  text: 22,
};
type Text = [number, number, number, number, number, string, number];
type Image = [
  x: number,
  y: number,
  width: number,
  height: number,
  asset: string,
  alt: string,
];
type Rect = [number, number, number, number, number];
export type Sheets = {
  width: number;
  height: number;
  pages: {
    items: (Text | Rect | Image)[];
    blocks: [string, number, number][];
  }[];
  /** Characters that no font of DocGit has. */
  missing: string;
  /** Fonts of the document that are not on this computer. */
  absent: string[];
  /** The number of each font in the items. */
  fonts: number[];
  page: Page;
  error?: string;
};
/** One request to the core, about the branch or the version on screen. */
type Ask = (request: object) => Promise<any>;

const en = {
  setup: "Page setup",
  paper: "Paper",
  a4: "A4",
  letter: "Letter",
  portrait: "Portrait",
  landscape: "Landscape",
  margins: "Margins (cm)",
  marginNames: ["Top", "Right", "Bottom", "Left"],
  header: "Header",
  footer: "Footer",
  places: ["left", "centre", "right"],
  picture: "Image",
  addPicture: "Add an image",
  removePicture: "Remove the image",
  pictureWidth: "Width of the image (cm)",
  wrongPicture: "This image cannot be read. Try a PNG or a JPEG.",
  number: "Page number",
  numberHint: "Put the page number in the footer",
  cover: "None on the first page",
  tooWide: "These margins leave no room for the text.",
  cancel: "Cancel",
  apply: "Apply",
  page: "Page",
  of: "of",
  missing: "No glyph for these characters, shown as \ufffd:",
  preview: "Preview",
  changed: {
    paper: "Paper",
    landscape: "Orientation",
    margins: "Margins",
    header: "Header",
    footer: "Footer",
    headerPictures: "Image in the header",
    footerPictures: "Image in the footer",
    cover: "First page",
    font: "Font",
    text: "Size",
  } as Record<string, string>,
  font: "Font and size of the text",
  own: "DocGit Serif",
  absent: "Not on this device, so another font takes its place:",
};
const fr: typeof en = {
  setup: "Mise en page",
  paper: "Papier",
  a4: "A4",
  letter: "Lettre US",
  portrait: "Portrait",
  landscape: "Paysage",
  margins: "Marges (cm)",
  marginNames: ["Haut", "Droite", "Bas", "Gauche"],
  header: "En-tête",
  footer: "Pied de page",
  places: ["à gauche", "au centre", "à droite"],
  picture: "Image",
  addPicture: "Ajouter une image",
  removePicture: "Retirer l’image",
  pictureWidth: "Largeur de l’image (cm)",
  wrongPicture: "Cette image ne peut pas être lue. Essayez en PNG ou en JPEG.",
  number: "Numéro de page",
  numberHint: "Mettre le numéro de page en pied de page",
  cover: "Rien sur la première page",
  tooWide: "Ces marges ne laissent pas de place au texte.",
  cancel: "Annuler",
  apply: "Appliquer",
  page: "Page",
  of: "sur",
  missing: "Caractères absents de la police, affichés \ufffd\u00a0:",
  preview: "Aperçu",
  changed: {
    paper: "Papier",
    landscape: "Orientation",
    margins: "Marges",
    header: "En-tête",
    footer: "Pied de page",
    headerPictures: "Image d’en-tête",
    footerPictures: "Image de pied de page",
    cover: "Première page",
    font: "Police",
    text: "Taille",
  },
  font: "Police et taille du texte",
  own: "DocGit Serif",
  absent: "Absente de cet appareil et remplacée par une autre police\u00a0:",
};
let copy = en;
export const setPagesLanguage = (french: boolean) => {
  copy = french ? fr : en;
};

const el = <T extends HTMLElement = HTMLElement>(id: string) =>
  document.getElementById(id) as T;
const drawing = "http://www.w3.org/2000/svg";
const colour = (n: number) => "#" + n.toString(16).padStart(6, "0");

/** The fonts of the PDF come from the core, so that every line is as long as it was measured. */
const loaded = new Map<number, Promise<unknown>>();
export function loadFonts(ask: Ask, wanted: number[]) {
  const load = async (font: number) => {
    const { bytes, error } = await ask({ do: "font", font });
    if (error) throw new Error(error);
    const face = new FontFace("DocGit " + font, bytes);
    document.fonts.add(await face.load());
  };
  return Promise.all(
    wanted.map((font) => {
      const known = loaded.get(font);
      if (known) return known;
      // The page can still be read in another font. The next one tries again.
      const next = load(font).catch(() => void loaded.delete(font));
      loaded.set(font, next);
      return next;
    }),
  );
}
/** The fonts that this page draws with. */
const fontsOn = (sheets: Sheets, pages = sheets.pages) => [
  ...new Set(
    pages.flatMap(({ items }) =>
      items.flatMap((i) => (i.length === 7 ? sheets.fonts[i[3]] : [])),
    ),
  ),
];

function sheet(sheets: Sheets, at: number) {
  const svg = document.createElementNS(drawing, "svg");
  svg.setAttribute("class", "drawn");
  svg.setAttribute("viewBox", `0 0 ${sheets.width} ${sheets.height}`);
  for (const item of sheets.pages[at].items) {
    const kind =
      item.length === 7 ? "text" : item.length === 6 ? "image" : "rect";
    const node = document.createElementNS(drawing, kind);
    const put = (name: string, value: unknown) =>
      node.setAttribute(name, String(value));
    put("x", item[0]);
    put("y", item[1]);
    if (item.length === 7) {
      const [, , size, font, color, words, width] = item;
      put("font-size", size);
      put("font-family", `"DocGit ${sheets.fonts[font]}", serif`);
      put("fill", colour(color));
      if (words.trim()) put("textLength", width);
      node.textContent = words;
    } else if (item.length === 6) {
      const [, , width, height, asset, alt] = item;
      put("width", width);
      put("height", height);
      put("preserveAspectRatio", "none");
      put("role", "img");
      put("aria-label", alt);
      void source(asset).then((url) => url && put("href", url));
    } else {
      put("width", item[2]);
      put("height", item[3]);
      put("fill", colour(item[4]));
    }
    svg.append(node);
  }
  return svg;
}

/** Pages below each other or in pairs. Only those near the window are drawn. */
export class Pages {
  #root: HTMLElement;
  #key = "";
  #turn = 0;
  #sheets?: Sheets;
  #near: IntersectionObserver;
  #open: (block: string) => void;

  constructor(root: HTMLElement, open: (block: string) => void) {
    this.#root = root;
    this.#open = open;
    this.#near = new IntersectionObserver(
      (entries) => {
        for (const { target, isIntersecting } of entries) {
          if (!isIntersecting) target.replaceChildren();
          else if (!target.firstChild)
            target.append(
              sheet(this.#sheets!, Number((target as HTMLElement).dataset.at)),
            );
        }
      },
      { root: root.parentElement, rootMargin: "800px" },
    );
    root.ondblclick = (event) => {
      const leaf = (event.target as Element).closest<HTMLElement>(".leaf");
      const block = leaf && this.#block(leaf, event.clientY);
      if (block) this.#open(block);
    };
  }

  #block(leaf: HTMLElement, clientY: number) {
    const box = leaf.getBoundingClientRect();
    const { height, pages } = this.#sheets!;
    const y = ((clientY - box.top) / box.height) * height;
    const { blocks } = pages[Number(leaf.dataset.at)];
    return (blocks.find(([, , end]) => y <= end) ?? blocks.at(-1))?.[0];
  }

  /** Show what `ask` answers, unless it is on screen already. Returns an error, or nothing. */
  async show(key: string, ask: Ask, request: object): Promise<string | void> {
    if (key === this.#key) return;
    this.#key = key;
    const turn = ++this.#turn;
    this.#root.setAttribute("aria-busy", "true");
    const sheets = (await ask(request)) as Sheets;
    if (!sheets.error) await loadFonts(ask, fontsOn(sheets));
    if (turn !== this.#turn) return;
    this.#root.removeAttribute("aria-busy");
    if (sheets.error) {
      this.close();
      return sheets.error;
    }
    this.#sheets = sheets;
    this.#near.disconnect();
    const count = sheets.pages.length;
    this.#root.style.setProperty("--leaf", `${(sheets.width * 4) / 3}px`);
    const leaves = sheets.pages.map((_, i) => {
      const leaf = document.createElement("div");
      leaf.className = "leaf";
      leaf.dataset.at = String(i);
      leaf.setAttribute("role", "group");
      leaf.setAttribute(
        "aria-label",
        `${copy.page} ${i + 1} ${copy.of} ${count}`,
      );
      leaf.style.setProperty(
        "aspect-ratio",
        `${sheets.width} / ${sheets.height}`,
      );
      return leaf;
    });
    this.#root.replaceChildren(...leaves);
    for (const text of missingText(sheets)) {
      const line = document.createElement("p");
      line.textContent = text;
      this.#root.prepend(line);
    }
    for (const leaf of leaves) this.#near.observe(leaf);
  }

  /** Leave no text behind in a view that is closed. */
  close() {
    this.#turn++;
    this.#key = "";
    this.#near.disconnect();
    this.#root.replaceChildren();
  }
}

/** What the pages cannot show as it was written. */
export const missingText = ({ missing, absent }: Sheets) => [
  ...(missing ? [`${copy.missing} ${[...missing].join(" ")}`] : []),
  ...(absent.length ? [`${copy.absent} ${absent.join(", ")}`] : []),
];

/** What changed in the setup of the pages. */
export const pageNotes = (was: Page, now: Page) =>
  `${copy.setup} · ` +
  Object.keys(copy.changed)
    .filter(
      (key) =>
        JSON.stringify(was[key as keyof Page]) !==
        JSON.stringify(now[key as keyof Page]),
    )
    .map((key) => copy.changed[key])
    .join(", ");

/** The dialog for the paper, the margins, the header and the footer, with the pages beside it. */
export function setupPages(
  page: Page,
  ask: Ask,
  submit: (page: Page) => Promise<string>,
) {
  const dialog = el<HTMLDialogElement>("pageSetup");
  const number = new Intl.NumberFormat(copy === fr ? "fr" : "en", {
    maximumFractionDigits: 2,
    useGrouping: false,
  });
  for (const [id, text] of Object.entries({
    setupTitle: copy.setup,
    paperLabel: copy.paper,
    portrait: copy.portrait,
    landscape: copy.landscape,
    marginsLabel: copy.margins,
    headerLabel: copy.header,
    footerLabel: copy.footer,
    coverLabel: copy.cover,
    addNumber: copy.number,
    setupCancel: copy.cancel,
    setupOk: copy.apply,
  }))
    el(id).textContent = text;
  el("addNumber").title = copy.numberHint;
  const paper = el<HTMLSelectElement>("paper");
  paper.replaceChildren(
    new Option(copy.a4, "a4"),
    new Option(copy.letter, "letter"),
  );
  paper.value = page.paper;
  el("setupFontLabel").textContent = copy.font;
  const font = el<HTMLSelectElement>("setupFont");
  const listed = (names: string[]) => {
    const all = [...new Set([page.font, ...names])].filter(
      (name) => name && name !== "Times New Roman",
    );
    const chosen = font.value || page.font;
    font.replaceChildren(
      new Option(copy.own, ""),
      ...all.sort().map((name) => new Option(name, name)),
    );
    font.value = chosen;
  };
  font.replaceChildren();
  listed([]);
  void ask({ do: "fonts" }).then(({ fonts }) => listed(fonts ?? []));
  const text = el<HTMLSelectElement>("setupText");
  const sizes = [...new Set([page.text, 18, 20, 21, 22, 23, 24, 26, 28])];
  text.replaceChildren(
    ...sizes
      .sort((a, b) => a - b)
      .map((n) => new Option(`${number.format(n / 2)} pt`, String(n))),
  );
  text.value = String(page.text);
  for (const [select, name] of [
    [font, copy.changed.font],
    [text, copy.changed.text],
  ] as const)
    select.setAttribute("aria-label", name);
  font.onchange = text.onchange = () => later();
  const cover = el<HTMLInputElement>("cover");
  cover.checked = page.cover;
  let landscape = page.landscape;
  const inputs = (id: string, names: string[], values: string[]) => {
    const all = names.map((name, i) => {
      const input = document.createElement("input");
      input.autocomplete = "off";
      input.value = values[i];
      input.setAttribute(
        "aria-label",
        `${el(id + "Label").textContent}, ${name}`,
      );
      input.placeholder = name;
      input.oninput = () => later();
      return input;
    });
    el(id).replaceChildren(...all);
    return all;
  };
  const margins = inputs(
    "margins",
    copy.marginNames,
    page.margins.map((n) => number.format(n / 566.93)),
  );
  for (const [i, input] of margins.entries()) {
    input.inputMode = "decimal";
    input.title = copy.marginNames[i];
  }
  const header = inputs("header", copy.places, page.header);
  const footer = inputs("footer", copy.places, page.footer);
  for (const input of [...header, ...footer]) input.maxLength = 200;
  const drawn = {
    header: [...(page.headerPictures ?? [null, null, null])],
    footer: [...(page.footerPictures ?? [null, null, null])],
  };
  /** Under each place, a button that adds a picture, or the one that is there. */
  const show = (part: "header" | "footer", focus?: number) => {
    const name = el(part + "Label").textContent;
    const all = drawn[part].map((picture, i) => {
      const cell = document.createElement("div");
      const place = `${name} (${copy.places[i]})`;
      const button = document.createElement("button");
      button.type = "button";
      button.className = "plain";
      if (!picture) {
        const picker = document.createElement("input");
        picker.type = "file";
        picker.accept = "image/*";
        picker.hidden = true;
        button.textContent = `+ ${copy.picture}`;
        button.title = copy.addPicture;
        button.setAttribute("aria-label", `${copy.addPicture}, ${place}`);
        button.onclick = () => picker.click();
        picker.onchange = async () => {
          const file = picker.files?.[0];
          if (!file) return;
          const added = await addPicture(file);
          if (typeof added === "string")
            return void (about.textContent = copy.wrongPicture);
          // A usual logo is one centimetre and a half high.
          const scale = Math.min(1, 850 / added.height, 3400 / added.width);
          drawn[part][i] = {
            ...added,
            width: Math.max(Math.round(added.width * scale), 1),
            height: Math.max(Math.round(added.height * scale), 1),
          };
          show(part, i);
          void draw();
        };
        cell.append(button, picker);
        return cell;
      }
      const image = document.createElement("img");
      image.alt = picture.alt ?? "";
      void source(picture.asset).then((url) => url && (image.src = url));
      const width = document.createElement("input");
      width.inputMode = "decimal";
      width.value = number.format(picture.width / 566.93);
      width.title = copy.pictureWidth;
      width.setAttribute("aria-label", `${copy.pictureWidth}, ${place}`);
      width.oninput = () => {
        const cm = Number(width.value.trim().replace(",", ".") || NaN);
        const wide = Math.round(cm * 566.93);
        const high = Math.round((picture.height * wide) / picture.width);
        const fits = wide > 0 && high > 0 && wide < 32000 && high < 32000;
        width.setAttribute("aria-invalid", String(!fits));
        if (!fits) return;
        drawn[part][i] = { ...picture, width: wide, height: high };
        later();
      };
      button.textContent = "×";
      button.title = copy.removePicture;
      button.setAttribute("aria-label", `${copy.removePicture}, ${place}`);
      button.onclick = () => {
        drawn[part][i] = null;
        show(part, i);
        void draw();
      };
      cell.append(image, width, button);
      return cell;
    });
    el(part + "Pictures").replaceChildren(...all);
    if (focus !== undefined) all[focus].querySelector("button")!.focus();
  };

  const wanted = (): Page | undefined => {
    const lengths = margins.map((input, i) => {
      // A margin that nobody touched keeps its exact length.
      if (input.value === number.format(page.margins[i] / 566.93))
        return page.margins[i];
      const cm = Number(input.value.trim().replace(",", ".") || NaN);
      return Math.round(cm * 566.93);
    });
    if (!lengths.every((n) => n >= 0 && n < 20000)) return;
    const texts = (all: HTMLInputElement[]) => all.map((i) => i.value.trim());
    return {
      paper: paper.value as Page["paper"],
      landscape,
      margins: lengths,
      header: texts(header),
      footer: texts(footer),
      ...(drawn.header.some(Boolean) && { headerPictures: drawn.header }),
      ...(drawn.footer.some(Boolean) && { footerPictures: drawn.footer }),
      cover: cover.checked,
      font: font.value,
      text: Number(text.value),
    };
  };
  const ok = el<HTMLButtonElement>("setupOk");
  const about = el("setupFeedback");
  const preview = el("setupPreview");
  preview.setAttribute("aria-label", copy.preview);
  show("header");
  show("footer");
  let turn = 0;
  const draw = async () => {
    el("portrait").setAttribute("aria-pressed", String(!landscape));
    el("landscape").setAttribute("aria-pressed", String(landscape));
    const next = wanted();
    const own = ++turn;
    const sheets = next && ((await ask({ do: "pages", page: next })) as Sheets);
    if (sheets && !sheets.error)
      await loadFonts(ask, fontsOn(sheets, sheets.pages.slice(0, 1)));
    if (own !== turn || !dialog.open) return;
    const wrong = !sheets || !!sheets.error;
    about.textContent = wrong ? copy.tooWide : "";
    ok.disabled = wrong;
    if (wrong) return;
    // The first page may have no header, so the second one is there too.
    const shown = sheets.pages.slice(0, 2).map((_, i) => sheet(sheets, i));
    preview.replaceChildren(...shown);
  };
  let soon: number | undefined;
  const later = () => {
    clearTimeout(soon);
    soon = setTimeout(draw, 200);
  };
  paper.onchange = cover.onchange = () => void draw();
  for (const id of ["portrait", "landscape"])
    el(id).onclick = () => {
      if (landscape === (id === "landscape")) return;
      landscape = !landscape;
      void draw();
    };
  let last = footer[1];
  for (const input of footer) input.onfocus = () => (last = input);
  el("addNumber").onclick = () => {
    const space = last.value && !last.value.endsWith(" ") ? " " : "";
    last.value += space + "{page} / {pages}";
    last.focus();
    void draw();
  };
  el("setupCancel").onclick = () => dialog.close();
  dialog.onclose = () => preview.replaceChildren();
  dialog.querySelector("form")!.onsubmit = async (event) => {
    event.preventDefault();
    const next = wanted();
    if (!next || ok.disabled) return;
    ok.disabled = true;
    const error = await submit(next);
    ok.disabled = false;
    if (error) about.textContent = error;
    else dialog.close();
  };
  ok.disabled = false;
  about.textContent = "";
  dialog.showModal();
  void draw();
}

/** Printing cannot reuse the on-screen view: it only draws nearby pages. */
export async function printPages(ask: Ask, request: object) {
  const sheets = (await ask(request)) as Sheets;
  if (sheets.error) return sheets.error;
  await loadFonts(ask, fontsOn(sheets));
  const pictures = new Set(
    sheets.pages.flatMap((p) =>
      p.items.flatMap((item) => (item.length === 6 ? [item[4]] : [])),
    ),
  );
  for (const asset of pictures) {
    const url = await source(asset);
    if (!url) return "exportFailed";
    const image = new Image();
    image.src = url;
    try {
      await image.decode();
    } catch {
      return "exportFailed";
    }
  }
  const pages = document.createElement("section");
  pages.id = "printPages";
  pages.style.page =
    sheets.page.paper + (sheets.page.landscape ? "Wide" : "Tall");
  for (let i = 0; i < sheets.pages.length; i++) pages.append(sheet(sheets, i));
  document.body.append(pages);
  try {
    await document.fonts.ready;
    await new Promise((resolve) => requestAnimationFrame(resolve));
    if (window.docgitHost?.platform === "mac") {
      const reply = await call("printPages", {
        paper: sheets.page.paper,
        landscape: sheets.page.landscape,
      });
      if (reply.error) return reply.error;
    } else window.print();
  } finally {
    pages.remove();
  }
}

/** Pair by page number. Coordinates stay in points even when the paper changes. */
export async function comparePages(
  ask: Ask,
  sides: object[],
  labels: string[],
  layoutOnly: boolean,
) {
  const pair: Sheets[] = await Promise.all(
    sides.map((side) => ask({ do: "pages", ...side })),
  );
  for (const s of pair) if (s.error) return s.error;
  await loadFonts(ask, [...new Set(pair.flatMap((s) => fontsOn(s)))]);
  const french = copy === fr;
  const dialog = document.createElement("dialog");
  dialog.id = "pageComparison";
  dialog.setAttribute(
    "aria-label",
    french ? "Comparer les pages" : "Compare pages",
  );
  const close = document.createElement("button");
  close.textContent = french ? "Fermer" : "Close";
  close.className = "plain";
  close.onclick = () => dialog.close();
  const title = document.createElement("h2");
  title.textContent = french ? "Comparer les pages" : "Compare pages";
  const mode = document.createElement("button");
  mode.textContent = french ? "Superposer" : "Overlay";
  mode.className = "plain";
  mode.setAttribute("aria-pressed", "false");
  const slider = document.createElement("input");
  slider.type = "range";
  slider.hidden = true;
  slider.setAttribute(
    "aria-label",
    french ? "Opacité de la deuxième version" : "Second version opacity",
  );
  const caption = document.createElement("p");
  caption.textContent = labels.join(" → ");
  const info = document.createElement("small");
  info.textContent = [
    layoutOnly
      ? french
        ? "Mise en page uniquement. Texte du corps inchangé."
        : "Layout only. Body text unchanged."
      : french
        ? "Les zones colorées indiquent les différences visuelles."
        : "Shading marks visual differences.",
    ...new Set(pair.flatMap(missingText)),
  ].join(" ");
  const rail = document.createElement("div");
  rail.className = "thumbnails";
  const stage = document.createElement("div");
  stage.className = "proof";
  const status = document.createElement("output");
  const head = document.createElement("header");
  head.append(title, slider, mode, close);
  const about = document.createElement("div");
  about.className = "about";
  about.append(caption, status, info);
  dialog.append(head, about, rail, stage);
  const w = Math.max(...pair.map((s) => s.width)),
    h = Math.max(...pair.map((s) => s.height));
  const count = Math.max(...pair.map((s) => s.pages.length));
  function draw(at: number, root: HTMLElement) {
    const keys = pair.map(
      (s) =>
        s.pages[at]?.items.map((item) =>
          JSON.stringify(
            item.length === 7 ? [...item, s.fonts[item[3]]] : item,
          ),
        ) ?? [],
    );
    const sets = keys.map((items) => new Set(items));
    root.replaceChildren(
      ...pair.map((s, i) => {
        const frame = document.createElement("div");
        frame.style.aspectRatio = w + " / " + h;
        if (!s.pages[at]) {
          frame.textContent = "—";
          return frame;
        }
        const svg = sheet(s, at);
        svg.style.width = (100 * s.width) / w + "%";
        const marks = document.createElementNS(drawing, "g");
        s.pages[at].items.forEach((item, j) => {
          if (sets[1 - i].has(keys[i][j])) return;
          const text = item.length === 7;
          const rect = document.createElementNS(drawing, "rect");
          rect.setAttribute("x", String(item[0]));
          rect.setAttribute("y", String(item[1] - (text ? item[2] : 0)));
          rect.setAttribute("width", String(text ? item[6] : item[2]));
          rect.setAttribute("height", String(text ? item[2] * 1.25 : item[3]));
          marks.append(rect);
        });
        marks.setAttribute("fill", i ? "#0089ff" : "#ff8b00");
        marks.setAttribute("opacity", "0.23");
        svg.append(marks);
        frame.append(svg);
        return frame;
      }),
    );
  }
  const near = new IntersectionObserver(
    (entries) => {
      for (const { target, isIntersecting } of entries) {
        const node = target as HTMLElement;
        if (isIntersecting) draw(Number(node.dataset.index), node);
        else node.replaceChildren();
      }
    },
    { root: rail },
  );
  function select(at: number) {
    rail.querySelector("[aria-current]")?.removeAttribute("aria-current");
    rail.children[at].setAttribute("aria-current", "page");
    status.textContent =
      copy.page + " " + (at + 1) + " " + copy.of + " " + count;
    draw(at, stage);
    stage.scrollTop = 0;
  }
  for (let at = 0; at < count; at++) {
    const button = document.createElement("button");
    button.setAttribute("aria-label", copy.page + " " + (at + 1));
    button.dataset.index = String(at);
    button.onclick = () => select(at);
    rail.append(button);
    near.observe(button);
  }
  mode.onclick = () => {
    const overlay = stage.classList.toggle("overlay");
    slider.hidden = !overlay;
    mode.setAttribute("aria-pressed", String(overlay));
  };
  slider.oninput = () =>
    stage.style.setProperty("--opacity", String(slider.valueAsNumber / 100));
  dialog.onclose = () => {
    near.disconnect();
    dialog.remove();
  };
  document.body.append(dialog);
  select(0);
  dialog.showModal();
}
