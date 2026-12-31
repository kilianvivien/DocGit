// The paper of a document, and what is said about it beside the text.
import type { Sheets } from "./pages.js";
import type { Picture } from "./pictures.js";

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
const en = {
  setup: "Page setup",
  missing: "No glyph for these characters, shown as \ufffd:",
  absent: "Not on this device, so another font takes its place:",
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
};
const fr: typeof en = {
  setup: "Mise en page",
  missing: "Caractères absents de la police, affichés \ufffd\u00a0:",
  absent: "Absente de cet appareil et remplacée par une autre police\u00a0:",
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
};
let copy = en;
export const setPagesLanguage = (french: boolean) => {
  copy = french ? fr : en;
};
export const frenchPages = () => copy === fr;
export const changedWords = () => copy.changed;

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
