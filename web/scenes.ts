/**
 * The moving pictures of the tutorial. A scene is a drawing of 640 by 330, and each part says when
 * it comes, in seconds. The last frame says everything, so it also stands alone without motion.
 */
import { still } from "./motion.js";

type Say = (en: string, fr: string) => string;
type Scene = (t: Say) => string;

const say = (moves: string) => (moves ? ` data-a="${moves}"` : "");
const text = (x: number, y: number, words: string, kind = "", moves = "") =>
  `<text x="${x}" y="${y}" class="${kind}"${say(moves)}>${words}</text>`;
const line = (x: number, y: number, w: number, kind = "", moves = "") =>
  `<path class="ln ${kind}" d="M${x} ${y}h${w}"${say(moves)}/>`;
const lines = (x: number, y: number, widths: number[], kind = "", moves = "") =>
  widths.map((w, i) => line(x, y + i * 16, w, kind, moves)).join("");
const box = (
  [x, y, w, h]: number[],
  radius: number,
  kind: string,
  moves = "",
) =>
  `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${radius}" class="${kind}"${say(moves)}/>`;
const track = (d: string, kind = "", moves = "") =>
  `<path class="tr ${kind}" pathLength="1" d="${d}"${say(moves)}/>`;
const stop = (x: number, y: number, kind = "", moves = "") =>
  `<circle class="stop ${kind}" cx="${x}" cy="${y}" r="7"${say(moves)}/>`;
const group = (moves: string, ...inside: string[]) =>
  `<g${say(moves)}>${inside.join("")}</g>`;
const button = (x: number, y: number, w: number, words: string, moves = "") =>
  group(
    moves,
    box([x, y, w, 32], 16, "prime"),
    text(x + w / 2, y + 21, words, "mid on"),
  );
const chip = (
  x: number,
  y: number,
  w: number,
  words: string,
  kind = "",
  moves = "",
) =>
  group(
    moves,
    box([x, y, w, 24], 12, "chip " + kind),
    text(x + w / 2, y + 16.5, words, "mid small " + kind),
  );
const file = (
  x: number,
  y: number,
  letter: string,
  name: string,
  kind = "",
  moves = "",
) =>
  group(
    moves,
    box([x, y, 92, 112], 9, "sheet"),
    box([x + 12, y + 12, 24, 24], 6, "tile " + kind),
    text(x + 24, y + 29, letter, "mid on"),
    lines(x + 12, y + 52, [66, 54, 62], "soft"),
    text(x + 46, y + 132, name, "mid small"),
  );
const pointer = (moves: string) =>
  `<path class="pointer" d="M0 0l16 9.700-7.100 1.500L5.100 18z"${say(moves)}/>`;
const tick = (x: number, y: number, moves = "") =>
  group(
    moves,
    `<circle class="good" cx="${x}" cy="${y}" r="11"/>`,
    `<path class="tk" d="M${x - 5} ${y}l3.500 3.500 6.500-7"/>`,
  );

const write: Scene = (t) =>
  box([120, 64, 400, 236], 12, "sheet") +
  group(
    "in 0.1",
    box([190, 18, 260, 32], 16, "glass"),
    text(206, 39, t("Heading 1", "Titre 1"), "", "out 1.9"),
    text(206, 39, t("Text", "Texte"), "", "in 2"),
    text(330, 39, "B", "bold"),
    text(362, 39, "I", "italic"),
    text(392, 39, "U", "under"),
  ) +
  text(
    152,
    112,
    t("Ferry agreement", "Accord sur les ferries"),
    "h",
    "type 0.5 1.2",
  ) +
  text(
    152,
    152,
    t("Payment is due within 30 days.", "Le paiement est dû sous 30 jours."),
    "serif",
    "type 2.2 1.6",
  ) +
  lines(152, 184, [330, 300, 318, 180], "soft", "in 4") +
  chip(368, 262, 132, t("Saved", "Enregistré"), "good", "pop 4.6");

