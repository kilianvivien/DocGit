/**
 * The introduction, as a short clip: a clause is written, two parties send their versions, the
 * three wordings stand side by side, and one is agreed. It is drawn from the time alone, so it can
 * stop anywhere, start again from any chapter and show its best frame to people who want no motion.
 */
import { still, system } from "./motion.js";

const texts = {
  en: {
    name: "Introduction",
    chapters: [
      ["Write", "Your text is saved as you type. A commit keeps a version."],
      ["Receive", "Each party’s version stays on a branch of its own."],
      ["Compare", "Each version has a column. What differs stands out."],
      [
        "Settle",
        "The wording you choose goes into the final text. Nothing is lost.",
      ],
    ],
    title: "Ferry agreement",
    article: "Article 4",
    before: "Payment is due within ",
    after: " days.",
    commit: "Commit",
    first: "First draft",
    last: "Final text",
    agreed: "Agreed",
    sides: ["Your text", "Council", "Transport"],
    within: "Payment within",
    days: "days",
    play: "Play the introduction",
    pause: "Pause the introduction",
  },
  fr: {
    name: "Présentation",
    chapters: [
      [
        "Écrire",
        "Votre texte s’enregistre pendant la frappe. Un commit garde une version.",
      ],
      ["Recevoir", "La version de chaque partie reste sur sa propre branche."],
      ["Comparer", "Chaque version a sa colonne. Ce qui diffère ressort."],
      [
        "Régler",
        "La rédaction choisie entre dans le texte final. Rien n’est perdu.",
      ],
    ],
    title: "Accord sur les ferries",
    article: "Article 4",
    before: "Le paiement est dû sous ",
    after: " jours.",
    commit: "Valider",
    first: "Premier jet",
    last: "Texte final",
    agreed: "Accord",
    sides: ["Votre texte", "Conseil", "Transports"],
    within: "Paiement sous",
    days: "jours",
    play: "Lire la présentation",
    pause: "Mettre la présentation en pause",
  },
};

/** When each chapter starts, and the end of the clip, in milliseconds. */
const starts = [0, 4300, 8000, 11400];
const END = 16000;
const chapterAt = (time: number) =>
  starts.filter((at) => time >= at).length - 1;
/** The frame that says most about a chapter. */
const restOf = (chapter: number) => (starts[chapter + 1] ?? END + 1) - 1;

const glide = "cubic-bezier(0.22, 0.8, 0.2, 1)";
const spring = "cubic-bezier(0.3, 1.6, 0.5, 1)";
/** The stage is 640 units wide on every screen. */
const u = (n: number) => `calc(${n} * 100cqw / 640)`;
const at = (x: number, y: number) => `${u(x)} ${u(y)}`;

/** From one time to another, a property goes to its next value. */
type Move = [from: number, to: number, value: string, easing?: string];

