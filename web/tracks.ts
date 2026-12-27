// Draws the history as a railway map. The core has already decided what is on which line.
import { still } from "./motion.js";

export type Line = {
  name: string;
  live: boolean;
  /** The station the branch points at. */
  head: number | null;
  uncommitted: boolean;
};
export type Station = {
  id: string;
  line: number;
  message: string;
  author: string;
  who: string;
  time: number;
  tags: string[];
  parents: string[];
  /** The name of the document this commit brought, and the commit it started from. */
  file?: string;
  from?: string | null;
};
type Link = { from: number; to: number; start: boolean; track: number };
export type History = { lines: Line[]; stations: Station[]; links: Link[] };
/** What a station shows. `key` is a commit, or `=` and the branch of a working copy. */
export type Label = { title: string; notes: string[]; spoken: string };

const WIDTH = 120; // room for a label
const ROW = 84;
const CURVE = 9;
const GAP = 7; // between two lines that turn off at the same station
const hue = (line: number) => "k" + (line === 0 ? 0 : ((line - 1) % 5) + 1);

/** The working copies to draw: the current branch, unsettled ones, and branches without a commit. */
export function workingCopies(history: History, current: string) {
  const used = new Set(history.stations.map((station) => station.line));
  return history.lines
    .map((line, row) => ({ ...line, row }))
    .filter(
      (line) =>
        line.live &&
        (line.uncommitted || line.name === current || !used.has(line.row)),
    )
    .sort((a, b) => Number(a.name === current) - Number(b.name === current));
}

/** What each map showed last: its drawing and its stops. */
const drawn = new WeakMap<Element, { drawing: string; keys: Set<string> }>();

/** The lines run to the new stops, and each stop appears as they reach it. */
function travel(
  parts: { rail: HTMLElement; list: HTMLElement },
  svg: Element,
  X: number[],
  added: number[],
  whole: boolean,
) {
  const map = parts.rail.parentElement!;
  const width = parts.rail.offsetWidth;
  if (!width || !svg.isConnected) return;
  const start = whole ? map.scrollLeft : Math.min(...added.map((i) => X[i]));
  const from = whole ? start : Math.max(0, start - WIDTH);
  const to = Math.min(width, Math.max(start, map.scrollLeft) + map.clientWidth);
  const duration = whole ? 700 : 520;
  // Room above and below, for the bridges between lines.
  const cut = (x: number) => `inset(-20px ${width - x}px -20px 0)`;
  svg.animate(
    { clipPath: [cut(from), cut(to)] },
    { duration, easing: "cubic-bezier(0.4, 0, 0.3, 1)" },
  );
  for (const i of added) {
    if (X[i] < from - WIDTH || X[i] > to) continue;
    const delay = duration * 0.75 * ((X[i] - from) / (to - from || 1));
    parts.list.children[i]?.firstElementChild?.animate(
      { opacity: [0, 1], translate: ["0 6px", "0 0"] },
      {
        duration: 260,
        delay: Math.max(0, delay),
        easing: "ease-out",
        fill: "backwards",
      },
    );
  }
}