const commit: Scene = (t) =>
  box([60, 26, 330, 150], 12, "sheet") +
  text(88, 66, t("Ferry agreement", "Accord sur les ferries"), "h") +
  text(88, 104, t("Payment within", "Paiement sous"), "serif") +
  text(213, 104, "30", "serif", "out 2.8") +
  text(213, 104, "45", "serif blue", "in 3") +
  text(238, 104, t("days", "jours"), "serif") +
  lines(88, 130, [260, 190], "soft") +
  button(440, 60, 130, t("Commit", "Valider"), "tap 1.3; tap 4.1") +
  track("M70 250H570", "gray", "draw 1.5 3") +
  stop(180, 250, "gray", "pop 1.7") +
  text(180, 282, t("First draft", "Premier jet"), "mid small", "in 1.9") +
  stop(420, 250, "blue", "pop 4.5") +
  text(
    420,
    282,
    t("Longer deadline", "Délai allongé"),
    "mid small blue",
    "in 4.7",
  ) +
  pointer("at 590 200; in 0.3; move 0.5 512 82; out 5");

const branch: Scene = (t) =>
  track("M60 230H580", "gray", "draw 0.2 1") +
  stop(140, 230, "gray", "pop 0.8") +
  text(140, 262, "main", "mid small", "in 0.9") +
  track("M160 230C215 230 205 130 260 130H560", "blue", "draw 1.4 1.2") +
  stop(330, 130, "blue", "pop 2.3") +
  text(330, 162, t("Council", "Conseil"), "mid small blue", "in 2.4") +
  group(
    "in 2.7",
    box([400, 34, 180, 70], 10, "sheet"),
    text(418, 62, t("Payment within", "Paiement sous"), "serif s"),
    text(418, 86, t("45 days", "45 jours"), "serif s blue", "type 3.1 0.7"),
  ) +
  stop(490, 130, "blue", "pop 4") +
  group(
    "in 0.9",
    box([400, 248, 180, 62], 10, "sheet"),
    text(418, 274, t("Payment within", "Paiement sous"), "serif s"),
    text(418, 297, t("30 days", "30 jours"), "serif s"),
  ) +
  chip(196, 270, 150, t("Unchanged", "Inchangée"), "", "pop 4.6");

const receive: Scene = (t) =>
  box([270, 24, 310, 270], 12, "sheet") +
  text(298, 68, t("Ferry agreement", "Accord sur les ferries"), "h") +
  text(298, 110, t("Payment within", "Paiement sous"), "serif") +
  text(298, 136, "30", "serif", "dim 3.1") +
  line(296, 131, 22, "strike", "wipe 3.1") +
  text(326, 136, "45", "serif blue", "in 3.4") +
  text(350, 136, t("days", "jours"), "serif") +
  lines(298, 166, [250, 226, 240, 150], "soft") +
  file(
    70,
    80,
    "W",
    t("Council.docx", "Conseil.docx"),
    "blue",
    "at -170 40; in 0.2; move 0.3 0 0; move 1.9 120 -10; out 2.5",
  ) +
  group(
    "in 3.9",
    chip(424, 252, 136, t("2 changes", "2 modifications"), "blue"),
  ) +
  track("M60 262H230", "gray", "draw 0.3") +
  track("M90 262C116 262 112 230 138 230H210", "blue", "draw 2.7") +
  stop(174, 230, "blue", "pop 3.3") +
  stop(76, 262, "gray", "pop 0.7");

const column = (
  x: number,
  name: string,
  number: string,
  kind: string,
  at: number,
  t: Say,
) =>
  group(
    `in ${at}`,
    box([x, 40, 164, 230], 12, "sheet"),
    box([x + 14, 54, 22, 22], 6, "tile " + kind),
    text(x + 25, 70, name[0], "mid on small"),
    text(x + 44, 70, name, "bold small"),
    text(x + 16, 112, t("Payment within", "Paiement sous"), "serif s"),
  ) +
  box([x + 12, 122, 34, 26], 5, "mark " + kind, `wipe ${at + 1.8}`) +
  text(x + 16, 142, number, "serif", `in ${at + 0.2}`) +
  text(x + 52, 142, t("days", "jours"), "serif s", `in ${at + 0.2}`) +
  lines(x + 16, 174, [130, 112, 124, 78], "soft", `in ${at + 0.2}`);

const compare: Scene = (t) =>
  column(56, "main", "30", "gray", 0.2, t) +
  column(238, t("Council", "Conseil"), "45", "blue", 0.6, t) +
  column(420, "Transport", "60", "orange", 1, t) +
  text(
    320,
    306,
    t(
      "One row for each paragraph or article",
      "Une ligne par paragraphe ou par article",
    ),
    "mid small",
    "in 3.4",
  );

