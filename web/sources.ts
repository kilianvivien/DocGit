// The context of a project: documents to consult beside the text. They are kept as Markdown in the
// project file, and the agent can search them. They are never part of the text or of an export.
import { accepted } from "./files.js";
import { iconOf } from "./points.js";
import type { Source } from "./agent/tools.js";
import { readable } from "./editor.js";

type Host = {
  french(): boolean;
  title(): string;
  readonly(): boolean;
  /** What the core answers, or its error. */
  ask(request: object): Promise<any>;
  /** One action on the project. A file goes with the one that adds it. */
  change(request: object, file?: File): Promise<string>;
  /** The last action, if it was one of these. */
  undoable(): boolean;
  errorText(code: string, name?: string): string;
  /** What a conversion left out. */
  lossText(kind: string): string;
  /** Apple's model on this Mac, and what it writes of a document. */
  model: {
    ready(): Promise<boolean>;
    digest(source: Source, markdown: string): Promise<Digest>;
    stop(): void;
  };
  /** The agent that would build the index, or nothing. */
  agent(): string | undefined;
  /** Ask it to. */
  hand(): void;
  day(time: number): string;
};
export type Digest =
  | { summary: string; keywords: string[] }
  | { error: string };
/** What the index says it was written by. */
export const APPLE = "Apple";

