// The comparison table. Every passage of the source has a row, and any version can be a column: a
// branch, a commit or a file. The last column is the final text, put together from the others.
import { drag, fly, shift } from "./drag.js";
import { arrive, done, still } from "./motion.js";
import { iconButton, iconOf } from "./icons.js";

type Side = { branch: string } | { commit: string };
type Against = "source" | "previous" | "none";
type Column = {
  id: string;
  at: Side;
  name?: string;
  against?: Against;
  /** Passages that a person put on another row, or on one of their own. */
  links?: Record<string, string | null>;
  /** What the reading of its file left out or changed. */
  told?: string[];
  /** Its colour, kept when the columns change places. */
  hue: number;
};
/** What stands in the final text of a row. `was` is the text that a person saw and took. */
type Choice = { from: string; was: string } | { text: string } | { gone: true };
type Light = "green" | "amber" | "red";
type About = { status?: Light; note?: string; done?: boolean };
type Final = { at: Side; name?: string };
type Table = {
  columns: Column[];
  final: Final;
  picks: Record<string, Choice>;
  rows: Record<string, About>;
  whole: boolean;
  repeat: boolean;
  status: boolean;
  ending: boolean;
  /** The table before its last commit, for when that commit is undone. */
  before?: Pick<Table, "columns" | "final" | "picks" | "rows"> & {
    commit: string;
  };
};
type Run = [kind: "same" | "del" | "ins", text: string];
type Cell = {
  id: string;
  text: string;
  label?: string;
  fixed?: boolean;
  moved?: boolean;
  same?: boolean;
  styled?: boolean;
  runs?: Run[];
};
type Row = {
  revision: string;
  key: string;
  title: number;
  cells: (Cell | null)[];
};
type Data = {
  rows: Row[];
  token: string;
  at: { commit: string; uncommitted?: boolean }[];
};
export type Version = {
  id: string;
  message: string;
  who: string;
  time: number;
  /** The branch it was made on, and the branches and tags that stand at it. */
  branch: string;
  names: string[];
};
export type RowProposal = {
  row: string;
  before: string;
  words: string;
  after: string;
  reason: string;
  changed?: boolean;
  skip?: boolean;
};
type Host = {
  reviewRows(): void;
  french: boolean;
  branches: () => string[];
  versions: () => Promise<Version[]>;
  run: (request: object) => Promise<any>;
  /** Bring a file as a branch of its own. The answer says which version it is, and what it lost. */
  add: (
    file: File,
    from: string,
  ) => Promise<Side & { name: string; told: string[] }>;
  chooseFiles: (then: (files: File[]) => void) => void;
  /** Ask where the final text goes, and commit it. */
  commit: (
    suggestion: { branch?: string; name: string; message: string },
    lines: string[],
    request: object,
  ) => Promise<string | undefined>;
  export: (format: "docx" | "pdf", table: object) => Promise<void>;
};
type Show = "all" | "changed" | "open";

const BREAK = /\u2028/g;
const MOST = 8;
const same = (a: Side, b: Side) => JSON.stringify(a) === JSON.stringify(b);
const lights: Light[] = ["green", "amber", "red"];

function node<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  className = "",
  ...inside: (Node | string)[]
) {
  const element = document.createElement(tag);
  if (className) element.className = className;
  element.append(...inside);
  return element;
}
function button(
  className: string,
  inside: (Node | string)[],
  action: (event: MouseEvent) => void,
) {
  const b = node("button", className, ...inside);
  b.type = "button";
  b.onclick = action;
  return b;
}