const scene = `
  <div class="rails">
    <svg viewBox="0 0 640 400">
      <g class="main">
        <path pathLength="1" d="M56 332H584"/>
        <circle data-part="one" cx="120" cy="332" r="8"/>
        <circle data-part="end" cx="520" cy="332" r="11"/>
        <path data-part="tick" class="tick" pathLength="1" d="M515 332.500l3.500 3.500 7-7.500"/>
      </g>
      <g class="council">
        <path data-part="councilOut" pathLength="1" d="M150 332C190 332 186 292 226 292H404"/>
        <path data-part="councilBack" pathLength="1" d="M404 292C444 292 440 332 480 332"/>
        <circle data-part="councilStop" cx="315" cy="292" r="8"/>
      </g>
      <g class="transport">
        <path data-part="transportOut" pathLength="1" d="M150 332C190 332 186 372 226 372H404"/>
        <path data-part="transportBack" pathLength="1" d="M404 372C444 372 440 332 480 332"/>
        <circle data-part="transportStop" cx="315" cy="372" r="8"/>
      </g>
    </svg>
    <small data-part="first" class="stop first"></small>
    <small data-part="last" class="stop last"></small>
    <small data-part="councilName" class="stop council"></small>
    <small data-part="transportName" class="stop transport"></small>
  </div>
  <div class="clipSheet" data-part="sheet">
    <b data-part="title"></b>
    <small data-part="article"></small>
    <p><span data-part="typed"></span><span class="swap" data-part="swap"><span data-part="own">30</span><span data-part="agreedNumber" class="new"><i data-part="marker"></i>45</span></span><span data-part="after"></span><i data-part="caret"></i></p>
    <u></u><u></u>
    <span class="clipChip" data-part="chip"></span>
    <span class="press" data-part="commit"></span>
  </div>
  <div class="letter council" data-part="councilLetter"><b>W</b><span></span><u></u><u></u><u></u></div>
  <div class="letter transport" data-part="transportLetter"><b>W</b><span></span><u></u><u></u><u></u></div>
  <div class="clipCard own" data-part="card0"><small></small><span></span><strong><i data-part="mark0"></i>30</strong><em></em></div>
  <div class="clipCard council" data-part="card1"><small></small><span></span><strong><i data-part="mark1"></i>45</strong><em></em><i class="picked" data-part="picked"></i><svg class="check" data-part="check" viewBox="0 0 18 18"><path d="M4.500 9.500l3 3 6-7"/></svg></div>
  <div class="clipCard transport" data-part="card2"><small></small><span></span><strong><i data-part="mark2"></i>60</strong><em></em></div>
  <i class="ripple" data-part="ripple"></i>
  <svg class="cursor" data-part="cursor" viewBox="0 0 24 24"><path d="M5 3l14 8.500-6.200 1.300L9.500 19z"/></svg>`;

const PRESS = 3350;
const PICK = 12250;