const en = {
  title: "Project context",
  about:
    "Rules, reports, earlier contracts: you and your agent can search them. They never enter the text, its versions or its exports.",
  add: "Add documents…",
  start: "Keep your sources beside the text",
  none: "This project has no context documents.",
  drop: "Or drop them here. Word, PDF, Writer, slides, tables and text become Markdown.",
  list: "Documents",
  find: "Search the documents",
  noAnswer: "No passage has these words.",
  answers: (n: number, all: number) =>
    n === all
      ? `${n} ${n === 1 ? "passage" : "passages"}`
      : `The best ${n} of ${all} passages`,
  line: (n: number) => `line ${n}`,
  read: "Read",
  replace: "Replace…",
  replaceAbout: (name: string) => `Replace ${name} with another file`,
  remove: "Remove",
  back: "All documents",
  close: "Close",
  adding: (name: string) => `Converting ${name}…`,
  added: (n: number) => (n === 1 ? "Document added." : `${n} documents added.`),
  replaced: "Document replaced. Its summary has to be written again.",
  replacedOnly: "Document replaced.",
  removed: (name: string) => `“${name}” removed.`,
  undo: "Undo",
  same: "This text is already in the context.",
  twin: "Another document already had this name. Both are kept. To update one, use Replace.",
  full: "The context is full: 200 documents and 16 MB of text at most. Remove some first.",
  blank: "There is no text in this file.",
  left: "What the conversion left out or changed",
  /** Said here in other words than for a text that will be edited. */
  lost: {
    converted:
      "Words, headings, lists and tables are kept. Headers, comments and layout are not.",
    pictures: "Pictures are left out.",
    images: "Pictures are left out.",
    inline: "",
    effects: "",
    frames: "",
    tabs: "",
    flow: "",
    styles: "",
    bookmarks: "",
    columns: "",
    cells: "",
    notes: "Notes are placed at the end.",
    merged: "Some tables were simplified. Check them.",
  } as Record<string, string>,
  tracked: "Tracked changes are taken as accepted.",
  comments: (n: number) =>
    n === 1 ? "One comment is left out." : `${n} comments are left out.`,
  words: (n: string) => `${n} characters`,
  check: "Check the conversion",
  checkAll:
    "Some lost something in the conversion. Open the ones marked “Check the conversion”.",
  summed: "Summary",
  noSummary: "No summary yet",
  stale: "Summary out of date",
  by: (who: string) =>
    who === APPLE
      ? "Summary by Apple’s model, on this Mac. Check it before you rely on it."
      : `Summary by ${who}. Check it before you rely on it.`,
  index: "Index",
  indexAbout:
    "Summaries that help the agent open the right document. Search works without them.",
  indexDone: "Every document is in the index.",
  indexLeft: (n: number, all: number) =>
    n === all
      ? "No document is in the index yet."
      : `${n} of ${all} documents ${n === 1 ? "needs" : "need"} a summary.`,
  here: "Build on this Mac",
  withAgent: (name: string) => `Ask ${name}`,
  agentHint: (name: string) =>
    `With ${name}, the documents it reads go to its provider.`,
  noModel:
    "To write them, choose an agent in the pane beside the text. On a Mac with Apple Intelligence, DocGit can also do it.",
  building: (name: string, at: number, all: number) =>
    `Reading ${name} (${at} of ${all})…`,
  stop: "Stop",
  stopped: "Stopped. The summaries already written are kept.",
  built: "The index is up to date.",
  skipped: (n: number) =>
    `Apple’s model could not summarise ${n === 1 ? "one document" : n + " documents"}. An agent may do it.`,
  count: (n: number, used: string) =>
    `${n} ${n === 1 ? "document" : "documents"} · ${used} of 16 MB`,
  travels:
    "These documents travel in the project file, to everyone you send it to. The original files are not kept.",
};
const fr: typeof en = {
  title: "Contexte du projet",
  about:
    "Règles, rapports, anciens contrats\u00a0: vous et votre agent pouvez y chercher. Ils n’entrent jamais dans le texte, ses versions ou ses exports.",
  add: "Ajouter des documents…",
  start: "Gardez vos sources à côté du texte",
  none: "Ce projet n’a pas de documents de contexte.",
  drop: "Ou déposez-les ici. Word, PDF, Writer, diapositives, tableaux et textes deviennent du Markdown.",
  list: "Documents",
  find: "Chercher dans les documents",
  noAnswer: "Aucun passage ne contient ces mots.",
  answers: (n, all) =>
    n === all
      ? `${n} ${n === 1 ? "passage" : "passages"}`
      : `Les ${n} meilleurs passages sur ${all}`,
  line: (n) => `ligne ${n}`,
  read: "Lire",
  replace: "Remplacer…",
  replaceAbout: (name) => `Remplacer ${name} par un autre fichier`,
  remove: "Retirer",
  back: "Tous les documents",
  close: "Fermer",
  adding: (name) => `Conversion de ${name}…`,
  added: (n) => (n === 1 ? "Document ajouté." : `${n} documents ajoutés.`),
  replaced: "Document remplacé. Son résumé est à refaire.",
  replacedOnly: "Document remplacé.",
  removed: (name) => `«\u00a0${name}\u00a0» retiré.`,
  undo: "Annuler",
  same: "Ce texte est déjà dans le contexte.",
  twin: "Un autre document portait déjà ce nom. Les deux sont gardés. Pour en mettre un à jour, utilisez Remplacer.",
  full: "Le contexte est plein\u00a0: 200 documents et 16\u00a0Mo de texte au plus. Retirez-en d’abord.",
  blank: "Il n’y a pas de texte dans ce fichier.",
  left: "Ce que la conversion a omis ou changé",
  lost: {
    converted:
      "Les mots, titres, listes et tableaux sont gardés. Les en-têtes, les commentaires et la mise en page ne le sont pas.",
    pictures: "Les images sont omises.",
    images: "Les images sont omises.",
    inline: "",
    effects: "",
    frames: "",
    tabs: "",
    flow: "",
    styles: "",
    bookmarks: "",
    columns: "",
    cells: "",
    notes: "Les notes sont placées à la fin.",
    merged: "Certains tableaux ont été simplifiés. Vérifiez-les.",
  },
  tracked: "Les modifications suivies sont prises comme acceptées.",
  comments: (n) =>
    n === 1
      ? "Un commentaire n’est pas repris."
      : `${n} commentaires ne sont pas repris.`,
  words: (n) => `${n} caractères`,
  check: "Conversion à vérifier",
  checkAll:
    "Certains ont perdu quelque chose à la conversion. Ouvrez ceux marqués «\u00a0Conversion à vérifier\u00a0».",
  summed: "Résumé",
  noSummary: "Pas encore de résumé",
  stale: "Résumé à refaire",
  by: (who) =>
    who === APPLE
      ? "Résumé du modèle d’Apple, sur ce Mac. Vérifiez-le avant de vous y fier."
      : `Résumé de ${who}. Vérifiez-le avant de vous y fier.`,
  index: "Index",
  indexAbout:
    "Des résumés qui aident l’agent à ouvrir le bon document. La recherche fonctionne sans eux.",
  indexDone: "Tous les documents sont dans l’index.",
  indexLeft: (n, all) =>
    n === all
      ? "Aucun document n’est encore dans l’index."
      : `${n} sur ${all} ${n === 1 ? "attend" : "attendent"} un résumé.`,
  here: "Créer sur ce Mac",
  withAgent: (name) => `Demander à ${name}`,
  agentHint: (name) =>
    `Avec ${name}, les documents qu’il lit sont transmis à son fournisseur.`,
  noModel:
    "Pour les écrire, choisissez un agent dans le volet à côté du texte. Sur un Mac avec Apple Intelligence, DocGit peut aussi s’en charger.",
  building: (name, at, all) => `Lecture de ${name} (${at} sur ${all})…`,
  stop: "Arrêter",
  stopped: "Arrêté. Les résumés déjà écrits sont gardés.",
  built: "L’index est à jour.",
  skipped: (n) =>
    `Le modèle d’Apple n’a pas pu résumer ${n === 1 ? "un document" : n + " documents"}. Un agent peut le faire.`,
  count: (n, used) =>
    `${n} ${n === 1 ? "document" : "documents"} · ${used} sur 16\u00a0Mo`,
  travels:
    "Ces documents voyagent dans le fichier du projet, chez toute personne à qui vous l’envoyez. Les fichiers d’origine ne sont pas gardés.",
};