const settle: Scene = (t) =>
  group(
    "",
    box([56, 40, 210, 210], 12, "sheet"),
    text(78, 72, t("Council", "Conseil"), "bold small blue"),
    text(78, 112, t("Payment within", "Paiement sous"), "serif s"),
    box([74, 122, 92, 26], 5, "mark blue"),
    text(78, 141, t("45 days", "45 jours"), "serif"),
    lines(78, 176, [160, 140, 90], "soft"),
  ) +
  group(
    "",
    box([374, 40, 210, 210], 12, "sheet strong"),
    text(396, 72, t("Final text", "Texte final"), "bold small"),
    text(396, 112, t("Payment within", "Paiement sous"), "serif s"),
    text(396, 141, t("30 days", "30 jours"), "serif", "out 1.7"),
    text(396, 141, t("45 days", "45 jours"), "serif blue", "in 2.7"),
    lines(396, 176, [160, 140, 90], "soft"),
  ) +
  text(
    78,
    141,
    t("45 days", "45 jours"),
    "serif blue ghost",
    "in 1.5; move 1.7 318 0; out 2.6",
  ) +
  track("M280 136H354M344 127l10 9-10 9", "blue", "draw 1.4") +
  tick(562, 66, "pop 3.1") +
  button(
    396,
    272,
    166,
    t("Commit final text", "Valider le texte final"),
    "in 3.4; tap 4.4",
  ) +
  pointer("at 300 300; in 0.4; move 0.6 226 140; move 3.5 520 292; out 5.2");

const comment: Scene = (t) =>
  box([50, 30, 320, 260], 12, "sheet") +
  text(78, 74, t("Ferry agreement", "Accord sur les ferries"), "h") +
  text(78, 116, t("Payment within", "Paiement sous"), "serif") +
  box([74, 126, 86, 26], 5, "mark blue", "wipe 0.6") +
  text(78, 145, t("30 days", "30 jours"), "serif", "out 4.3") +
  text(78, 145, t("45 days", "45 jours"), "serif", "in 4.6") +
  lines(78, 178, [260, 232, 250, 160], "soft") +
  group(
    "in 1.4",
    box([396, 60, 200, 96], 14, "sheet"),
    `<circle class="tile orange" cx="418" cy="84" r="10"/>`,
    text(418, 88.5, "A", "mid on small"),
    text(436, 88.5, "Ana", "bold small"),
    text(
      414,
      116,
      t("Can we allow more", "Peut-on laisser plus"),
      "small",
      "type 1.8 0.8",
    ),
    text(414, 134, t("time to pay?", "de temps ?"), "small", "type 2.6 0.5"),
  ) +
  group(
    "in 3",
    box([396, 170, 200, 92], 14, "sheet"),
    text(414, 198, t("30 days", "30 jours"), "small gone"),
    text(478, 198, "→", "small"),
    text(500, 198, t("45 days", "45 jours"), "small blue"),
    button(414, 214, 92, t("Accept", "Accepter"), "tap 4"),
  ) +
  pointer("at 590 300; in 3.1; move 3.2 480 236; out 4.8");

const decide: Scene = (t) =>
  box([44, 34, 270, 262], 12, "sheet") +
  text(68, 68, t("Article 4 · Deadline", "Article 4 · Délai"), "bold") +
  [
    [t("Council", "Conseil"), "45", "blue"],
    ["Transport", "60", "orange"],
    ["main", "30", "gray"],
  ]
    .map(([name, days, kind], i) =>
      group(
        `in ${0.3 + i * 0.4}`,
        box([60, 86 + i * 46, 238, 38], 10, "card"),
        `<circle class="tile ${kind}" cx="80" cy="${105 + i * 46}" r="6"/>`,
        text(96, 110 + i * 46, name, "small"),
        text(282, 110 + i * 46, `${days} ${t("days", "jours")}`, "small end"),
      ),
    )
    .join("") +
  box([60, 86, 238, 38], 10, "ring", "in 2") +
  chip(60, 244, 104, t("To settle", "À régler"), "", "out 2.6") +
  chip(60, 244, 104, t("Agreed", "Accord"), "good", "pop 2.8") +
  group(
    "in 3.4",
    box([350, 60, 246, 166], 10, "screen"),
    text(473, 108, "Article 4", "mid small on"),
    text(473, 142, t("Payment within", "Paiement sous"), "mid serif on"),
    text(473, 172, t("45 days", "45 jours"), "mid serif on big"),
    `<path class="ln" d="M473 226v30M430 262h86"/>`,
  ) +
  text(473, 292, t("Room screen", "Écran de la salle"), "mid small", "in 3.8");

