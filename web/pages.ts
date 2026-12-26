// The document as pages. The core cuts it, and the PDF is drawn from the same places, so what is
// on screen is what will be printed.

export type Page = {
  paper: "a4" | "letter";
  landscape: boolean;
  /** Top, right, bottom and left, in twentieths of a point. */
  margins: number[];
  /** At the left, in the middle and at the right. */
  header: string[];
  footer: string[];
  /** The first page has no header and no footer. */
  cover: boolean;
};
export const usualPage: Page = {
  paper: "a4",
  landscape: false,
  margins: [1417, 1417, 1417, 1417],
  header: ["", "", ""],
  footer: ["", "", ""],
  cover: false,
};
type Text = [number, number, number, number, number, string, number];
type Rect = [number, number, number, number, number];
export type Sheets = {
  width: number;
  height: number;
  pages: { items: (Text | Rect)[]; blocks: [string, number, number][] }[];
  /** Characters that no font of DocGit has. */
  missing: string;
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
    cover: "First page",
  } as Record<string, string>,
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
    cover: "Première page",
  },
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
let fonts: Promise<unknown> | undefined;
export function loadFonts(ask: Ask) {
  fonts ??= Promise.all(
    [0, 1, 2, 3].map(async (font) => {
      const { bytes, error } = await ask({ do: "font", font });
      if (error) throw new Error(error);
      const face = new FontFace("DocGit " + font, bytes);
      document.fonts.add(await face.load());
    }),
  ).catch(() => {
    // The page can still be read in another font. The next one tries again.
    fonts = undefined;
  });
  return fonts;
}

function sheet(sheets: Sheets, at: number) {
  const svg = document.createElementNS(drawing, "svg");
  svg.setAttribute("viewBox", `0 0 ${sheets.width} ${sheets.height}`);
  for (const item of sheets.pages[at].items) {
    const text = item.length === 7;
    const node = document.createElementNS(drawing, text ? "text" : "rect");
    const put = (name: string, value: unknown) =>
      node.setAttribute(name, String(value));
    put("x", item[0]);
    put("y", item[1]);
    if (item.length === 7) {
      const [, , size, font, color, words, width] = item;
      put("font-size", size);
      put("font-family", `"DocGit ${font}", serif`);
      put("fill", colour(color));
      if (words.trim()) put("textLength", width);
      node.textContent = words;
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
    const [sheets] = await Promise.all([
      ask(request) as Promise<Sheets>,
      loadFonts(ask),
    ]);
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
    if (sheets.missing) {
      const line = document.createElement("p");
      line.textContent = missingText(sheets.missing);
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

export const missingText = (characters: string) =>
  `${copy.missing} ${[...characters].join(" ")}`;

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
      cover: cover.checked,
    };
  };
  const ok = el<HTMLButtonElement>("setupOk");
  const about = el("setupFeedback");
  const preview = el("setupPreview");
  preview.setAttribute("aria-label", copy.preview);
  let turn = 0;
  const draw = async () => {
    el("portrait").setAttribute("aria-pressed", String(!landscape));
    el("landscape").setAttribute("aria-pressed", String(landscape));
    const next = wanted();
    const own = ++turn;
    const sheets = next && ((await ask({ do: "pages", page: next })) as Sheets);
    await loadFonts(ask);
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