function node<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  className = "",
  ...inside: (string | Node)[]
) {
  const element = document.createElement(tag);
  element.className = className;
  element.append(...inside);
  return element;
}
function button(label: string, run: () => void, className = "plain") {
  const b = node("button", className, label);
  b.type = "button";
  b.onclick = run;
  return b;
}

/** The colour of a kind of file. */
const kinds: Record<string, string> = {
  pdf: "red",
  ...Object.fromEntries(
    "doc docx docm dotx odt rtf".split(" ").map((k) => [k, "blue"]),
  ),
  ...Object.fromEntries(
    "xls xlsx xlsm xlsb ods csv tsv tab".split(" ").map((k) => [k, "green"]),
  ),
  ...Object.fromEntries(
    "ppt pptx pptm pps ppsx ppsm pot odp".split(" ").map((k) => [k, "orange"]),
  ),
};
function badge(name: string) {
  const kind = /\.([a-z0-9]{1,8})$/i.exec(name)?.[1].toLowerCase() ?? "";
  const tile = node("i", "sourceKind", kind.slice(0, 4) || "txt");
  tile.dataset.hue = kinds[kind] ?? "";
  // The name beside it says the same.
  tile.setAttribute("aria-hidden", "true");
  return tile;
}
const plain = (word: string) =>
  word.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