const share: Scene = (t) =>
  group(
    "in 0.1",
    box([240, 90, 160, 150], 14, "sheet strong"),
    text(320, 126, t("Your project", "Votre projet"), "mid bold"),
    `<path class="tr gray" d="M268 168H372"/><path class="tr blue" d="M286 168C300 168 298 200 312 200H356"/>`,
    stop(280, 168, "gray"),
    stop(334, 200, "blue"),
  ) +
  track("M232 130H164", "blue", "draw 0.9") +
  track("M408 130H476", "blue", "draw 1.5") +
  file(60, 40, "W", t("clean copy", "copie propre"), "blue", "in 1.2") +
  file(488, 40, "P", t("comparison", "tableau"), "orange", "in 1.8") +
  track("M320 248V276", "blue", "draw 2.4") +
  chip(
    226,
    284,
    188,
    t("Check what is left out", "Vérifiez ce qui est omis"),
    "good",
    "pop 2.8",
  );

const history: Scene = (t) =>
  track("M60 250H580", "gray", "draw 0.1 0.9") +
  [
    [120, t("First draft", "Premier jet")],
    [270, t("Sent", "Envoyé")],
    [420, t("Shorter", "Raccourci")],
  ]
    .map(
      ([x, name], i) =>
        stop(Number(x), 250, "gray", `pop ${0.5 + i * 0.25}`) +
        text(Number(x), 282, String(name), "mid small", `in ${0.6 + i * 0.25}`),
    )
    .join("") +
  `<circle class="halo" cx="270" cy="250" r="15" data-a="pop 2.2"/>` +
  group(
    "in 2.5",
    box([170, 40, 200, 150], 12, "sheet"),
    text(190, 72, t("Payment within", "Paiement sous"), "serif s"),
    text(190, 96, t("30 days", "30 jours"), "serif"),
    lines(190, 124, [156, 130, 90], "soft"),
  ) +
  button(410, 98, 130, t("Restore", "Restaurer"), "in 3; tap 4") +
  stop(540, 250, "blue", "pop 4.4") +
  text(540, 282, t("Restored", "Restauré"), "mid small blue", "in 4.6") +
  pointer("at 420 330; in 1.2; move 1.3 274 254; move 3.1 490 118; out 4.8");

const context: Scene = (t) =>
  file(
    50,
    54,
    "W",
    t("rules", "règles"),
    "blue",
    "in 0.2; move 1.6 150 10; out 2.2",
  ) +
  file(
    90,
    100,
    "P",
    t("report", "rapport"),
    "orange",
    "in 0.6; move 1.8 110 -30; out 2.4",
  ) +
  text(
    130,
    270,
    t("Beside the text, never in it", "À côté du texte, jamais dedans"),
    "mid small",
    "in 4.4",
  ) +
  group(
    "in 1.3",
    box([260, 34, 330, 262], 14, "sheet strong"),
    text(284, 68, t("Project context", "Contexte du projet"), "bold"),
  ) +
  [0, 1]
    .map((i) =>
      group(
        `in ${2.3 + i * 0.3}`,
        box([280, 86 + i * 64, 290, 54], 10, "card"),
        box([292, 100 + i * 64, 26, 26], 6, "tile " + (i ? "orange" : "blue")),
        text(305, 118 + i * 64, i ? "P" : "W", "mid on small"),
        text(
          330,
          108 + i * 64,
          i
            ? t("Impact report", "Rapport d’impact")
            : t("Drafting rules", "Règles de rédaction"),
          "small",
        ),
        line(330, 124 + i * 64, i ? 200 : 170, "soft"),
      ),
    )
    .join("") +
  group(
    "in 3.3",
    box([280, 226, 290, 34], 17, "field"),
    `<circle class="ring" cx="298" cy="242" r="5"/><path class="ln" d="M302 246l4 4"/>`,
    text(316, 247.5, t("deadline", "délai"), "small", "type 3.6 0.6"),
  ) +
  box([326, 118, 74, 12], 4, "mark blue", "wipe 4.3") +
  text(550, 280, t("2 passages", "2 passages"), "small end blue", "in 4.5");