function movesOf(): [string, string, string, Move[]][] {
  const draw = (from: number, to: number): Move[] => [[from, to, "0", glide]];
  const pop = (from: number): Move[] => [[from, from + 420, "1", spring]];
  const show = (from: number, to = from + 350): Move[] => [[from, to, "1"]];
  const card = (i: number): [string, string, string, Move[]][] => {
    const from = 8350 + i * 130;
    const mark = 9500 + i * 160;
    const out: Move[] =
      i === 1 ? [[12950, 13450, "0"]] : [[PICK + 200, PICK + 600, "0"]];
    return [
      ["card" + i, "opacity", "0", [[from, from + 350, "1"], ...out]],
      [
        "card" + i,
        "translate",
        at(0, 46),
        [
          [from, from + 750, at(0, 0), glide],
          i === 1
            ? [12950, 13500, at(0, -14), glide]
            : [PICK + 200, PICK + 800, at(0, 34), glide],
        ],
      ],
      [
        "card" + i,
        "scale",
        "1",
        i === 1
          ? [
              [PICK, PICK + 260, "1.06", glide],
              [12950, 13500, "0.72", glide],
            ]
          : [[PICK + 200, PICK + 800, "0.92", glide]],
      ],
      ["mark" + i, "scale", "0 1", [[mark, mark + 450, "1 1", glide]]],
    ];
  };
  return [
    [
      "sheet",
      "opacity",
      "0",
      [
        [80, 520, "1"],
        [8000, 8450, "0"],
        [12950, 13400, "1"],
      ],
    ],
    [
      "sheet",
      "translate",
      at(0, 34),
      [
        [80, 950, at(0, 0), glide],
        [8000, 8500, at(0, -18), glide],
        [12950, 13650, at(0, 0), glide],
      ],
    ],
    [
      "sheet",
      "scale",
      "0.97",
      [
        [80, 950, "1", glide],
        [8000, 8500, "0.93", glide],
        [12950, 13650, "1", glide],
      ],
    ],
    ["title", "opacity", "0", show(420)],
    ["article", "opacity", "0", show(560)],
    ["caret", "opacity", "1", [[2850, 2950, "0"]]],
    [
      "commit",
      "opacity",
      "0.4",
      [
        [2500, 2700, "1"],
        [4300, 4600, "0"],
      ],
    ],
    [
      "commit",
      "scale",
      "1",
      [
        [PRESS, PRESS + 90, "0.9"],
        [PRESS + 90, PRESS + 380, "1", spring],
      ],
    ],
    // The pointer comes twice.
    [
      "cursor",
      "opacity",
      "0",
      [
        [2300, 2500, "1"],
        [4000, 4250, "0"],
        [11400, 11600, "1"],
        [12800, 13000, "0"],
      ],
    ],
    [
      "cursor",
      "translate",
      at(560, 380),
      [
        [2300, 3250, at(446, 210), glide],
        [4300, 4301, at(590, 372)],
        [11400, 12150, at(338, 196), glide],
      ],
    ],
    [
      "cursor",
      "scale",
      "1",
      [
        [PRESS - 80, PRESS, "0.82"],
        [PRESS, PRESS + 200, "1"],
        [PICK - 80, PICK, "0.82"],
        [PICK, PICK + 200, "1"],
      ],
    ],
    ["ripple", "translate", at(452, 215), [[4300, 4301, at(342, 200)]]],
    [
      "ripple",
      "scale",
      "0",
      [
        [PRESS, PRESS + 550, "1", glide],
        [4300, 4301, "0"],
        [PICK, PICK + 550, "1", glide],
      ],
    ],
    [
      "ripple",
      "opacity",
      "0",
      [
        [PRESS - 1, PRESS, "0.5"],
        [PRESS, PRESS + 550, "0"],
        [PICK - 1, PICK, "0.5"],
        [PICK, PICK + 550, "0"],
      ],
    ],
    // The line of the project grows with it.
    [
      "line",
      "strokeDashoffset",
      "1",
      [
        [3400, 4000, "0.8", glide],
        [6000, 7300, "0.5", glide],
        [13500, 14300, "0", glide],
      ],
    ],
    ["one", "scale", "0", pop(3650)],
    ["first", "opacity", "0", show(3850)],
    [
      "councilLetter",
      "translate",
      at(-190, 150),
      [
        [4450, 5350, at(34, 92), glide],
        [6050, 6800, at(250, 226), "cubic-bezier(0.5, 0, 0.7, 0.4)"],
      ],
    ],
    [
      "councilLetter",
      "rotate",
      "-16deg",
      [
        [4450, 5350, "-6deg", glide],
        [6050, 6800, "0deg"],
      ],
    ],
    ["councilLetter", "scale", "1", [[6050, 6800, "0.12"]]],
    [
      "councilLetter",
      "opacity",
      "0",
      [
        [4450, 4650, "1"],
        [6680, 6800, "0"],
      ],
    ],
    [
      "transportLetter",
      "translate",
      at(690, 150),
      [
        [4750, 5650, at(476, 104), glide],
        [6350, 7100, at(250, 306), "cubic-bezier(0.5, 0, 0.7, 0.4)"],
      ],
    ],
    [
      "transportLetter",
      "rotate",
      "16deg",
      [
        [4750, 5650, "5deg", glide],
        [6350, 7100, "0deg"],
      ],
    ],
    ["transportLetter", "scale", "1", [[6350, 7100, "0.12"]]],
    [
      "transportLetter",
      "opacity",
      "0",
      [
        [4750, 4950, "1"],
        [6980, 7100, "0"],
      ],
    ],
    ["councilOut", "strokeDashoffset", "1", draw(5950, 6900)],
    ["transportOut", "strokeDashoffset", "1", draw(6250, 7200)],
    ["councilStop", "scale", "0", pop(6760)],
    ["transportStop", "scale", "0", pop(7060)],
    ["councilName", "opacity", "0", show(6900)],
    ["transportName", "opacity", "0", show(7200)],
    ...[0, 1, 2].flatMap(card),
    ["picked", "opacity", "0", [[PICK, PICK + 200, "1"]]],
    ["check", "scale", "0", [[PICK + 80, PICK + 480, "1", spring]]],
    // The clause takes the wording that was chosen.
    ["own", "opacity", "1", [[13500, 13750, "0"]]],
    ["own", "translate", at(0, 0), [[13500, 13800, at(0, -12), glide]]],
    ["agreedNumber", "opacity", "0", [[13550, 13800, "1"]]],
    ["agreedNumber", "translate", at(0, 12), [[13550, 13950, at(0, 0), glide]]],
    ["marker", "scale", "0 1", [[13850, 14300, "1 1", glide]]],
    ["councilBack", "strokeDashoffset", "1", draw(13500, 14150)],
    ["transportBack", "strokeDashoffset", "1", draw(13600, 14250)],
    ["end", "scale", "0", pop(14150)],
    ["tick", "strokeDashoffset", "1", draw(14400, 14700)],
    ["last", "opacity", "0", show(14400)],
    ["chip", "opacity", "0", show(14500, 14700)],
    ["chip", "scale", "0.6", pop(14500)],
  ];
}