/** The words that were looked for stand out, with or without accents and plurals. */
function lit(text: string, query: string) {
  const wanted = (plain(query).match(/[\p{L}\p{N}]+/gu) ?? [])
    .map((word) => (word.length > 3 ? word.replace(/[sx]$/, "") : word))
    .filter((word) => word.length > 2 || /\d/.test(word));
  return text
    .split(/([\p{L}\p{N}\p{M}]+)/u)
    .map((part) =>
      wanted.some((word) => plain(part).startsWith(word))
        ? node("b", "hit", part)
        : part,
    );
}
/** Markdown as it is kept, with its headings and tables easier to see. */
function pageOf(lines: string[], line: number) {
  const out: (string | Node)[] = [];
  let rest: string[] = [];
  const flush = () => {
    if (rest.length) out.push(rest.join("\n") + "\n");
    rest = [];
  };
  lines.forEach((text, i) => {
    const kind = /^#{1,6}\s/.test(text) ? "b" : /^\|/.test(text) ? "code" : "";
    if (i !== line - 1 && !kind) return void rest.push(text);
    flush();
    const inside = kind ? node(kind as "b", "", text || "\u200b") : text;
    out.push(
      line > 1 && i === line - 1
        ? node("mark", "", inside || "\u200b")
        : (inside as Node | string),
      "\n",
    );
  });
  flush();
  return out;
}