export type Board = ReturnType<typeof createBoard>;
export function createBoard(host: Host) {
  const tr = (en: string, fr: string) => (host.french ? fr : en);
  const element = node("section", "board");
  element.setAttribute(
    "aria-label",
    tr("Comparison table", "Tableau comparatif"),
  );
  const alert = node("p", "boardAlert");
  alert.setAttribute("role", "alert");
  const spoken = node("p", "spoken");
  spoken.setAttribute("role", "status");
  const bar = node("div", "boardBar");
  const wrap = node("div", "boardWrap");
  const grid = node("div", "boardGrid");
  grid.setAttribute("role", "table");
  wrap.append(grid);
  const drop = node(
    "div",
    "boardDrop",
    iconOf("into"),
    node(
      "strong",
      "",
      tr("Drop to add a column", "Déposez pour ajouter une colonne"),
    ),
  );
  drop.setAttribute("aria-hidden", "true");
  const notes = node("div", "boardNotes");
  notes.setAttribute("role", "status");
  element.append(bar, alert, notes, wrap, drop, spoken);

  let table: Table | undefined;
  /** Until a person changes something, the table follows the branches of the project. */
  let touched = false;
  let data: Data | undefined;
  let versions: Version[] = [];
  /** The columns whose version still exists, in the order of the data. */
  let live: Column[] = [];
  let show: Show = "all";
  let loaded = "",
    wanted = "",
    closed = false,
    committing = false;
  const runsOf = new Map<string, Run[]>();
  const past: string[] = [];
  const future: string[] = [];
  /** The order of the columns, while one is dragged. */
  const order = new CSSStyleSheet();
  document.adoptedStyleSheets = [...document.adoptedStyleSheets, order];

  // ---- What the columns are ----

  const known = (side: Side) =>
    "branch" in side
      ? host.branches().includes(side.branch)
      : versions.some((v) => v.id === side.commit);
  const nameOf = (side: Side) => {
    if ("branch" in side) return side.branch;
    const version = versions.find((v) => v.id === side.commit);
    return version?.names[0] ?? version?.message ?? side.commit.slice(0, 8);
  };
  const title = (c: { at: Side; name?: string }) => c.name || nameOf(c.at);
  const finalTitle = () => table!.final.name || tr("Final text", "Texte final");
  const day = new Intl.DateTimeFormat(host.french ? "fr" : "en", {
    day: "numeric",
    month: "short",
    year: "numeric",
  });
  function about(side: Side, at?: Data["at"][number]) {
    if ("branch" in side)
      return [
        at?.uncommitted
          ? tr("with uncommitted edits", "avec des modifications non validées")
          : tr("latest version", "dernière version"),
      ];
    const version = versions.find((v) => v.id === side.commit);
    return [
      version?.branch ?? "",
      version ? day.format(version.time * 1000) : side.commit.slice(0, 8),
    ].filter(Boolean);
  }
  const letter = (c: Column) => {
    const mark = node("span", "initial", (title(c)[0] ?? "?").toUpperCase());
    mark.dataset.hue = String(c.hue % 6);
    mark.setAttribute("aria-hidden", "true");
    return mark;
  };
  const fresh = () => crypto.randomUUID().slice(0, 8);
  function hue() {
    const used = table?.columns.map((c) => c.hue) ?? [];
    for (let i = 0; ; i++) if (!used.includes(i)) return i;
  }
  /** A table that is useful at once: the start of the project beside what came of it. */
  function first(): Table {
    const all = host.branches();
    const source = all.includes("main") ? "main" : all[0];
    const others = all.filter((name) => name !== source).slice(0, 4);
    const columns: Column[] = [];
    const add = (at: Side) =>
      columns.push({ id: fresh(), at, hue: columns.length });
    const own = versions.filter((v) => v.branch === source);
    if (!others.length && own.length > 1) add({ commit: own[0].id });
    add({ branch: source });
    for (const branch of others) add({ branch });
    return {
      columns,
      final: { at: columns[0].at },
      picks: {},
      rows: {},
      whole: false,
      repeat: false,
      status: true,
      ending: true,
    };
  }
  /** What was kept can come from another version of DocGit. */
  function sound(kept: any): Table | undefined {
    if (!Array.isArray(kept?.columns) || !kept.final?.at) return;
    const table = { ...first(), ...kept } as Table;
    if (!table.picks || !table.rows || !table.columns.length) return;
    return table;
  }

  // ---- Reading and keeping ----

  let queue: Promise<void> = Promise.resolve();
  /** One thing after the other, so that no answer is about an older table. */
  function run(task: () => Promise<void>) {
    queue = queue.then(async () => {
      if (closed) return;
      alert.textContent = "";
      element.setAttribute("aria-busy", "true");
      try {
        await task();
      } catch (e) {
        alert.textContent = String(e instanceof Error ? e.message : e);
      } finally {
        element.removeAttribute("aria-busy");
      }
    });
    return queue;
  }
  const request = () => [
    ...live.map((c) => ({
      at: c.at,
      name: title(c),
      against: c.against ?? "source",
      links: c.links,
    })),
    { at: table!.final.at, name: finalTitle() },
  ];
  async function reload() {
    const now = wanted;
    versions = await host.versions();
    if (!table) {
      const { table: kept } = await host.run({ do: "arrange" });
      table = sound(kept);
      touched = !!table;
    }
    if (!table || !touched) table = first();
    if (table.before && !versions.some((v) => v.id === table!.before!.commit)) {
      // The commit of the final text was undone, so its choices come back.
      const { commit: _, ...before } = table.before;
      table = { ...table, ...before, before: undefined };
      void keep();
    }
    if (!known(table.final.at)) table.final.at = undefined as never;
    await compare();
    loaded = now;
  }
  async function compare(draw = true) {
    live = table!.columns.filter((c) => known(c.at));
    if (!live.length) {
      const names = table!;
      table = { ...first(), rows: names.rows };
      live = table.columns;
    }
    table!.final.at ??= live[0].at;
    const answer: Data = await host.run({ do: "table", columns: request() });
    if (closed) return;
    const unchanged = data?.token === answer.token;
    data = answer;
    await follow();
    if (draw || !unchanged) render();
  }
  /** Read the columns again after a change of what they are. */
  const again = () => run(compare);
  /** What a choice puts in the final text: the words that a person saw when choosing. */
  const said = (pick: Choice) =>
    "gone" in pick ? null : "text" in pick ? pick.text : pick.was;
  const pairOf = (row: Row, pick: Choice) =>
    [source(row)?.text ?? "", said(pick) ?? ""] as [string, string];
  /** Compare every choice with the source. */
  async function follow() {
    const pairs = new Map<string, [string, string]>();
    for (const row of data!.rows) {
      const pick = table!.picks[row.key];
      if (!pick || "gone" in pick) continue;
      const pair = pairOf(row, pick);
      if (!runsOf.has(pair.join("\0"))) pairs.set(pair.join("\0"), pair);
    }
    if (!pairs.size) return;
    const { runs } = await host.run({
      do: "words",
      pairs: [...pairs.values()],
    });
    [...pairs.keys()].forEach((key, i) => runsOf.set(key, runs[i]));
  }
  let saving: Promise<unknown> = Promise.resolve();
  function keep() {
    const now = JSON.parse(JSON.stringify(table));
    touched = true;
    saving = saving
      .then(() => host.run({ do: "arrange", table: now }))
      .catch((e) => (alert.textContent = String(e?.message ?? e)));
    return saving;
  }
  /** Every change goes through here, so that it can be undone. */
  function change(act: () => void) {
    past.push(JSON.stringify(table));
    if (past.length > 100) past.shift();
    future.length = 0;
    act();
    void keep();
    drawSteps();
  }
  function step(from: string[], to: string[]) {
    const next = from.pop();
    if (!next) return;
    to.push(JSON.stringify(table));
    table = JSON.parse(next);
    void keep();
    void again();
  }

  // ---- What a row says ----

  const last = () => data!.rows[0]?.cells.length - 1;
  const source = (row: Row) => row.cells[0];
  /** The text in the last column, `null` when there is none. */
  function ending(row: Row): string | null {
    const pick = table!.picks[row.key];
    if (!pick) return row.cells[last()]?.text ?? null;
    return said(pick);
  }
  function taken(row: Row, pick: Choice) {
    if (!("from" in pick)) return null;
    const at = live.findIndex((c) => c.id === pick.from);
    return at < 0 ? null : row.cells[at];
  }
  /** Whether any version says something else than the source. */
  const differs = (row: Row) =>
    row.cells.slice(1, -1).some((cell) => cell?.text !== source(row)?.text) ||
    (table!.ending && ending(row) !== (source(row)?.text ?? null));
  const disputed = (row: Row) =>
    row.cells.slice(1, -1).some((cell) => cell?.text !== source(row)?.text);
  function settled(row: Row) {
    const { status, done } = table!.rows[row.key] ?? {};
    if (status) return status === "green";
    return !!table!.picks[row.key] || !!done;
  }
  /** Rows under the same title, which has the first place. */
  function parts() {
    const all: Row[][] = [];
    for (const row of data!.rows) {
      if (row.title || !all.length) all.push([row]);
      else all.at(-1)!.push(row);
    }
    return all;
  }
  const wants = (row: Row) =>
    show === "all" ||
    (show === "changed" ? differs(row) : disputed(row) && !settled(row));

  // ---- Choices ----

  function take(row: Row, column: Column, from?: HTMLElement) {
    const at = live.indexOf(column);
    const cell = row.cells[at];
    const pick: Choice = cell
      ? { from: column.id, was: cell.text }
      : { gone: true };
    const now = table!.picks[row.key];
    // The same choice again takes it back.
    const back =
      now && "from" in now && now.from === column.id && now.was === cell?.text;
    change(() => {
      if (back) delete table!.picks[row.key];
      else table!.picks[row.key] = pick;
    });
    const to = () => cellOf(row.key, "final");
    const land = async () => {
      await follow();
      redraw(row);
      const target = to();
      if (!still() && target && !back)
        target.animate(
          {
            backgroundColor: [
              "color-mix(in srgb, var(--accent) 22%, transparent)",
              "transparent",
            ],
          },
          { duration: 700, easing: "ease-out" },
        );
    };
    say(
      back
        ? tr("Choice removed.", "Choix retiré.")
        : tr(
            `Taken from ${title(column)}.`,
            `Texte repris de ${title(column)}.`,
          ),
    );
    if (from && !back) fly(from, to());
    void land();
  }
  function chooseText(row: Row, text: string) {
    const clean = text.replace(/\r\n?/g, "\n").trim();
    const base = row.cells[last()]?.text ?? "";
    if (clean === base) delete table!.picks[row.key];
    else if (!clean) table!.picks[row.key] = { gone: true };
    else table!.picks[row.key] = { text: clean };
  }
  async function write(row: Row, text: string) {
    change(() => chooseText(row, text));
    await follow();
    redraw(row);
  }
  function mark(rows: Row[], next: About) {
    change(() => {
      for (const row of rows) {
        const all = { ...table!.rows[row.key], ...next };
        if (!all.status) delete all.status;
        if (!all.note) delete all.note;
        if (Object.keys(all).length) table!.rows[row.key] = all;
        else delete table!.rows[row.key];
      }
    });
    rows.forEach(redraw);
  }
  /** Use everything that a column says, apart from what is chosen already. */
  function takeAll(column: Column) {
    const at = live.indexOf(column);
    let count = 0;
    change(() => {
      for (const row of data!.rows) {
        const cell = row.cells[at];
        if (table!.picks[row.key] || cell?.text === row.cells[last()]?.text)
          continue;
        table!.picks[row.key] = cell
          ? { from: column.id, was: cell.text }
          : { gone: true };
        count++;
      }
    });
    say(
      tr(
        `${count} passages taken from ${title(column)}.`,
        `${count} passages repris de ${title(column)}.`,
      ),
    );
    render();
  }
  function align(column: Column, cell: Cell, to: string | null) {
    change(() => {
      (column.links ??= {})[cell.id] = to;
      // The passage that stood there makes room.
      const at = live.indexOf(column);
      const there = data!.rows.find((r) => r.key === to)?.cells[at];
      if (there && there.id !== cell.id) column.links[there.id] = null;
    });
    void again();
  }

  // ---- Columns ----

  const full = () =>
    tr(
      `A table has at most ${MOST} columns. Remove one first.`,
      `Un tableau a au plus ${MOST} colonnes. Retirez-en une d’abord.`,
    );
  /** Say what the reading of a file left out, until the person has seen it. */
  function tell(column: Column) {
    const close = iconButton("close", tr("Close", "Fermer"), () => {
      notes.replaceChildren();
      wrap.focus();
    });
    const lines = column.told!.map((text) => node("span", "", text));
    notes.replaceChildren(
      node("strong", "", title(column)),
      node(
        "div",
        "",
        ...lines,
        node(
          "span",
          "",
          tr(
            "The original file is kept.",
            "Le fichier d’origine est conservé.",
          ),
        ),
      ),
      close,
    );
    arrive(notes);
  }
  /** Point at a column that is there already. */
  function flash(column: Column) {
    const cells = seen(column.id);
    cells[0]?.scrollIntoView({ inline: "nearest", block: "nearest" });
    say(
      tr(
        `${title(column)} is in the table already.`,
        `${title(column)} est déjà dans le tableau.`,
      ),
    );
    if (still()) return;
    for (const cell of cells)
      cell.animate(
        {
          backgroundColor: [
            "color-mix(in srgb, var(--accent) 18%, transparent)",
            "transparent",
          ],
        },
        { duration: 900, easing: "ease-out" },
      );
  }
  function addColumn(at: Side, name?: string, place = table!.columns.length) {
    if (table!.columns.length >= MOST) {
      alert.textContent = full();
      return;
    }
    const column: Column = { id: fresh(), at, name, hue: hue() };
    change(() => table!.columns.splice(place, 0, column));
    void again().then(() => {
      const cells = seen(column.id);
      cells.forEach((cell, i) => arrive(cell, Math.min(i * 18, 200)));
      cells[0]?.scrollIntoView({
        inline: "nearest",
        block: "nearest",
        behavior: still() ? "auto" : "smooth",
      });
    });
  }
  function removeColumn(column: Column) {
    const at = live.indexOf(column);
    change(() => {
      // What was taken from it stays, as words.
      for (const row of data!.rows) {
        const pick = table!.picks[row.key];
        if (!pick || !("from" in pick) || pick.from !== column.id) continue;
        if (row.cells[at]?.fixed) delete table!.picks[row.key];
        else table!.picks[row.key] = { text: pick.was };
      }
      table!.columns = table!.columns.filter((c) => c !== column);
    });
    void again();
  }
  function moveColumn(column: Column, to: number) {
    const all = table!.columns;
    const from = all.indexOf(column);
    to = Math.max(0, Math.min(all.length - 1, to));
    if (from === to) return;
    const start = places();
    change(() => {
      all.splice(from, 1);
      all.splice(to, 0, column);
    });
    say(
      tr(
        `${title(column)}: column ${to + 1} of ${all.length}.`,
        `${title(column)} : colonne ${to + 1} sur ${all.length}.`,
      ),
    );
    return again().then(() => glide(start));
  }
  async function addFiles(files: File[], place?: number) {
    await run(async () => {
      for (const file of files) {
        if (table!.columns.length >= MOST) throw new Error(full());
        const commit = data!.at[0].commit;
        const { name, told, ...at } = await host.add(file, commit);
        versions = await host.versions();
        const known = table!.columns.find((c) => same(c.at, at as Side));
        if (known) {
          flash(known);
          continue;
        }
        const column: Column = {
          id: fresh(),
          at: at as Side,
          name,
          hue: hue(),
          ...(told.length ? { told } : {}),
        };
        if (told.length) tell(column);
        change(() =>
          table!.columns.splice(place ?? table!.columns.length, 0, column),
        );
      }
      await compare();
      const newest = table!.columns.at(place ?? -1);
      if (newest) seen(newest.id).forEach((cell) => arrive(cell));
    });
  }

  // ---- Movement ----

  /** The cells of a column that are in view, or near it. */
  function seen(column?: string) {
    const box = wrap.getBoundingClientRect();
    const all = [
      ...grid.querySelectorAll<HTMLElement>(
        column ? `[data-col="${column}"]` : "[data-col]",
      ),
    ];
    return all.filter((cell) => {
      const { top, bottom } = cell.parentElement!.getBoundingClientRect();
      return bottom > box.top - 40 && top < box.bottom + 40;
    });
  }
  const places = () =>
    new Map(
      [...grid.querySelectorAll<HTMLElement>(".boardHead [data-col]")].map(
        (head) => [head.dataset.col!, head.getBoundingClientRect().left],
      ),
    );
  /** The columns slide from where they were. */
  function glide(start: Map<string, number>, skip = "") {
    if (still()) return;
    const now = places();
    for (const cell of seen()) {
      const id = cell.dataset.col!;
      const by = (start.get(id) ?? now.get(id)!) - now.get(id)!;
      if (by && id !== skip) shift(cell, by);
    }
  }
  function lift(head: HTMLElement, column: Column) {
    drag(head, {
      ghost: () => {
        const copy = head.cloneNode(true) as HTMLElement;
        copy.style.width = head.offsetWidth + "px";
        copy.classList.add("carried");
        return copy;
      },
      start() {
        grid.classList.add("sorting");
        seen(column.id).forEach((cell) => cell.classList.add("lifted"));
      },
      move(x) {
        const heads = [
          ...grid.querySelectorAll<HTMLElement>(".boardHead [data-col]"),
        ].filter((h) => live.some((c) => c.id === h.dataset.col));
        const others = heads
          .filter((h) => h !== head)
          .sort(
            (a, b) =>
              a.getBoundingClientRect().left - b.getBoundingClientRect().left,
          );
        const to = others.filter((h) => {
          const { left, width } = h.getBoundingClientRect();
          return left + width / 2 < x;
        }).length;
        const ids = others.map((h) => h.dataset.col!);
        ids.splice(to, 0, column.id);
        if (ids.join() === grid.dataset.order) return;
        const start = places();
        grid.dataset.order = ids.join();
        order.replaceSync(
          ids
            .map((id, i) => `.board [data-col="${id}"]{order:${i + 1}}`)
            .join(""),
        );
        glide(start, column.id);
        scrollNear(x);
      },
      end(dropped) {
        const ids = grid.dataset.order?.split(",");
        delete grid.dataset.order;
        order.replaceSync("");
        grid.classList.remove("sorting");
        for (const cell of grid.querySelectorAll(".lifted"))
          cell.classList.remove("lifted");
        if (!dropped || !ids) return;
        // Columns whose version is gone keep their place behind the others.
        const next = [
          ...ids.map((id) => table!.columns.find((c) => c.id === id)!),
          ...table!.columns.filter((c) => !ids.includes(c.id)),
        ];
        if (next.every((c, i) => c === table!.columns[i])) return;
        change(() => (table!.columns = next));
        say(
          tr(
            `The source is ${title(next[0])}.`,
            `La source est ${title(next[0])}.`,
          ),
        );
        void again();
      },
    });
  }
  function scrollNear(x: number, y?: number) {
    const box = wrap.getBoundingClientRect();
    const near = (at: number, from: number, to: number) =>
      at < from + 50 ? -14 : at > to - 50 ? 14 : 0;
    wrap.scrollBy(
      near(x, box.left, box.right),
      y === undefined ? 0 : near(y, box.top + 60, box.bottom),
    );
  }
  /** A passage goes to the final text, or to another row of its column. */
  function carry(grip: HTMLElement, row: Row, column: Column, cell: Cell) {
    let target: HTMLElement | undefined;
    const aim = (next?: HTMLElement) => {
      if (target === next) return;
      target?.classList.remove("target");
      next?.classList.add("target");
      target = next;
    };
    drag(grip, {
      ghost: () => {
        const text = cell.text.replace(BREAK, " ").slice(0, 140);
        return node("div", "carried passage", letter(column), text);
      },
      start: () => grid.classList.add("placing"),
      move(x, y) {
        const at = document
          .elementFromPoint(x, y)
          ?.closest<HTMLElement>(".boardGrid [data-part]");
        const { part, key } = at?.dataset ?? {};
        const fits =
          part === "final" || (part === column.id && key !== row.key);
        aim(fits ? at! : undefined);
        scrollNear(x, y);
      },
      end(dropped) {
        const { part, key } = target?.dataset ?? {};
        aim();
        grid.classList.remove("placing");
        if (!dropped || !key) return;
        const to = data!.rows.find((r) => r.key === key)!;
        if (part !== "final") align(column, cell, key);
        else if (to === row) take(row, column);
        else void write(to, cell.text);
      },
    });
  }

  // ---- Drawing ----

  const say = (text: string) => (spoken.textContent = text);
  const cellOf = (key: string, part: string) =>
    grid.querySelector<HTMLElement>(
      `[data-key="${CSS.escape(key)}"][data-part="${part}"]`,
    );

  function words(cell: { text: string; runs?: Run[] }, hue?: number) {
    const p = node("p", "words");
    if (hue !== undefined) p.dataset.hue = String(hue % 6);
    for (const [kind, text] of cell.runs ?? [["same", cell.text] as Run]) {
      const clean = text.replace(BREAK, "\n");
      if (kind === "same" || !clean.trim()) {
        p.append(clean);
        continue;
      }
      // The marks hold the words, not the spaces around them.
      const [, before, inside, after] = /^(\s*)([^]*?)(\s*)$/.exec(clean)!;
      p.append(before, node(kind, "", inside), after);
    }
    return p;
  }
  const tag = (text: string, hint = "") => {
    const small = node("small", "tag", text);
    small.title = hint;
    return small;
  };

  function version(row: Row, column: Column, at: number) {
    const part = node("div", "part");
    part.dataset.key = row.key;
    part.dataset.part = column.id;
    part.classList.toggle("heading", !!row.title);
    part.tabIndex = -1;
    const cell = row.cells[at];
    const base =
      at === 0 || column.against === "none"
        ? undefined
        : row.cells[column.against === "previous" ? at - 1 : 0];
    if (!cell) {
      if (base)
        part.append(
          words({ text: "", runs: [["del", base.text]] }, column.hue),
        );
      else part.classList.add("empty");
    } else {
      if (cell.label) part.append(node("span", "label", cell.label));
      if (cell.same && !table!.repeat && !row.title) {
        part.classList.add("quiet");
        part.append(
          node(
            "p",
            "words",
            column.against === "previous"
              ? tr("Same as previous", "Identique à la précédente")
              : tr("Unchanged", "Sans changement"),
          ),
        );
      } else part.append(words(cell, column.hue));
      if (cell.styled)
        part.append(tag(tr("Formatting differs", "Mise en forme différente")));
      if (cell.moved && at)
        part.append(
          tag(
            tr("Moved", "Déplacé"),
            tr(
              "This passage is in another place in this version. The final text keeps its own order.",
              "Ce passage est à un autre endroit dans cette version. Le texte final garde son ordre.",
            ),
          ),
        );
    }
    const pick = table!.picks[row.key];
    if (
      table!.ending &&
      pick &&
      (("from" in pick && pick.from === column.id) ||
        ("gone" in pick && !cell && at))
    )
      part.classList.add("used");
    if (cell || base) part.append(hands(row, column, cell, at));
    return part;
  }
  /** What can be done with a passage. It shows under the mouse and with the focus. */
  function hands(row: Row, column: Column, cell: Cell | null, at: number) {
    const box = node("div", "hands");
    if (table!.ending) {
      const name = title(column);
      const use = button("use", [iconOf("right")], () =>
        take(row, column, box.parentElement!),
      );
      use.title = cell
        ? tr("Use in the final text", "Reprendre dans le texte final")
        : tr("Delete it there too", "Supprimer aussi du texte final");
      use.setAttribute("aria-label", `${use.title} · ${name}`);
      box.append(use);
    }
    if (!cell) return box;
    const grip = button("grip", [iconOf("grip")], () => {});
    grip.title = tr(
      "Drag to the final text, or to another row",
      "Glisser vers le texte final ou une autre ligne",
    );
    grip.setAttribute(
      "aria-label",
      tr("Place this passage", "Placer ce passage"),
    );
    carry(grip, row, column, cell);
    // The same without a mouse.
    if (at)
      grip.onclick = () => {
        const all = data!.rows;
        const i = all.indexOf(row);
        const near = (by: number) =>
          all[i + by] && (() => align(column, cell, all[i + by].key));
        menu(grip, [
          [
            tr("Align with the row above", "Aligner sur la ligne du dessus"),
            "up",
            near(-1),
          ],
          [
            tr("Align with the row below", "Aligner sur la ligne du dessous"),
            "down",
            near(1),
          ],
          [
            tr("Move to its own row", "Lui donner sa propre ligne"),
            "plus",
            source(row) ? () => align(column, cell, null) : undefined,
          ],
          [
            tr("Place automatically", "Placer automatiquement"),
            "again",
            column.links && cell.id in column.links
              ? () => {
                  change(() => delete column.links![cell.id]);
                  void again();
                }
              : undefined,
          ],
        ]);
      };
    box.append(grip);
    return box;
  }

  function finalPart(row: Row) {
    const part = node("div", "part final");
    part.dataset.key = row.key;
    part.dataset.part = "final";
    part.classList.toggle("heading", !!row.title);
    part.tabIndex = -1;
    const pick = table!.picks[row.key];
    const base = row.cells[last()];
    const start = source(row);
    let cell: { text: string; runs?: Run[]; fixed?: boolean } | null = base;
    let from: Column | undefined;
    if (pick && "gone" in pick) cell = null;
    else if (pick && "text" in pick)
      cell = {
        text: pick.text,
        runs: runsOf.get(pairOf(row, pick).join("\0")),
      };
    else if (pick && "from" in pick) {
      from = live.find((c) => c.id === pick.from);
      const now = taken(row, pick);
      cell = {
        text: pick.was,
        fixed: now?.fixed,
        runs: runsOf.get(pairOf(row, pick).join("\0")),
      };
      if (now?.text !== pick.was) part.classList.add("stale");
    }
    const open = !pick && disputed(row) && !settled(row);
    part.classList.toggle("undecided", open);
    part.classList.toggle("chosen", !!pick);
    if (base?.label && !pick) part.append(node("span", "label", base.label));
    const fixed = (pick ? cell?.fixed : base?.fixed) || (!cell && base?.fixed);
    let body: HTMLElement;
    if (cell) body = words(cell, from?.hue);
    else if (start && pick)
      body = words({ text: "", runs: [["del", start.text]] });
    else
      body = node(
        "p",
        "words none",
        tr("Not in the final text", "Absent du texte final"),
      );
    if (fixed) part.append(body);
    else {
      const text = cell?.text.replace(BREAK, "\n") ?? "";
      const writing = button("write", [body], () => edit(part, row, text));
      writing.title = tr(
        "Click to write. Press Enter to keep it, or Escape to cancel.",
        "Cliquez pour rédiger. Entrée garde le texte, Échap annule.",
      );
      writing.setAttribute(
        "aria-label",
        `${finalTitle()} · ${text || tr("No text", "Aucun texte")}`,
      );
      part.append(writing);
    }
    const proposal = proposals.get(row.key);
    if (proposal) {
      const changed = proposal.before !== rowState(row);
      part.append(
        node(
          "aside",
          "rowProposal",
          node(
            "strong",
            "",
            changed
              ? tr("Row changed. Review again.", "Ligne modifiée. À revoir.")
              : tr("Proposed text", "Texte proposé"),
          ),
          node("p", "", proposal.after),
          node("small", "", proposal.reason),
          button(
            "chip",
            [tr("Review proposals", "Examiner les propositions")],
            host.reviewRows,
          ),
        ),
      );
    }
    const foot = node("div", "chips");
    if (part.classList.contains("stale"))
      foot.append(
        tag(tr("Changed since you chose it", "Modifié depuis votre choix")),
        button(
          "chip",
          [tr("Use the new text", "Reprendre le nouveau texte")],
          () => take(row, from!),
        ),
      );
    if (open || pick) {
      // The same wording needs one button.
      const offered = new Set<string>();
      live.forEach((column, at) => {
        const text = row.cells[at]?.text;
        const mine = !!pick && "from" in pick && pick.from === column.id;
        if ((text === undefined && !start) || offered.has(text ?? "\0")) return;
        offered.add(text ?? "\0");
        const chip = button("chip", [letter(column)], () =>
          take(row, column, cellOf(row.key, column.id) ?? undefined),
        );
        chip.title = tr("Use ", "Reprendre ") + title(column);
        chip.setAttribute("aria-label", chip.title);
        chip.setAttribute("aria-pressed", String(mine));
        foot.append(chip);
      });
      if (pick)
        foot.append(
          iconButton(
            "back",
            tr("Remove the choice", "Retirer le choix"),
            () => {
              change(() => delete table!.picks[row.key]);
              redraw(row);
            },
          ),
        );
    }
    if (foot.childElementCount) part.append(foot);
    return part;
  }
  function edit(part: HTMLElement, row: Row, text: string) {
    const area = node("textarea");
    area.value = text;
    area.rows = 1;
    area.setAttribute("aria-label", finalTitle());
    const fit = () => {
      area.style.height = "auto";
      area.style.height = area.scrollHeight + "px";
    };
    area.oninput = fit;
    let over = false;
    const finish = async (keeps: boolean, focus: boolean) => {
      if (over) return;
      over = true;
      if (keeps && area.value.trim() !== text.trim())
        await write(row, area.value).catch(
          (e) => (alert.textContent = String(e?.message ?? e)),
        );
      else redraw(row);
      if (focus)
        cellOf(row.key, "final")?.querySelector<HTMLElement>(".write")?.focus();
    };
    area.onblur = () => void finish(true, false);
    area.onkeydown = (event) => {
      event.stopPropagation();
      if (event.isComposing) return;
      const enter = event.key === "Enter" && !event.shiftKey;
      if (!enter && event.key !== "Escape") return;
      event.preventDefault();
      void finish(enter, true);
    };
    part.classList.add("writing");
    part.replaceChildren(area);
    fit();
    area.focus();
  }

  const lightNames = (): Record<Light, string> => ({
    green: tr("Agreed", "Accord"),
    amber: tr("To discuss", "À discuter"),
    red: tr("To negotiate", "À négocier"),
  });
  function statusCell(rows: Row[]) {
    const cell = node("div", "cell state");
    cell.setAttribute("role", "cell");
    const [head] = rows;
    const all = new Set(rows.map((r) => table!.rows[r.key]?.status));
    const status = all.size === 1 ? [...all][0] : undefined;
    if (status) cell.dataset.light = status;
    const names = lightNames();
    const name = status
      ? names[status]
      : all.size > 1
        ? tr("Several", "Plusieurs")
        : tr("Status", "Statut");
    const pill = button("pill", [node("i"), node("span", "", name)], () =>
      menu(pill, [
        ...lights.map(
          (light) =>
            [
              names[light],
              "light " + light,
              () => mark(rows, { status: light }),
              status === light,
            ] as Item,
        ),
        [
          tr("No status", "Aucun statut"),
          "light",
          () => mark(rows, { status: undefined }),
          !status,
        ],
      ]),
    );
    pill.setAttribute("aria-haspopup", "menu");
    const note = node("textarea", "note");
    note.rows = 1;
    note.value = table!.rows[head.key]?.note ?? "";
    note.placeholder = tr("Note", "Note");
    note.setAttribute(
      "aria-label",
      tr("Note on this row", "Note sur cette ligne"),
    );
    note.onkeydown = (event) => {
      event.stopPropagation();
      if (
        event.key === "Escape" ||
        (event.key === "Enter" && !event.shiftKey)
      ) {
        event.preventDefault();
        note.blur();
      }
    };
    note.onchange = () => mark([head], { note: note.value.trim() });
    cell.append(pill, note);
    return cell;
  }

  function line(rows: Row[]) {
    const [head] = rows;
    const row = node("div", "line");
    row.setAttribute("role", "row");
    row.dataset.row = head.key;
    row.classList.toggle("titled", !!head.title && !table!.whole);
    row.classList.toggle(
      "open",
      rows.some((r) => disputed(r) && !settled(r)),
    );
    const number = node(
      "div",
      "cell number",
      String(data!.rows.indexOf(head) + 1),
    );
    number.setAttribute("role", "rowheader");
    row.append(number);
    const texts = head.cells.slice(0, live.length).map((cell) => cell?.text);
    // A title that all versions share stands once, across their columns.
    const band =
      !!head.title && !table!.whole && texts.every((t) => t === texts[0]);
    live.forEach((column, at) => {
      if (band && at) return;
      const cell = node("div", "cell");
      cell.setAttribute("role", "cell");
      if (band) {
        cell.classList.add("band");
        cell.setAttribute("aria-colspan", String(live.length));
        cell.append(version(head, column, at));
      } else {
        cell.dataset.col = column.id;
        cell.append(...rows.map((r) => version(r, column, at)));
      }
      row.append(cell);
    });
    if (live.length < 2) row.append(node("div", "cell slot"));
    if (table!.ending) {
      const cell = node("div", "cell last", ...rows.map(finalPart));
      cell.setAttribute("role", "cell");
      row.append(cell);
    }
    if (table!.status) row.append(statusCell(rows));
    return row;
  }
  /** The rows as they are drawn: one for each passage, or one for each article. */
  function groups() {
    if (!table!.whole)
      return parts().flatMap((part) => {
        const some = part.filter(wants);
        // A title stays above what is shown of its article.
        if (some.length && part[0].title && !some.includes(part[0]))
          some.unshift(part[0]);
        return some.map((row) => [row]);
      });
    return parts().filter((part) => part.some(wants));
  }
  function redraw(row: Row) {
    const group = groups().find((rows) => rows.includes(row));
    const old = [...grid.querySelectorAll<HTMLElement>(".line")].find((l) =>
      l.querySelector(`[data-key="${CSS.escape(row.key)}"]`),
    );
    if (old && group) old.replaceWith(line(group));
    // A row that the filter leaves out goes after a moment, so that the choice is seen.
    else if (old) {
      const all = parts().find((rows) => rows.includes(row))!;
      const now = line(table!.whole ? all : [row]);
      old.replaceWith(now);
      if (still()) render();
      else {
        now.animate(
          { opacity: [1, 1, 0], translate: ["0 0", "0 0", "24px 0"] },
          { duration: 900, easing: "ease-in" },
        ).onfinish = () => now.isConnected && render();
      }
    }
    drawBar();
  }

  function headCell(column: Column, at: number) {
    const head = node("div", "cell head");
    head.setAttribute("role", "columnheader");
    head.dataset.col = column.id;
    const role =
      at === 0
        ? tr("Source", "Source")
        : column.against === "previous"
          ? tr("vs previous", "vs précédente")
          : column.against === "none"
            ? tr("Not compared", "Non comparée")
            : "";
    const name = button(
      "headName",
      [
        letter(column),
        node(
          "span",
          "",
          node("strong", "", title(column)),
          node(
            "small",
            "",
            role ? node("b", "", role) : "",
            [
              "",
              ...(column.name ? [nameOf(column.at)] : []),
              ...about(column.at, data!.at[at]),
            ]
              .slice(role ? 0 : 1)
              .join(" · "),
          ),
        ),
        iconOf("down"),
      ],
      () => columnPanel(name, column),
    );
    name.setAttribute("aria-haspopup", "dialog");
    name.title = tr(
      "Choose the version. Drag to move the column.",
      "Choisir la version. Glissez pour déplacer la colonne.",
    );
    head.append(name);
    lift(head, column);
    // The same from the keyboard.
    name.onkeydown = (event) => {
      const by = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
      if (!by || !event.altKey) return;
      event.preventDefault();
      event.stopPropagation();
      void moveColumn(column, table!.columns.indexOf(column) + by)?.then(() =>
        grid
          .querySelector<HTMLElement>(`.head[data-col="${column.id}"] button`)
          ?.focus(),
      );
    };
    return head;
  }
  function render() {
    if (!data || !table) return;
    const [x, y] = [wrap.scrollLeft, wrap.scrollTop];
    const used = document.activeElement?.closest<HTMLElement>("[data-part]");
    const { key, part } = grid.contains(used ?? null) ? used!.dataset : {};
    const head = node("div", "line boardHead");
    head.setAttribute("role", "row");
    const corner = node("div", "cell head number", "№");
    corner.setAttribute("role", "columnheader");
    head.append(corner, ...live.map(headCell));
    if (live.length < 2) head.append(node("div", "cell head slot"));
    if (table.ending) {
      const name = button(
        "headName",
        [
          node("span", "initial seal", iconOf("check")),
          node(
            "span",
            "",
            node("strong", "", finalTitle()),
            node(
              "small",
              "",
              tr("starts from ", "part de ") + nameOf(table.final.at),
            ),
          ),
          iconOf("down"),
        ],
        () => finalPanel(name),
      );
      name.setAttribute("aria-haspopup", "dialog");
      const cell = node("div", "cell head last", name);
      cell.setAttribute("role", "columnheader");
      head.append(cell);
    }
    if (table.status) {
      const cell = node("div", "cell head state", tr("Status", "Statut"));
      cell.setAttribute("role", "columnheader");
      head.append(cell);
    }
    const alone = live.length < 2;
    const wide = [220, table.ending ? 270 : 0, table.status ? 150 : 0];
    const aside = 290;
    grid.style.setProperty(
      "--tracks",
      `44px repeat(${live.length}, minmax(${wide[0]}px, 1fr))` +
        // The invitation has a button, which is wider than a column can be.
        (alone ? ` minmax(${aside}px, 1.2fr)` : "") +
        (table.ending ? ` minmax(${wide[1]}px, 1.15fr)` : "") +
        (table.status ? ` ${wide[2]}px` : ""),
    );
    grid.style.minWidth =
      44 +
      live.length * wide[0] +
      (alone ? aside : 0) +
      wide[1] +
      wide[2] +
      "px";
    grid.style.setProperty("--span", String(live.length));
    grid.setAttribute("aria-rowcount", String(data.rows.length + 1));
    const all = groups();
    grid.replaceChildren(
      head,
      ...(alone ? [invitation()] : []),
      ...all.map(line),
    );
    // One version alone has nothing to say the same as.
    if (!all.length && !alone)
      grid.append(
        node(
          "p",
          "boardNone",
          show === "open"
            ? tr("Everything is settled.", "Tout est réglé.")
            : tr(
                "These versions say the same.",
                "Ces versions disent la même chose.",
              ),
        ),
      );
    drawBar();
    wrap.scrollTo(x, y);
    edge();
    if (key) cellOf(key, part!)?.focus({ preventScroll: true });
  }
  /** One column alone compares nothing. Say what can come beside it. */
  function invitation() {
    const box = node(
      "div",
      "boardInvite",
      node(
        "strong",
        "",
        tr("Put a version beside it", "Mettez une version à côté"),
      ),
      node(
        "p",
        "",
        tr(
          "Drop a Word or PDF file here, or choose a branch or an earlier commit.",
          "Déposez ici un fichier Word ou PDF, ou choisissez une branche ou un commit antérieur.",
        ),
      ),
    );
    const add = button(
      "prime",
      [iconOf("plus"), tr("Add a column", "Ajouter une colonne")],
      () => addPanel(add),
    );
    box.append(add);
    return node("div", "line boardAside", box);
  }
  /** The final text has a shadow only while something lies under it. */
  const edge = () =>
    wrap.classList.toggle(
      "under",
      wrap.scrollLeft + wrap.clientWidth < wrap.scrollWidth - 2,
    );
  wrap.addEventListener("scroll", edge, { passive: true });
  const sizes = new ResizeObserver(edge);
  sizes.observe(wrap);

  // ---- The bar ----

  const steps = {
    back: iconButton(
      "back",
      tr("Undo in the table", "Annuler dans le tableau"),
      () => step(past, future),
    ),
    again: iconButton(
      "redo",
      tr("Redo in the table", "Rétablir dans le tableau"),
      () => step(future, past),
    ),
  };
  function drawSteps() {
    steps.back.disabled = !past.length;
    steps.again.disabled = !future.length;
  }
  function pair(
    label: string,
    items: [string, string, boolean][],
    choose: (value: string) => void,
  ) {
    const box = node("div", "pair");
    box.setAttribute("role", "group");
    box.setAttribute("aria-label", label);
    for (const [value, text, on] of items) {
      const b = button("", [text], () => {
        for (const other of box.children as Iterable<HTMLElement>)
          other.setAttribute("aria-pressed", String(other === b));
        choose(value);
      });
      b.setAttribute("aria-pressed", String(on));
      box.append(b);
    }
    return box;
  }
  const rowsPart = node("span", "barPart");
  const showPart = node("span", "barPart");
  const jump = node("select");
  jump.setAttribute("aria-label", tr("Go to an article", "Aller à un article"));
  jump.onchange = () => {
    const row = grid.querySelector<HTMLElement>(
      `[data-row="${CSS.escape(jump.value)}"]`,
    );
    jump.selectedIndex = 0;
    if (!row) return;
    // Rows far from the view get their height a moment after they come near, so look again.
    const go = (tries: number) => {
      const head = grid.querySelector(".boardHead")!.getBoundingClientRect();
      const by = row.getBoundingClientRect().top - head.bottom;
      if (!tries) return;
      if (Math.abs(by) >= 1) wrap.scrollBy(0, by);
      requestAnimationFrame(() => go(tries - 1));
    };
    go(10);
    arrive(row);
  };
  const meter = node("span", "meter");
  meter.setAttribute("role", "img");
  const addButton = button(
    "plain",
    [iconOf("plus"), node("span", "", tr("Column", "Colonne"))],
    () => addPanel(addButton),
  );
  addButton.setAttribute(
    "aria-label",
    tr("Add a column", "Ajouter une colonne"),
  );
  addButton.setAttribute("aria-haspopup", "dialog");
  const viewButton = iconButton("sliders", tr("Display", "Affichage"), () => {
    const toggle = (what: "repeat" | "status" | "ending") => () => {
      change(() => (table![what] = !table![what]));
      render();
    };
    menu(viewButton, [
      [
        tr("Repeat unchanged text", "Répéter le texte inchangé"),
        "check",
        toggle("repeat"),
        table!.repeat,
      ],
      [
        tr("Final text", "Texte final"),
        "check",
        toggle("ending"),
        table!.ending,
      ],
      [
        tr("Status and notes", "Statut et notes"),
        "check",
        toggle("status"),
        table!.status,
      ],
      [
        tr("Start the table again", "Recommencer le tableau"),
        "again",
        () => {
          change(() => (table = first()));
          void again();
        },
      ],
    ]);
  });
  const outButton = button(
    "plain",
    [iconOf("out"), node("span", "", tr("Export", "Exporter"))],
    () =>
      menu(outButton, [
        [
          tr("Word table (.docx)", "Tableau Word (.docx)"),
          "page",
          () => send("docx"),
        ],
        [
          tr("PDF table (.pdf)", "Tableau PDF (.pdf)"),
          "page",
          () => send("pdf"),
        ],
      ]),
  );
  addButton.title = tr("Add a column", "Ajouter une colonne");
  outButton.title = tr("Export the table", "Exporter le tableau");
  outButton.setAttribute("aria-haspopup", "menu");
  outButton.setAttribute(
    "aria-label",
    tr("Export the table", "Exporter le tableau"),
  );
  const commitButton = button(
    "prime",
    [
      iconOf("commit"),
      node("span", "", tr("Commit final text", "Valider le texte final")),
    ],
    () => void commit(),
  );
  const tools = node(
    "div",
    "boardTools",
    // Two groups: what is shown, and what is done. In a small window each has its line.
    node("div", "", rowsPart, showPart, jump),
    node(
      "div",
      "",
      steps.back,
      steps.again,
      viewButton,
      outButton,
      addButton,
      meter,
      commitButton,
    ),
  );
  bar.append(tools);
  commitButton.setAttribute(
    "aria-label",
    tr("Commit final text", "Valider le texte final"),
  );
  function drawBar() {
    if (!data || !table) return;
    const rows = data.rows;
    if (!rowsPart.childElementCount)
      rowsPart.append(
        pair(
          tr("One row for each", "Une ligne par"),
          [
            ["", tr("Paragraphs", "Paragraphes"), !table.whole],
            ["whole", tr("Articles", "Articles"), table.whole],
          ],
          (value) => {
            change(() => (table!.whole = !!value));
            render();
            seen().forEach((cell) => arrive(cell));
          },
        ),
      );
    else
      [...rowsPart.firstElementChild!.children].forEach((b, i) =>
        b.setAttribute("aria-pressed", String(table!.whole === !!i)),
      );
    const all = rows.filter(disputed);
    const left = all.filter((row) => !settled(row)).length;
    if (!showPart.childElementCount)
      showPart.append(
        pair(
          tr("Rows to show", "Lignes affichées"),
          [
            ["all", tr("Everything", "Tout"), true],
            ["changed", tr("Differences", "Différences"), false],
            ["open", tr("To settle", "À régler"), false],
          ],
          (value) => {
            show = value as Show;
            render();
            seen().forEach((cell) => arrive(cell));
          },
        ),
      );
    const titles = rows.filter((row) => row.title);
    const wanted = titles.map((row) => row.key).join();
    if (jump.dataset.keys !== wanted) {
      jump.dataset.keys = wanted;
      jump.replaceChildren(
        new Option(tr("Go to…", "Aller à…"), ""),
        ...titles.map((row) => {
          const cell = row.cells.find(Boolean)!;
          const text = [cell.label, cell.text].filter(Boolean).join(" ");
          return new Option(text.slice(0, 70), row.key);
        }),
      );
    }
    jump.hidden = !titles.length;
    meter.hidden = !all.length;
    const settledNow = all.length - left;
    const text = tr(
      `${settledNow} of ${all.length} settled`,
      `${settledNow} sur ${all.length} réglés`,
    );
    if (meter.dataset.text !== text) {
      meter.dataset.text = text;
      meter.setAttribute("aria-label", text);
      meter.title = text;
      const fill = node("i");
      if (!meter.firstElementChild)
        meter.append(node("b", "", fill), node("span"), node("small"));
      meter.children[1].textContent = `${settledNow}/${all.length}`;
      meter.children[2].textContent = tr("settled", "réglés");
      meter
        .querySelector<HTMLElement>("i")!
        .style.setProperty("--part", String(settledNow / (all.length || 1)));
    }
    const picks = chosen().length;
    commitButton.hidden = !table.ending;
    commitButton.disabled = !picks;
    // It takes its colour when there is something to commit.
    commitButton.className = picks ? "prime" : "plain";
    commitButton.title = picks
      ? ""
      : tr(
          "Choose or write a passage in the final text first.",
          "Choisissez ou rédigez d’abord un passage du texte final.",
        );
    drawSteps();
  }
  const chosen = () => data!.rows.filter((row) => table!.picks[row.key]);

  // ---- Panels and menus ----

  type Item = [
    label: string,
    icon: string,
    act: (() => void) | undefined,
    on?: boolean,
  ];
  let sheet: HTMLElement | undefined;
  function hang(from: HTMLElement, box: HTMLElement) {
    sheet?.remove();
    sheet = box;
    box.popover = "auto";
    box.classList.add("glass", "hung");
    element.append(box);
    from.setAttribute("aria-expanded", "true");
    box.addEventListener("toggle", (event) => {
      if ((event as ToggleEvent).newState !== "closed") return;
      from.removeAttribute("aria-expanded");
      const inside = box.contains(document.activeElement);
      box.remove();
      if (sheet === box) sheet = undefined;
      if (inside && from.isConnected) from.focus();
    });
    box.showPopover();
    const at = from.getBoundingClientRect();
    const left = Math.min(at.left, innerWidth - box.offsetWidth - 10);
    const below = innerHeight - at.bottom - 16;
    const above = below < Math.min(box.scrollHeight, 220);
    box.style.left = Math.max(10, left) + "px";
    if (above) box.style.bottom = innerHeight - at.top + 6 + "px";
    else box.style.top = at.bottom + 6 + "px";
    box.style.maxHeight = Math.max(160, above ? at.top - 16 : below) + "px";
  }
  const shut = () => sheet?.hidePopover();
  function menu(from: HTMLElement, items: Item[]) {
    const box = node("div", "menu");
    box.setAttribute("role", "menu");
    for (const [label, icon, act, on] of items) {
      const image = icon.startsWith("light")
        ? node("i", icon)
        : icon === "check" && !on
          ? node("span", "ic")
          : iconOf(icon);
      const b = button("", [image, label], () => {
        shut();
        act?.();
      });
      b.setAttribute("role", on === undefined ? "menuitem" : "menuitemradio");
      if (icon === "check") b.setAttribute("role", "menuitemcheckbox");
      if (on !== undefined) b.setAttribute("aria-checked", String(on));
      b.disabled = !act;
      box.append(b);
    }
    arrows(box, "button:enabled");
    hang(from, box);
    box.querySelector<HTMLElement>("button:enabled")?.focus();
  }
  function arrows(box: HTMLElement, what: string) {
    box.addEventListener("keydown", (event) => {
      const by = { ArrowDown: 1, ArrowUp: -1 }[event.key];
      if (!by) return;
      const all = [...box.querySelectorAll<HTMLElement>(what)];
      const at = all.indexOf(document.activeElement as HTMLElement);
      event.preventDefault();
      event.stopPropagation();
      all.at((at + by) % all.length)?.focus();
    });
  }
  /** Any version of the project, or a file from outside. */
  function picker(
    current: Side | undefined,
    choose: (at: Side) => void,
    files = true,
  ) {
    const box = node("div", "picker");
    const search = node("input");
    search.type = "search";
    search.placeholder = tr(
      "Find a branch, a tag or a commit",
      "Chercher une branche, une étiquette ou un commit",
    );
    search.setAttribute("aria-label", search.placeholder);
    const list = node("div", "versions");
    const draw = () => {
      const asked = search.value.trim().toLocaleLowerCase();
      const fits = (...texts: string[]) =>
        texts.some((t) => t.toLocaleLowerCase().includes(asked));
      const entry = (at: Side, icon: string, name: string, more: string) => {
        const b = button(
          "",
          [
            iconOf(icon),
            node(
              "span",
              "",
              node("strong", "", name),
              ...(more ? [node("small", "", more)] : []),
            ),
          ],
          () => {
            shut();
            choose(at);
          },
        );
        if (current && same(at, current))
          b.setAttribute("aria-current", "true");
        return b;
      };
      const branches = host
        .branches()
        .filter((name) => fits(name))
        .map((branch) => entry({ branch }, "branch", branch, ""));
      const commits = [...versions]
        .reverse()
        .filter((v) => fits(v.message, v.who, v.branch, v.id, ...v.names));
      const some = commits.slice(0, asked ? 60 : 12);
      list.replaceChildren(
        ...(branches.length
          ? [
              node(
                "h4",
                "",
                tr("Branches, latest version", "Branches, dernière version"),
              ),
              ...branches,
            ]
          : []),
        ...(some.length
          ? [
              node("h4", "", tr("Commits", "Commits")),
              ...some.map((v) =>
                entry(
                  { commit: v.id },
                  v.names.length ? "tag" : "commit",
                  [...v.names, v.message].join(" · "),
                  [v.branch, v.who, day.format(v.time * 1000)].join(" · "),
                ),
              ),
            ]
          : []),
      );
      if (commits.length > some.length)
        list.append(
          node(
            "small",
            "more",
            tr(
              `${commits.length - some.length} more. Search to find them.`,
              `${commits.length - some.length} de plus. Cherchez pour les trouver.`,
            ),
          ),
        );
      if (!list.childElementCount)
        list.append(
          node("small", "more", tr("Nothing found.", "Aucun résultat.")),
        );
    };
    search.oninput = draw;
    search.onkeydown = (event) => {
      if (event.key !== "Enter") return;
      event.preventDefault();
      list.querySelector("button")?.click();
    };
    draw();
    box.append(search);
    if (files)
      box.append(
        button(
          "fromFile",
          [
            iconOf("into"),
            node(
              "span",
              "",
              node("strong", "", tr("Add a file…", "Ajouter un fichier…")),
              node(
                "small",
                "",
                tr(
                  "Word, PDF, Writer… or drop it on the table",
                  "Word, PDF, Writer… ou déposez-le sur le tableau",
                ),
              ),
            ),
          ],
          () => {
            shut();
            host.chooseFiles((files) => void addFiles(files));
          },
        ),
      );
    box.append(list);
    arrows(box, "input, button");
    return { box, search };
  }
  function panel(label: string) {
    const box = node("div", "boardPanel");
    box.setAttribute("role", "dialog");
    box.setAttribute("aria-label", label);
    return box;
  }
  function addPanel(from: HTMLElement) {
    const box = panel(tr("Add a column", "Ajouter une colonne"));
    const { box: list, search } = picker(undefined, (at) => addColumn(at));
    box.append(list);
    hang(from, box);
    search.focus();
  }
  function nameField(
    value: string,
    usual: string,
    rename: (name?: string) => void,
  ) {
    const input = node("input");
    input.value = value;
    input.placeholder = usual;
    input.maxLength = 60;
    const label = node(
      "label",
      "",
      node("span", "", tr("Column name", "Nom de la colonne")),
      input,
    );
    input.onchange = () => {
      const name = input.value.trim();
      change(() => rename(name && name !== usual ? name : undefined));
      render();
    };
    input.onkeydown = (event) => {
      if (event.key === "Enter" && !event.isComposing) shut();
    };
    return label;
  }
  function columnPanel(from: HTMLElement, column: Column) {
    const at = table!.columns.indexOf(column);
    const box = panel(title(column));
    box.append(
      nameField(
        title(column),
        nameOf(column.at),
        (name) => (column.name = name),
      ),
      ...(column.told ?? []).map((text) => node("p", "hint", text)),
    );
    if (at)
      box.append(
        node("span", "caption", tr("Compared with", "Comparée à")),
        pair(
          tr("Compared with", "Comparée à"),
          (
            [
              ["source", tr("Source", "La source")],
              ["previous", tr("Previous", "La précédente")],
              ["none", tr("Nothing", "Rien")],
            ] as [Against, string][]
          ).map(([value, text]) => [
            value,
            text,
            (column.against ?? "source") === value,
          ]),
          (value) => {
            change(() => (column.against = value as Against));
            void again();
          },
        ),
      );
    box.append(
      node("span", "caption", tr("Version shown", "Version affichée")),
    );
    const { box: list } = picker(column.at, (side) => {
      if (same(side, column.at)) return;
      change(() => {
        // What was taken from the other version stays, as words.
        for (const row of data!.rows) {
          const pick = table!.picks[row.key];
          if (!pick || !("from" in pick) || pick.from !== column.id) continue;
          if (taken(row, pick)?.fixed) delete table!.picks[row.key];
          else table!.picks[row.key] = { text: pick.was };
        }
        column.at = side;
        column.links = column.told = undefined;
      });
      void again().then(() => seen(column.id).forEach((cell) => arrive(cell)));
    });
    box.append(list);
    const tools = node("div", "panelTools");
    const tool = (icon: string, text: string, act: () => void, off = false) => {
      const b = button("", [iconOf(icon), text], () => {
        shut();
        act();
      });
      b.disabled = off;
      tools.append(b);
    };
    if (at)
      tool(
        "left",
        tr("Make it the source", "En faire la source"),
        () => void moveColumn(column, 0),
      );
    if (table!.ending)
      tool(
        "down-to",
        tr("Use the whole column", "Reprendre toute la colonne"),
        () => takeAll(column),
      );
    tool(
      "close",
      tr("Remove", "Retirer"),
      () => removeColumn(column),
      table!.columns.length < 2,
    );
    box.append(tools);
    hang(from, box);
  }
  function finalPanel(from: HTMLElement) {
    const box = panel(finalTitle());
    box.append(
      nameField(
        finalTitle(),
        tr("Final text", "Texte final"),
        (name) => (table!.final.name = name),
      ),
    );
    const tools = node("div", "panelTools");
    const clear = button(
      "plain",
      [iconOf("back"), tr("Clear all choices", "Effacer tous les choix")],
      () => {
        shut();
        change(() => (table!.picks = {}));
        render();
      },
    );
    clear.disabled = !chosen().length;
    tools.append(clear);
    box.append(
      tools,
      node("span", "caption", tr("Start from", "Partir de")),
      node(
        "p",
        "hint",
        tr(
          "Passages you do not change stay as in this version.",
          "Les passages que vous ne changez pas restent comme dans cette version.",
        ),
      ),
    );
    const { box: list } = picker(
      table!.final.at,
      (at) => {
        change(() => (table!.final.at = at));
        void again();
      },
      false,
    );
    box.append(list);
    hang(from, box);
  }

  // ---- The results ----

  function result() {
    const picks: Record<string, object> = {};
    for (const row of data!.rows) {
      const pick = table!.picks[row.key];
      if (!pick) continue;
      if (!("from" in pick)) picks[row.key] = pick;
      else {
        const at = live.findIndex((c) => c.id === pick.from);
        // Only the words that the person saw go into the text.
        picks[row.key] =
          at >= 0 && row.cells[at]?.text === pick.was
            ? { from: at }
            : { text: pick.was };
      }
    }
    return picks;
  }
  async function send(format: "docx" | "pdf") {
    await run(async () => {
      const columns = request().slice(0, table!.ending ? undefined : -1);
      const rows = groups().flat();
      await host.export(format, {
        columns,
        final: table!.ending,
        picks: result(),
        rows: table!.rows,
        ...(show === "all" ? {} : { keys: rows.map((row) => row.key) }),
        whole: table!.whole,
        repeat: table!.repeat,
        status: table!.status,
        marking: document.documentElement.dataset.marking ?? "colours",
        fr: host.french,
      });
    });
  }
  function summary() {
    const from = new Map<string, number>();
    let [written, gone] = [0, 0];
    for (const row of chosen()) {
      const pick = table!.picks[row.key];
      if ("from" in pick) {
        const column = live.find((c) => c.id === pick.from);
        const name = column ? title(column) : "";
        from.set(name, (from.get(name) ?? 0) + 1);
      } else if ("gone" in pick) gone++;
      else written++;
    }
    const lines = [...from].map(([name, n]) =>
      tr(`${n} from ${name}`, `${n} de ${name}`),
    );
    if (written)
      lines.push(
        tr(
          `${written} written here`,
          `${written} ${written > 1 ? "rédigés" : "rédigé"} ici`,
        ),
      );
    if (gone)
      lines.push(
        tr(`${gone} deleted`, `${gone} ${gone > 1 ? "supprimés" : "supprimé"}`),
      );
    return lines;
  }
  async function commit() {
    if (committing || !data || !chosen().length) return;
    committing = true;
    await queue;
    const lines = summary();
    const { final } = table!;
    const own = "branch" in final.at ? final.at.branch : undefined;
    // A source stays as it is unless a person says otherwise.
    const apart = !own || live.some((c) => same(c.at, final.at));
    let name = tr("compromise", "compromis");
    for (let n = 2; host.branches().includes(name); n++)
      name = `${tr("compromise", "compromis")}-${n}`;
    const at = data.at;
    const branch = await host.commit(
      {
        branch: own,
        name: apart ? name : "",
        message: `${tr("Final text", "Texte final")} · ${lines.join(", ")}`,
      },
      lines,
      {
        do: "settle",
        columns: request(),
        token: data.token,
        picks: result(),
      },
    );
    committing = false;
    if (!branch) return;
    const rows = chosen();
    const { columns, picks, rows: notes } = JSON.parse(JSON.stringify(table));
    for (const row of rows)
      table!.rows[row.key] = { ...table!.rows[row.key], done: true };
    // A column on the same branch keeps the version that was compared.
    live.forEach((column, i) => {
      if ("branch" in column.at && column.at.branch === branch) {
        column.name ??= branch;
        column.at = { commit: at[i].commit };
      }
    });
    table!.final = { ...final, at: { branch } };
    table!.picks = {};
    past.length = future.length = 0;
    await run(reload);
    const commit = data!.at[last()].commit;
    table!.before = { columns, final, picks, rows: notes, commit };
    await keep();
    done(commitButton);
    say(tr(`Committed on ${branch}.`, `Validé sur ${branch}.`));
  }

  // ---- The keyboard, and files from outside ----

  element.onkeydown = (event) => {
    const at = event.target as HTMLElement;
    const field = at.matches("input, textarea, select");
    // It closes what is open here before it leaves the table.
    if (event.key === "Escape" && sheet) event.stopPropagation();
    if (field) return;
    if ((event.metaKey || event.ctrlKey) && !event.altKey) {
      const key = event.key.toLowerCase();
      const redo = key === "y" || (key === "z" && event.shiftKey);
      if (!redo && key !== "z") return;
      const [from, to] = redo ? [future, past] : [past, future];
      // Without a step of its own, the table leaves the keys to the project.
      if (!from.length) return;
      event.preventDefault();
      event.stopPropagation();
      return step(from, to);
    }
    const cell = at.closest<HTMLElement>("[data-part]");
    if (!cell || !grid.contains(cell) || event.altKey) return;
    const row = data!.rows.find((r) => r.key === cell.dataset.key)!;
    const names = [
      ...live.map((c) => c.id),
      ...(table!.ending ? ["final"] : []),
    ];
    if (event.key === "Enter" && at === cell) {
      event.preventDefault();
      const column = live.find((c) => c.id === cell.dataset.part);
      if (column && table!.ending) take(row, column, cell);
      else cell.querySelector<HTMLElement>(".write")?.click();
      return;
    }
    const [dx, dy] = {
      ArrowLeft: [-1, 0],
      ArrowRight: [1, 0],
      ArrowUp: [0, -1],
      ArrowDown: [0, 1],
    }[event.key] ?? [0, 0];
    if (!dx && !dy) return;
    event.preventDefault();
    const shown = [...grid.querySelectorAll<HTMLElement>("[data-part]")];
    if (dy) {
      const own = shown.filter((c) => c.dataset.part === cell.dataset.part);
      own[own.indexOf(cell) + dy]?.focus();
    } else {
      const next = names[names.indexOf(cell.dataset.part!) + dx];
      if (next) cellOf(row.key, next)?.focus();
    }
  };
  // The first cell can be reached with the tab key, then the arrows go on from there.
  wrap.tabIndex = 0;
  wrap.setAttribute("role", "group");
  wrap.setAttribute(
    "aria-label",
    tr(
      "Rows. Arrow keys move, Enter uses a passage or writes.",
      "Lignes. Les flèches déplacent, Entrée reprend un passage ou permet de rédiger.",
    ),
  );
  wrap.onkeydown = (event) => {
    if (event.target !== wrap || event.key !== "ArrowDown") return;
    event.preventDefault();
    event.stopPropagation();
    const box = wrap.getBoundingClientRect();
    [...grid.querySelectorAll<HTMLElement>("[data-part]")]
      .find((c) => c.getBoundingClientRect().top > box.top + 40)
      ?.focus();
  };
  let over = 0;
  const files = (event: DragEvent) =>
    !!event.dataTransfer?.types.includes("Files");
  element.ondragenter = (event) => {
    if (!files(event)) return;
    over++;
    element.classList.add("receiving");
  };
  element.ondragleave = (event) => {
    if (files(event) && --over <= 0) {
      over = 0;
      element.classList.remove("receiving");
    }
  };
  element.ondrop = (event) => {
    if (!files(event)) return;
    over = 0;
    element.classList.remove("receiving");
    const all = Array.from(event.dataTransfer!.files);
    // A project is opened as anywhere else.
    if (all.some((file) => /\.docgit$/i.test(file.name)) || !data) return;
    event.preventDefault();
    event.stopPropagation();
    void addFiles(all);
  };

  // An agent sees a row as it was read. A change to another row does not
  // invalidate its choice. Tokens are local to this open comparison.
  let proposals = new Map<string, RowProposal>();
  const seenRows = new Map<string, { token: string; state: string }>();
  const rowState = (row: Row) =>
    JSON.stringify([
      live.map((c) => c.at),
      table!.final.at,
      row.revision,
      row.cells.map((c) => c?.moved),
      table!.picks[row.key],
      table!.rows[row.key],
    ]);
  async function agent(args: {
    from?: number;
    order?: string[];
    row?: string;
    token?: string;
    text?: string;
    reason?: string;
    draft?: boolean;
    applyRows?: RowProposal[];
    allowed?: () => boolean;
  }) {
    let result: unknown;
    await run(async () => {
      await saving;
      if (!table) await reload();
      else await compare(false);
      if (!data || !table || closed) return;
      if (args.applyRows) {
        const selected = args.applyRows.filter((p) => !p.skip);
        if (!selected.length || !args.allowed?.()) return;
        const choices: { row: Row; text: string }[] = [];
        for (const p of selected) {
          const row = data.rows.find((r) => r.key === p.row);
          p.changed =
            !row || row.cells[last()]?.fixed || rowState(row) !== p.before;
          if (row && !p.changed) choices.push({ row, text: p.after });
        }
        // Validate the entire selection before taking the one undo snapshot.
        if (choices.length !== selected.length) return;
        change(() => choices.forEach(({ row, text }) => chooseText(row, text)));
        await follow();
        render();
        result = { chosen: true, committed: false };
      } else if (args.order) {
        const order = args.order;
        if (
          order.length !== live.length ||
          live.length !== table.columns.length ||
          order[0] !== live[0]?.id ||
          new Set(order).size !== live.length ||
          live.some((c) => !order.includes(c.id))
        )
          return;
        change(() => {
          table!.columns = order.map((id) => live.find((c) => c.id === id)!);
        });
        await compare();
        result = { arranged: true };
      } else if (args.row !== undefined) {
        const row = data.rows.find((r) => r.key === args.row);
        const seen = seenRows.get(args.row);
        if (
          !row ||
          !seen ||
          seen.token !== args.token ||
          seen.state !== rowState(row) ||
          row.cells[last()]?.fixed ||
          !args.text?.trim() ||
          !args.reason?.trim()
        )
          return;
        if (args.draft) {
          result = {
            row: row.key,
            before: seen.state,
            words: ending(row) ?? "",
            after: args.text.trim(),
            reason: args.reason,
          } satisfies RowProposal;
          return;
        }
        await write(row, args.text);
        result = { chosen: true, committed: false };
      } else {
        const from = Math.max(0, args.from ?? 0);
        const rows = data.rows.slice(from, from + 10).map((row) => {
          const state = rowState(row);
          const old = seenRows.get(row.key);
          const token = old?.state === state ? old.token : crypto.randomUUID();
          seenRows.set(row.key, { token, state });
          return {
            row: row.key,
            token,
            cells: row.cells.map((c) => c?.text ?? null),
            choice: table!.picks[row.key],
            ...table!.rows[row.key],
          };
        });
        result = {
          columns: live.map((c) => ({ id: c.id, name: title(c) })),
          final: finalTitle(),
          rows,
          next:
            from + rows.length < data.rows.length ? from + rows.length : null,
        };
      }
    });
    return result;
  }

  return {
    element,
    agent,
    preview(rows: RowProposal[]) {
      if (!proposals.size && !rows.length) return;
      const previous = proposals;
      proposals = new Map(
        rows.filter((p) => !p.skip).map((p) => [p.row, structuredClone(p)]),
      );
      if (!data || closed) return;
      for (const row of data.rows) {
        const old = previous.get(row.key),
          next = proposals.get(row.key);
        if (old === next || JSON.stringify(old) === JSON.stringify(next))
          continue;
        const cell = cellOf(row.key, "final");
        if (cell && !cell.querySelector("textarea"))
          cell.replaceWith(finalPart(row));
      }
    },
    /** The project is now in this state. */
    refresh(state: string) {
      if (wanted === state) return;
      wanted = state;
      void run(async () => {
        if (loaded !== wanted) await reload();
      });
    },
    renamed(from: string, to: string) {
      if (!table) return;
      for (const c of [...table.columns, table.final])
        if ("branch" in c.at && c.at.branch === from) c.at = { branch: to };
      void keep();
    },
    /** Another part of the app asks for this version here. */
    put(at: Side) {
      void run(async () => {
        if (loaded !== wanted) await reload();
      }).then(() => {
        const known = live.find((c) => same(c.at, at));
        if (known) flash(known);
        else if (table) addColumn(at);
      });
    },
    addFiles: (files: File[]) => addFiles(files),
    /** A branch of the sidebar is dragged here. */
    offer(name: string, x: number, y: number, dropped: boolean) {
      const inside = !!document.elementFromPoint(x, y)?.closest(".board");
      element.classList.toggle("receiving", inside && !dropped);
      if (inside && dropped) addColumn({ branch: name });
      return inside;
    },
    close() {
      closed = true;
      shut();
      sizes.disconnect();
      document.adoptedStyleSheets = document.adoptedStyleSheets.filter(
        (s) => s !== order,
      );
      element.remove();
    },
  };
}