export const scenes: Record<string, Scene> = {
  write,
  commit,
  branch,
  receive,
  compare,
  settle,
  comment,
  decide,
  share,
  history,
  context,
};

const glide = "cubic-bezier(0.22, 0.8, 0.2, 1)";
const spring = "cubic-bezier(0.3, 1.6, 0.5, 1)";
type Step = [from: number, to: number, value: string, easing: string];
type Lane = { start: string; steps: Step[] };

/** What each word of a script does to one part. */
function lanesOf(script: string) {
  const lanes = new Map<string, Lane>();
  const go = (
    property: string,
    start: string,
    from: number,
    length: number,
    value: string,
    easing = "ease-out",
  ) => {
    const lane = lanes.get(property) ?? { start, steps: [] };
    lane.steps.push([from, from + length, value, easing]);
    lanes.set(property, lane);
  };
  let place = "";
  for (const part of script.split(";")) {
    const [verb, ...rest] = part.trim().split(" ");
    const [at = 0, a = 0, b = 0] = rest.map(Number);
    if (verb === "at") place = `${at}px ${a}px`;
    else if (verb === "in") {
      go("opacity", "0", at, 0.35, "1");
      if (!script.includes("move"))
        go("translate", "0px 8px", at, 0.5, "0px 0px", glide);
    } else if (verb === "out") go("opacity", "1", at, 0.3, "0");
    else if (verb === "dim") go("opacity", "1", at, 0.3, "0.45");
    else if (verb === "pop") {
      go("opacity", "0", at, 0.15, "1");
      go("scale", "0.3", at, 0.45, "1", spring);
    } else if (verb === "tap") {
      go("scale", "1", at, 0.1, "0.92");
      go("scale", "1", at + 0.1, 0.3, "1", spring);
    } else if (verb === "draw")
      go("strokeDashoffset", "1", at, a || 0.8, "0", glide);
    else if (verb === "wipe") go("scale", "0 1", at, 0.45, "1 1", glide);
    else if (verb === "type")
      go(
        "clipPath",
        "inset(-20% 100% -30% 0)",
        at,
        a,
        "inset(-20% -2% -30% 0)",
        "linear",
      );
    else if (verb === "move")
      go("translate", place || "0px 0px", at, 0.75, `${a}px ${b}px`, glide);
  }
  return lanes;
}

/** Plays once, and stays on its last frame. */
export class Stage {
  readonly root = document.createElement("div");
  #moves: Animation[] = [];

  show(name: string, french: boolean) {
    this.stop();
    const words: Say = (en, fr) => (french ? fr : en);
    this.root.className = "stage scene";
    this.root.innerHTML = `<svg viewBox="0 0 640 330" aria-hidden="true">${scenes[name](words)}</svg>`;
    this.root.dataset.scene = name;
    const parts = [...this.root.querySelectorAll<SVGElement>("[data-a]")].map(
      (node) => ({ node, lanes: lanesOf(node.dataset.a!) }),
    );
    const end =
      Math.max(
        ...parts.flatMap(({ lanes }) =>
          [...lanes.values()].flatMap(({ steps }) => steps.map((s) => s[1])),
        ),
      ) + 0.1;
    for (const { node, lanes } of parts)
      for (const [property, { start, steps }] of lanes) {
        const frames: Keyframe[] = [{ offset: 0, [property]: start }];
        let value = start;
        for (const [from, to, next, easing] of steps) {
          frames.push({ offset: from / end, [property]: value, easing });
          frames.push({ offset: to / end, [property]: next });
          value = next;
        }
        frames.push({ offset: 1, [property]: value });
        this.#moves.push(
          node.animate(frames, { duration: end * 1000, fill: "both" }),
        );
      }
    if (still()) this.finish();
  }
  replay() {
    if (still()) return this.finish();
    for (const move of this.#moves) {
      move.currentTime = 0;
      move.play();
    }
  }
  finish() {
    for (const move of this.#moves) move.finish();
  }
  stop() {
    for (const move of this.#moves) move.cancel();
    this.#moves = [];
  }
}