export function createSources(root: HTMLDialogElement, host: Host) {
  let t = en;
  let all: Source[] = [];
  let bytes = 0;
  let apple = false;
  /** Something is at work here. One thing at a time. */
  let busy = "";
  let building = false;
  let said: { text: string; alert?: boolean; undo?: boolean }[] = [];
  let query = "";
  let turn = 0;
  /** Documents that are opened in the list. */
  const open = new Set<string>();

  const title = node("h2");
  title.id = "sourcesTitle";
  const count = node("small");
  const status = node("div", "sourcesSaid");
  status.setAttribute("role", "status");
  const field = node("input");
  field.type = "search";
  const look = node("label", "sourcesFind", iconOf("find"), field);
  const top = node("div", "sourcesTop");
  const body = node("div", "sourcesBody");
  const index = node("section", "sourcesIndex");
  const done = button("", () => root.close(), "round");
  done.append(iconOf("close"));
  const head = node(
    "header",
    "sourcesHead",
    node("i", "sourcesMark", iconOf("contents")),
    node("div", "", title, count),
    done,
  );
  const foot = node("small", "sourcesFoot");
  root.replaceChildren(head, top, status, body, index, foot);
  const picker = node("input");
  picker.type = "file";
  picker.accept = accepted;
  picker.hidden = true;
  root.append(picker);

  const number = (n: number) =>
    new Intl.NumberFormat(host.french() ? "fr" : "en").format(n);
  const left = () => all.filter((s) => !s.index || s.index.stale);

  async function load() {
    const reply = await host.ask({ do: "context" });
    if (reply.error) {
      said = [{ text: host.errorText(reply.error), alert: true }];
      return;
    }
    all = reply.documents;
    bytes = reply.size;
  }

  // ---- Adding and removing ----

  let replacing: Source | undefined;
  function choose(instead?: Source) {
    replacing = instead;
    picker.multiple = !instead;
    picker.value = "";
    picker.click();
  }
  picker.onchange = () => void add([...picker.files!], replacing);

  const problem = (code: string, name: string) =>
    ({ exists: t.same, contextFull: t.full, contextEmpty: t.blank })[code] ??
    host.errorText(code, name);
  async function add(files: File[], instead?: Source) {
    if (busy || host.readonly() || !files.length) return;
    said = [];
    const before = new Set(all.map((s) => s.id));
    let count = 0;
    for (const file of instead ? files.slice(0, 1) : files) {
      busy = t.adding(file.name);
      draw();
      const twin = !instead && all.some((s) => s.name === file.name);
      const request = { do: "attach", file: file.name, replace: instead?.id };
      const error = await host.change(request, file);
      if (error)
        said.push({
          text: `${file.name}: ${problem(error, file.name)}`,
          alert: true,
        });
      else {
        count++;
        if (twin) said.push({ text: `${file.name}: ${t.twin}` });
        await load();
      }
      // Nothing else will fit either.
      if (error === "contextFull") break;
    }
    busy = "";
    if (count)
      said.unshift({
        text: instead
          ? instead.index
            ? t.replaced
            : t.replacedOnly
          : t.added(count),
        undo: count === 1,
      });
    // What was left out is seen at once: in full for one document, as a mark on each of several.
    const lost = all.filter(
      (one) =>
        (instead ? one.id === instead.id : !before.has(one.id)) &&
        losses(one).length,
    );
    if (count === 1) for (const one of lost) open.add(one.id);
    else if (lost.length) said.splice(1, 0, { text: t.checkAll });
    draw();
  }
  async function act(request: object, text: string, undo: boolean) {
    if (busy) return;
    busy = " ";
    const error = await host.change(request);
    busy = "";
    said = error
      ? [{ text: host.errorText(error), alert: true }]
      : text
        ? [{ text, undo }]
        : [];
    await load();
    draw();
  }

  // ---- The index ----

  async function build() {
    if (busy || building) return;
    const todo = left();
    const mine = ++turn;
    building = true;
    said = [];
    let missed = 0;
    for (const [at, one] of todo.entries()) {
      busy = t.building(one.name, at + 1, todo.length);
      draw();
      const whole = await host.ask({ do: "context", act: "read", id: one.id });
      if (mine !== turn) return;
      const made = whole.error
        ? { error: whole.error as string }
        : await host.model.digest(one, whole.markdown);
      if (mine !== turn) return;
      const entry = { id: one.id, of: one.of, ...made };
      const error =
        "error" in made
          ? made.error
          : await host.change({ do: "index", by: APPLE, entries: [entry] });
      if (error) missed++;
      await load();
      if (mine !== turn) return;
    }
    finish(missed ? t.skipped(missed) : t.built, !!missed);
  }
  function finish(text: string, alert = false) {
    turn++;
    building = false;
    busy = "";
    said = [{ text, alert }];
    draw();
  }
  function stop() {
    if (!building) return;
    host.model.stop();
    finish(t.stopped);
    void load().then(draw);
  }

  // ---- Drawing ----

  const losses = (s: Source) =>
    [
      ...(s.tracked ? [t.tracked] : []),
      ...(s.comments ? [t.comments(s.comments)] : []),
      ...new Set(s.found.map((kind) => t.lost[kind] ?? host.lossText(kind))),
    ].filter(Boolean);
  function row(s: Source) {
    const lost = losses(s);
    const chips = node("span", "sourceChips");
    if (lost.length) chips.append(node("span", "warn", t.check));
    chips.append(
      !s.index
        ? node("span", "", t.noSummary)
        : s.index.stale
          ? node("span", "warn", t.stale)
          : node("span", "good", t.summed),
    );
    const line = node(
      "summary",
      "",
      badge(s.name),
      node(
        "span",
        "sourceName",
        node("strong", "", s.name),
        node(
          "small",
          "",
          t.words(number(s.characters)) + " · " + host.day(s.time),
        ),
      ),
      chips,
      iconOf("right"),
    );
    const part = node("details", "source", line);
    part.dataset.id = s.id;
    part.open = open.has(s.id);
    part.ontoggle = () => void open[part.open ? "add" : "delete"](s.id);
    if (s.index) {
      part.append(node("p", "sourceSummary", s.index.summary));
      if (s.index.keywords.length)
        part.append(
          node(
            "p",
            "sourceWords",
            ...s.index.keywords.map((word) => node("span", "", word)),
          ),
        );
      part.append(node("small", "", t.by(s.index.by)));
    }
    if (lost.length)
      part.append(
        node(
          "div",
          "sourceLost",
          node("strong", "", t.left),
          node("ul", "", ...lost.map((text) => node("li", "", text))),
        ),
      );
    const swap = button(t.replace, () => choose(s));
    swap.setAttribute("aria-label", t.replaceAbout(s.name));
    const drop = button(
      t.remove,
      () => {
        const at = all.indexOf(s);
        void act({ do: "detach", ids: [s.id] }, t.removed(s.name), true).then(
          () => {
            const rows = body.querySelectorAll<HTMLElement>("summary");
            (rows[at] ?? rows[at - 1] ?? top.querySelector("button"))?.focus();
          },
        );
      },
      "plain danger",
    );
    const bar = node(
      "div",
      "sourceActs",
      button(t.read, () => void read(s.id)),
    );
    if (!host.readonly()) bar.append(swap, drop);
    for (const b of bar.querySelectorAll("button")) b.disabled = !!busy;
    part.append(bar);
    return part;
  }
  /** The Markdown itself, at the line that was asked for. */
  async function read(id: string, line = 1) {
    const whole = await host.ask({ do: "context", act: "read", id });
    if (whole.error) {
      said = [{ text: host.errorText(whole.error), alert: true }];
      return draw();
    }
    const lines = (whole.markdown as string).split("\n");
    const text = node("pre", "sourceText", ...pageOf(lines, line));
    text.tabIndex = 0;
    text.setAttribute("aria-label", whole.name);
    reading = true;
    // What was said was about the list.
    if (!busy) said = [];
    const back = button(t.back, () => {
      reading = false;
      draw();
      const from = body.querySelector<HTMLElement>(
        `[data-id="${id}"] :is(summary, button), button[data-id="${id}"]`,
      );
      (from ?? field).focus();
    });
    back.prepend(iconOf("left"));
    page.replaceChildren(
      node(
        "div",
        "sourceHead",
        back,
        badge(whole.name),
        node("strong", "", whole.name),
      ),
      text,
    );
    draw();
    text.focus();
    text.querySelector("mark")?.scrollIntoView({ block: "center" });
  }
  let reading = false;
  const page = node("div", "sourcePage");

  let answers: any;
  let asked = 0;
  async function search() {
    query = field.value;
    const mine = ++asked;
    if (!/[\p{L}\p{N}]/u.test(query)) {
      answers = undefined;
      return draw();
    }
    const reply = await host.ask({
      do: "context",
      act: "find",
      query,
      most: 20,
    });
    // Only what was typed last counts.
    if (mine !== asked) return;
    answers = reply.error ? { passages: [], total: 0 } : reply;
    if (!busy) said = [];
    draw();
  }
  let wait = 0;
  field.oninput = () => {
    clearTimeout(wait);
    wait = window.setTimeout(search, 160);
  };
  function found() {
    const { passages, total } = answers;
    const answer = [
      node(
        "small",
        "sourceCount",
        total ? t.answers(passages.length, total) : t.noAnswer,
      ),
      ...passages.map((p: any) => {
        const b = button("", () => void read(p.id, p.line), "sourceFound");
        b.dataset.id = p.id;
        b.append(
          badge(p.name),
          node(
            "span",
            "",
            node("strong", "", p.name),
            node(
              "small",
              "",
              [p.heading, t.line(p.line)].filter(Boolean).join(" · "),
            ),
            node("span", "sourceQuote", ...lit(readable(p.text), query)),
          ),
        );
        return b;
      }),
    ];
    const [said, ...rows] = answer;
    return rows.length ? [said, node("div", "sourcesCard", ...rows)] : [said];
  }
  /** The first look: what this place is for, and how to begin. */
  function beginning() {
    if (host.readonly()) return node("p", "sourcesEmpty", t.none);
    const fan = node("div", "sourcesFan", badge("a.pdf"), badge("a.docx"));
    fan.append(badge("a.md"));
    return node(
      "div",
      "sourcesEmpty",
      fan,
      node("strong", "", t.start),
      node("p", "", t.about),
      plus,
      node("small", "", t.drop),
    );
  }

  const plus = button("", () => choose(), "prime");
  function draw() {
    t = host.french() ? fr : en;
    const focused = root.contains(document.activeElement)
      ? (document.activeElement as HTMLElement)
      : undefined;
    const was = focused?.closest<HTMLElement>("[data-id]")?.dataset.id;
    title.textContent = t.title;
    const format = new Intl.NumberFormat(host.french() ? "fr" : "en", {
      maximumFractionDigits: 1,
      minimumFractionDigits: 1,
    });
    const used =
      format.format(Math.max(bytes / 2 ** 20, 0.1)) +
      (host.french() ? "\u00a0Mo" : " MB");
    count.textContent = [
      host.title(),
      ...(all.length ? [t.count(all.length, used)] : []),
    ]
      .filter(Boolean)
      .join(" · ");
    done.title = t.close;
    done.setAttribute("aria-label", t.close);
    plus.replaceChildren(iconOf("plus"), t.add);
    plus.hidden = host.readonly();
    plus.disabled = !!busy;
    field.placeholder = t.find;
    field.setAttribute("aria-label", t.find);
    if (all.length && plus.parentNode !== top) top.replaceChildren(look, plus);
    status.replaceChildren(
      ...(busy.trim() ? [node("p", "busy", busy)] : []),
      ...said.map(({ text, alert, undo }) => {
        const p = node("p", alert ? "why" : "", text);
        if (undo && host.undoable())
          p.append(
            " ",
            button(
              t.undo,
              () => void act({ do: "undo" }, "", false),
              "plain quiet",
            ),
          );
        return p;
      }),
    );
    top.hidden = reading || !all.length;
    index.hidden = reading;
    if (reading) body.replaceChildren(page);
    else if (answers && all.length) body.replaceChildren(...found());
    else if (all.length)
      body.replaceChildren(node("div", "sourcesCard", ...all.map(row)));
    else body.replaceChildren(beginning());
    index.hidden ||= !all.length || !!answers || host.readonly();
    if (!index.hidden) {
      const todo = left().length;
      const agent = host.agent();
      const bar = node("div", "sourceActs");
      if (building) bar.append(button(t.stop, stop));
      else if (todo) {
        if (apple) bar.append(button(t.here, () => void build()));
        if (agent)
          bar.append(
            button(t.withAgent(agent), () => {
              root.close();
              host.hand();
            }),
          );
        for (const b of bar.querySelectorAll("button")) b.disabled = !!busy;
      }
      const meter = node("progress");
      meter.max = all.length;
      meter.value = all.length - todo;
      meter.setAttribute("aria-label", t.index);
      const state = todo ? t.indexLeft(todo, all.length) : t.indexDone;
      const more = !todo
        ? ""
        : agent
          ? t.agentHint(agent)
          : apple
            ? ""
            : t.noModel;
      index.replaceChildren(
        iconOf("agent"),
        node(
          "div",
          "",
          node("strong", "", t.index),
          node("p", "", state),
          node("small", "", [t.indexAbout, more].filter(Boolean).join(" ")),
        ),
        ...(bar.childElementCount ? [bar] : []),
        meter,
      );
    }
    foot.textContent = t.travels;
    foot.hidden = !all.length || reading;
    // An element that moved has lost the focus.
    if (focused?.isConnected && document.activeElement !== focused)
      focused.focus();
    if (focused && !focused.isConnected && root.open) {
      const again = body.querySelector<HTMLElement>(
        was ? `[data-id="${was}"] summary` : "summary",
      );
      (again ?? (plus.hidden || plus.disabled ? done : plus)).focus();
    }
  }

  root.addEventListener("dragover", (event) => {
    if (!host.readonly()) root.classList.add("over");
    event.preventDefault();
  });
  for (const kind of ["dragleave", "drop"])
    root.addEventListener(kind, () => root.classList.remove("over"));
  root.addEventListener("drop", (event) => {
    event.preventDefault();
    event.stopPropagation();
    void add([...event.dataTransfer!.files]);
  });
  // Nothing goes on where nobody sees it.
  root.addEventListener("close", stop);

  return {
    async open() {
      said = [];
      answers = undefined;
      reading = false;
      field.value = query = "";
      open.clear();
      all = [];
      draw();
      root.showModal();
      [apple] = await Promise.all([host.model.ready(), load()]);
      draw();
      (plus.hidden ? done : plus).focus();
    },
  };
}
export type { Host as SourcesHost };