const chapters = starts.length;
/** Only one clip plays at a time. */
let playing: Clip | undefined;

export class Clip {
  readonly root = document.createElement("section");
  #copy = texts.en;
  #parts = new Map<string, HTMLElement>();
  #moves: Animation[] = [];
  #bars: HTMLElement[] = [];
  #steps: HTMLButtonElement[] = [];
  #time = 0;
  #until = END;
  #before = 0;
  #frame = 0;
  #chapter = -1;
  #play: HTMLButtonElement;
  #words: HTMLElement;

  constructor() {
    const { root } = this;
    root.className = "clip";
    root.innerHTML = `
      <div class="stage" aria-hidden="true">${scene}</div>
      <div class="caption"><strong></strong> <span></span></div>
      <div class="controls">
        <button type="button" class="round clipPlay">
          <svg class="ic" viewBox="0 0 18 18" aria-hidden="true">
            <path class="play" d="M6.500 4.500v9l7-4.500z"/>
            <path class="pause" d="M6.500 5v8m5-8v8"/>
          </svg>
        </button>
        <ol></ol>
      </div>`;
    this.#play = root.querySelector(".clipPlay")!;
    this.#words = root.querySelector(".caption")!;
    for (const part of root.querySelectorAll<HTMLElement>("[data-part]"))
      this.#parts.set(part.dataset.part!, part);
    this.#parts.set("line", root.querySelector(".main path")!);
    for (let i = 0; i < chapters; i++) {
      const item = document.createElement("li");
      const button = document.createElement("button");
      const bar = document.createElement("i");
      button.type = "button";
      button.append(bar, document.createElement("span"));
      button.onclick = () => this.show(i);
      item.append(button);
      root.querySelector("ol")!.append(item);
      this.#bars.push(bar);
      this.#steps.push(button);
    }
    for (const [name, property, start, moves] of movesOf()) {
      const frames: Record<string, string | number>[] = [
        { offset: 0, [property]: start },
      ];
      let value = start;
      for (const [from, to, next, easing = "ease-out"] of moves) {
        frames.push({ offset: from / END, [property]: value, easing });
        frames.push({ offset: to / END, [property]: next });
        value = next;
      }
      frames.push({ offset: 1, [property]: value });
      const move = this.#parts
        .get(name)!
        .animate(frames, { duration: END, fill: "both" });
      move.pause();
      this.#moves.push(move);
    }
    this.#play.onclick = () => {
      if (playing === this) this.stop();
      else this.play(this.#time >= END - 1 ? 0 : this.#time);
    };
    const calm = () => {
      if (still()) this.rest();
      this.#label();
    };
    addEventListener("motionchange", calm);
    system.addEventListener("change", calm);
    this.language(false);
    this.rest(0);
  }