export function drawTracks(
  parts: { names: HTMLElement; rail: HTMLElement; list: HTMLElement },
  history: History,
  current: string,
  selected: string,
  label: (key: string) => Label,
  choose: (key: string) => void,
) {
  const { lines, stations } = history;
  const copies = workingCopies(history, current);
  const stops = [
    ...stations.map((station) => ({ key: station.id, line: station.line })),
    ...copies.map((copy) => ({ key: "=" + copy.name, line: copy.row })),
  ];
  const last = lines.map(() => -1);
  stations.forEach((station, i) => (last[station.line] = i));

  // A working copy hangs on the commit its branch points at, often on its own line.
  const into: Link[][] = stops.map(() => []);
  const tracks = lines.map(() => 0);
  function connect(link: Link) {
    into[link.to].push(link);
    const row = stations[link.from].line;
    tracks[row] = Math.max(tracks[row], link.track);
  }
  history.links.forEach(connect);
  copies.forEach((copy, i) => {
    const from = copy.head!;
    if (from === last[copy.row]) return;
    const line = stations[from].line;
    const track = from === last[line] ? 0 : tracks[line] + 1;
    connect({ from, to: stations.length + i, start: true, track });
  });

  let x = 24 - WIDTH;
  const X = into.map(
    (list) => (x += WIDTH + 14 + Math.max(1, list.length) * GAP),
  );
  // Links that run beside a line need room above it.
  let y = 0;
  const Y = lines.map((_, row) => {
    y += (row ? ROW : 26) + Math.max(0, tracks[row] - 2) * 6;
    return y;
  });

  const ends = lines.map(() => [Infinity, -Infinity]);
  const grow = (row: number, at: number) => {
    ends[row][0] = Math.min(ends[row][0], at);
    ends[row][1] = Math.max(ends[row][1], at);
  };
  stations.forEach((station, i) => grow(station.line, X[i]));
  const rails: [string, string][] = [];
  const turns: [string, string][] = [];
  const cuts: [string, string][] = [];
  into.forEach((list, to) => {
    const row = stops[to].line;
    const live = to >= stations.length;
    const parent = (link: Link) => stations[link.from].line;
    // The nearest line turns first, so lines do not cross just before a station.
    const near = (link: Link) => Math.abs(parent(link) - row);
    [...list]
      .sort((a, b) => near(a) - near(b))
      .forEach((link, rank) => {
        const m = X[to] - 14 - (list.length - 1 - rank) * GAP;
        const [y1, y2] = [Y[parent(link)], Y[row]];
        // A commit can be merged into the line it is on. The link then makes a small bridge.
        if (y1 === y2) {
          const top = y1 - 3 - 6 * Math.max(1, link.track);
          turns.push([
            hue(row),
            `M${X[link.from]} ${y1}Q${X[link.from]} ${top} ${X[link.from] + 12} ${top}H${m - CURVE}Q${m} ${top} ${m + 8} ${y1}`,
          ]);
          return;
        }
        const s = y2 > y1 ? CURVE : -CURVE;
        const y0 = link.track ? y1 - 3 - 6 * link.track : y1;
        const from = X[link.from];
        const start = link.track
          ? `M${from} ${y1}Q${from + 3} ${y0} ${from + 12} ${y0}H${m - CURVE}`
          : `M${m - CURVE} ${y1}`;
        if (!link.track) grow(parent(link), m - CURVE);
        if (!live) grow(row, m + CURVE);
        const kind =
          hue(link.start ? row : parent(link)) + (live ? " live" : "");
        turns.push([
          kind,
          `${start}Q${m} ${y0} ${m} ${y0 + s}V${y2 - s}Q${m} ${y2} ${m + CURVE} ${y2}${live ? `H${X[to]}` : ""}`,
        ]);
        cuts.push([kind, `M${m} ${y0 + s}V${y2 - s}`]);
      });
    if (live && !list.length)
      rails.push([hue(row) + " live", `M${ends[row][1]} ${Y[row]}H${X[to]}`]);
  });
  ends.forEach(([a, z], row) => {
    if (z > a) rails.unshift([hue(row), `M${a} ${Y[row]}H${z}`]);
  });

  const width = X[X.length - 1] + WIDTH + 20;
  const height = Y[Y.length - 1] + 82;
  const space = "http://www.w3.org/2000/svg";
  const make = (tag: string, values: Record<string, string | number>) => {
    const node = document.createElementNS(space, tag);
    for (const [name, value] of Object.entries(values))
      node.setAttribute(name, String(value));
    return node;
  };
  const path = ([kind, d]: [string, string]) =>
    make("path", { class: kind, d });
  const svg = make("svg", { width, height, "aria-hidden": "true" });
  svg.append(
    ...rails.map(path),
    ...turns.map(path),
    // Where two lines cross, the later one passes over the other.
    ...cuts.flatMap(([kind, d]) => [path(["cut", d]), path([kind, d])]),
    ...stops.map((stop, i) => {
      const live = i >= stations.length;
      const merge = !live && stations[i].parents.length > 1;
      return make("circle", {
        cx: X[i],
        cy: Y[stop.line],
        r: merge ? 7.5 : 6,
        class: hue(stop.line) + (live ? " live" : merge ? " ring" : ""),
      });
    }),
  );
  // The page is drawn again for many reasons. The same map stays, and keeps moving if it was.
  const old = parts.rail.querySelector("svg");
  const shown = old ? drawn.get(parts.rail) : undefined;
  const drawing = svg.outerHTML;
  if (shown?.drawing !== drawing) {
    old?.remove();
    parts.rail.prepend(svg);
    const added = shown
      ? stops.flatMap(({ key }, i) => (shown.keys.has(key) ? [] : [i]))
      : stops.map((_, i) => i);
    // Before the next picture, and after the caller has scrolled to the chosen station.
    if (added.length && !still())
      requestAnimationFrame(() => travel(parts, svg, X, added, !shown));
  }
  drawn.set(parts.rail, {
    drawing,
    keys: new Set(stops.map((stop) => stop.key)),
  });
  parts.rail.style.width = width + "px";
  parts.rail.style.height = parts.names.style.height = height + "px";

  parts.names.replaceChildren(
    ...lines.map((line, row) => {
      const name = document.createElement("div");
      const mark = document.createElement("i");
      mark.className = hue(row);
      // Commits that came in through a merge may never have had a branch here.
      const none =
        document.documentElement.lang === "fr" ? "sans nom" : "no name";
      const kind = !line.name ? "small" : line.live ? "b" : "s";
      const text = document.createElement(kind);
      text.textContent = text.title = line.name || none;
      name.append(mark, text);
      name.style.top = Y[row] - 12 + "px";
      return name;
    }),
  );

  // The list of stations is also the history for screen readers. Reuse its buttons for the focus.
  const list = parts.list;
  while (list.children.length > stops.length) list.lastChild!.remove();
  stops.forEach((stop, i) => {
    const item =
      list.children[i] ?? list.appendChild(document.createElement("li"));
    const button = (item.firstChild ??
      item.appendChild(document.createElement("button"))) as HTMLElement;
    const { title, notes, spoken } = label(stop.key);
    const head = document.createElement("b");
    head.textContent = button.title = title;
    const more = notes.map((note) => {
      const small = document.createElement("small");
      small.textContent = note;
      return small;
    });
    const hidden = document.createElement("span");
    hidden.className = "spoken";
    hidden.textContent = spoken;
    button.replaceChildren(head, ...more, hidden);
    button.setAttribute("aria-pressed", String(stop.key === selected));
    button.style.left = X[i] - 11 + "px";
    button.style.top = Y[stop.line] - 12 + "px";
    button.onclick = () => choose(stop.key);
    button.onkeydown = (event) => {
      const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
      const next = step && list.children[i + step]?.firstElementChild;
      if (!(next instanceof HTMLElement)) return;
      event.preventDefault();
      next.focus();
    };
  });
}

// Compress only quiet runs. Keep every junction and branch head at its own stop.
export function fold(history: History, selected: string) {
  const protectedStops = new Set(
    history.links.flatMap((link) => [link.from, link.to]),
  );
  for (const line of history.lines)
    if (line.head !== null) protectedStops.add(line.head);
  const indices: number[] = [],
    counts = new Map<string, number>(),
    stations: Station[] = [];
  let quiet = 0;
  history.stations.forEach((s, i) => {
    const previous = history.stations[i - 1];
    if (previous?.line !== s.line) quiet = 0;
    if (
      s.id === selected ||
      s.tags.length ||
      s.file ||
      s.parents.length !== 1 ||
      protectedStops.has(i)
    )
      quiet = 0;
    else quiet++;
    if (quiet <= 1) stations.push(s);
    if (quiet > 1) counts.set(stations[stations.length - 1].id, quiet);
    indices.push(stations.length - 1);
  });
  return {
    counts,
    map: {
      stations,
      lines: history.lines.map((l) => ({
        ...l,
        head: l.head === null ? null : indices[l.head],
      })),
      links: history.links.map((l) => ({
        ...l,
        from: indices[l.from],
        to: indices[l.to],
      })),
    },
  };
}