  language(french: boolean) {
    const copy = (this.#copy = french ? texts.fr : texts.en);
    this.root.setAttribute("aria-label", copy.name);
    const say = (selector: string, text: string) => {
      this.root.querySelector(selector)!.textContent = text;
    };
    for (const name of ["title", "article", "commit", "first", "last"] as const)
      this.#parts.get(name)!.textContent = copy[name];
    this.#parts.get("chip")!.textContent = copy.agreed;
    copy.sides.forEach((side, i) => {
      const card = `[data-part="card${i}"]`;
      say(card + " small", side);
      say(card + " span", copy.within);
      say(card + " em", copy.days);
      if (!i) return;
      const name = i === 1 ? "council" : "transport";
      say(`[data-part="${name}Name"]`, side);
      say(`[data-part="${name}Letter"] span`, side + ".docx");
    });
    copy.chapters.forEach(([name], i) => {
      this.#steps[i].lastElementChild!.textContent = name;
    });
    this.#chapter = -1;
    this.#label();
    this.#draw();
  }

  /** Play a chapter and stop at its end. Without motion, show how it ends. */
  show(chapter: number) {
    if (still()) return this.rest(chapter);
    this.play(starts[chapter], restOf(chapter));
  }
  play(from = 0, until = END) {
    if (still()) return this.rest(chapters - 1);
    if (playing !== this) playing?.stop();
    playing = this;
    this.#time = from;
    // From the last frame of a chapter, the next one follows.
    this.#until = until;
    this.#before = 0;
    cancelAnimationFrame(this.#frame);
    this.#frame = requestAnimationFrame(this.#tick);
    this.#label();
  }
  stop() {
    cancelAnimationFrame(this.#frame);
    if (playing === this) playing = undefined;
    this.#label();
  }
  rest(chapter = Math.max(this.#chapter, 0)) {
    this.stop();
    this.#time = restOf(chapter);
    this.#draw();
  }

  #tick = (now: number) => {
    // Nobody sees it any more.
    if (!this.root.isConnected || !this.root.offsetParent) return this.stop();
    // A tab in the background, or a busy moment, does not skip a part.
    const passed = this.#before ? Math.min(now - this.#before, 60) : 0;
    this.#before = now;
    this.#time = Math.min(this.#time + passed, this.#until);
    this.#draw();
    if (this.#time >= this.#until) return this.stop();
    this.#frame = requestAnimationFrame(this.#tick);
  };

  #label() {
    const on = playing === this;
    this.root.classList.toggle("playing", on);
    const label = on ? this.#copy.pause : this.#copy.play;
    this.#play.setAttribute("aria-label", label);
    this.#play.title = label;
    // Moving pictures are not offered to people who asked for none.
    this.#play.hidden = still();
  }

  /** Everything on the stage follows from the time. */
  #draw() {
    const time = Math.min(this.#time, END);
    for (const move of this.#moves) move.currentTime = time;
    const { before, after } = this.#copy;
    const clause = before.length + 2 + after.length;
    const typed = Math.round(((time - 850) / 1800) * clause);
    const part = (name: string, text: string) => {
      const node = this.#parts.get(name)!;
      if (node.textContent !== text) node.textContent = text;
    };
    part("typed", before.slice(0, Math.max(0, typed)));
    this.#parts.get("swap")!.hidden = typed < before.length + 2;
    part("after", after.slice(0, Math.max(0, typed - before.length - 2)));
    const chapter = chapterAt(time);
    this.#bars.forEach((bar, i) => {
      const end = starts[i + 1] ?? END;
      const share = (time - starts[i] + 1) / (end - starts[i]);
      bar.style.scale = `${Math.min(1, Math.max(0, share))} 1`;
    });
    if (chapter === this.#chapter) return;
    this.#chapter = chapter;
    this.root.dataset.step = String(chapter);
    this.#steps.forEach((step, i) =>
      step.setAttribute("aria-current", i === chapter ? "step" : "false"),
    );
    const [name, text] = this.#copy.chapters[chapter];
    this.#words.firstElementChild!.textContent = name;
    this.#words.lastElementChild!.textContent = text;
    if (!still() && playing === this)
      this.#words.animate(
        { opacity: [0, 1], translate: ["0 6px", "0 0"] },
        { duration: 320, easing: glide },
      );
  }
}
