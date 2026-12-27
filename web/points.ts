// The pane beside the text, and the full-width views that compare. Only a reviewed tree can be saved.
import type { Talk } from "./comments.js";
import { show, type Block, type Change } from "./editor.js";
import { keep, kept } from "./local.js";
import { arrive } from "./motion.js";
import { native, tell } from "./native.js";
import { key } from "./toolbar.js";

const english = {
  title: "Points",
  empty:
    "Nothing to settle yet. A point is a passage where two versions disagree.",
  sources: "Add positions from other branches",
  take: "Take in positions",
  merge: "Merge branches",
  hint: "Take in keeps every position for review. Merge applies the edits that do not compete.",
  region: "Points and lens",
  detail: "Add a reason or condition",
  filter: "Filter",
  noBranches:
    "Create another branch or import a document to compare positions.",
  preview: "Review changes",
  back: "Back",
  save: "Commit to",
  message: "Commit message",
  original: "Starting version",
  none: "No text",
  after: "After",
  first: "Beginning",
  choose: "Choose one or more, in order, or write your own.",
  custom: "New wording",
  reason: "Reason",
  condition: "Condition",
  propose: "Propose",
  agree: "Record agreement",
  approve: "Approve",
  park: "Park",
  reopen: "Reopen",
  changed: "Position changed",
  previous: "Earlier decisions",
  author: "Your name",
  origin: "Clause history",
  direct: "In this history",
  other: "Other branches",
  clause: "Choose a clause",
  show: "Show history",
  uncommitted: "Commit your edits before changing points.",
  result: "Resulting document",
  selected: "Selected",
  current: "Current wording",
  added: "Addition",
  openCount: "Unresolved",
  states: {
    open: "Open",
    proposed: "Proposed",
    parked: "Parked",
    agreed: "Provisionally agreed",
    approved: "Approved",
  },
  facets: {
    text: "Text",
    style: "Style",
    place: "Place",
    presence: "Presence",
  },
};
const french: typeof english = {
  title: "Points",
  empty:
    "Rien à trancher pour l’instant. Un point est un passage où deux versions divergent.",
  sources: "Ajouter les positions d’autres branches",
  take: "Intégrer les positions",
  merge: "Fusionner les branches",
  hint: "Intégrer garde chaque position à examiner. Fusionner applique les modifications qui ne se contredisent pas.",
  region: "Points et loupe",
  detail: "Ajouter un motif ou une condition",
  filter: "Filtrer",
  noBranches:
    "Créez une autre branche ou importez un document pour comparer les positions.",
  preview: "Vérifier les modifications",
  back: "Retour",
  save: "Valider sur",
  message: "Message du commit",
  original: "Version de départ",
  none: "Aucun texte",
  after: "Après",
  first: "Début",
  choose:
    "Choisissez une ou plusieurs variantes, dans l’ordre, ou rédigez la vôtre.",
  custom: "Nouvelle formulation",
  reason: "Motif",
  condition: "Condition",
  propose: "Proposer",
  agree: "Enregistrer l’accord",
  approve: "Approuver",
  park: "Reporter",
  reopen: "Rouvrir",
  changed: "Position modifiée",
  previous: "Décisions antérieures",
  author: "Votre nom",
  origin: "Origine d’un passage",
  direct: "Dans cet historique",
  other: "Autres branches",
  clause: "Choisir un passage",
  show: "Afficher l’historique",
  uncommitted: "Validez vos modifications avant de modifier les points.",
  result: "Document obtenu",
  selected: "Sélection",
  current: "Texte actuel",
  added: "Ajout",
  openCount: "À régler",
  states: {
    open: "Ouvert",
    proposed: "Proposé",
    parked: "Reporté",
    agreed: "Accord provisoire",
    approved: "Approuvé",
  },
  facets: {
    text: "Texte",
    style: "Style",
    place: "Emplacement",
    presence: "Présence",
  },
};

type Choice = {
  text: string;
  empty: boolean;
  after: string | null;
  anchor: string;
  style?: Block;
};
type Decision = {
  state: keyof typeof english.states;
  by: string;
  reason: string;
  condition: string;
  time: number;
  value: Choice;
  moved: string[];
  selected: string[];
};
type Point = {
  number: string;
  groups: { prefix: string; base: string; words: string[] }[];
  key: string;
  base: Choice;
  options: { source: string; value: Choice; commit: string }[];
  decision: Decision | null;
  conflicts: Decision[];
};
type Panel = {
  sources: Record<string, string>;
  previous: Record<string, string>;
  last: string | null;
  changed: string[];
  doc: Block[];
  head: string;
  points: Point[];
  clauses: { id: string; text: string }[];
};
/** The differences between the branches, before anyone made points of them. */
type Live = {
  points: Point[];
  doc: Block[];
  sources: string[];
  /** The branches that change nothing. */
  same: string[];
};
type Preview = {
  token: string;
  points: Point[];
  doc: Block[];
  changes: Change[];
  /** Both sides changed the same part of the page setup. */
  pageClash?: boolean;
};
export type View =
  | "points"
  | "comments"
  | "lens"
  | "agent"
  | "columns"
  | "changes"
  | "session";
export const paneViews: View[] = ["points", "comments", "lens", "agent"];
export const wideViews: View[] = ["columns", "changes", "session"];
type Host = {
  french: boolean;
  /** The project, for what is kept on this device. */
  file: string;
  branch: string;
  /** Tells this branch of this project from all others. */
  place: string;
  author: string;
  /** These follow the project, so they are asked for each time. */
  branches: () => string[];
  locked: () => boolean;
  edits: () => HTMLElement[];
  /** The articles of the page, as they are now. */
  outline: () => { id: string; label: string; text: string }[];
  /** Bring a passage of the page into view, and mark it. */
  reveal: (block: string | null, scroll?: boolean) => void;
  leave: () => void;
  talk: Talk;
  /** The person chose another tab. */
  moved: (view: View) => void;
  /** How many discussions are open. */
  threads: () => number;
  /** The conversation with an agent, which outlasts this pane. Not shown when it is turned off. */
  agent: { element: HTMLElement; waits: () => boolean; shown: () => boolean };
  /** The next step from an empty view. */
  go: (to: "branch" | "import" | { open: string }) => void;
  changeLine: (change: Change) => HTMLElement;
  columns: (
    sources: string[],
    keys: string[],
    head: string,
    format: "docx" | "pdf",
  ) => Promise<void>;
  run: (request: object) => Promise<any>;
  commit: (token: string, message: string, author: string) => Promise<void>;
};

function node<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  text = "",
  className = "",
) {
  const element = document.createElement(tag);
  element.textContent = text;
  element.className = className;
  return element;
}
function button(label: string, action: () => void, primary = false) {
  const b = node("button", label, primary ? "prime" : "plain");
  b.type = "button";
  b.onclick = action;
  return b;
}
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
  const b = button("", action);
  b.className = "round";
  b.title = name;
  b.setAttribute("aria-label", name);
  b.append(iconOf(icon));
  return b;
}
function field(name: string, value = "") {
  const label = node("label", name);
  const input = node("input");
  input.value = value;
  label.append(input);
  return { label, input };
}
function tools(...items: HTMLElement[]) {
  const bar = node("div", "", "pointTools");
  bar.append(...items);
  return bar;
}
let room: Window | null = null;
/** Something was shown to the room, and not taken away from here. */
let projecting = false;
/** The room sees nothing, at once. Only a new publication shows something again. */
export function blankRoom() {
  if (!projecting) return false;
  projecting = false;
  if (native) tell({ action: "roomClear" });
  else if (room && !room.closed) room.document.body.replaceChildren();
  return true;
}
/** What was written for a point and not yet proposed. It outlasts edits of the text beside it. */
type Draft = {
  selected: string[];
  custom: string;
  reason: string;
  condition: string;
};
const drafts = new Map<string, Draft>();
export const hasPointDrafts = () => drafts.size > 0;
/** A line break inside a paragraph, which only the table of positions can write. */
const BREAK = "\u2028";

export type Points = ReturnType<typeof createPoints>;
export function createPoints(root: HTMLElement, host: Host) {
  const t = host.french ? french : english;
  const body = node("div");
  const alert = node("p", "", "pointError");
  alert.setAttribute("role", "alert");
  const author = field(t.author, host.author);
  // Rarely changed, so folded while it is filled in.
  const signature = node("details", "", "fold");
  const signed = node("summary");
  // The line above already names the field.
  author.input.setAttribute("aria-label", t.author);
  signature.append(signed, author.input);
  author.input.oninput = () => {
    signed.textContent = [t.author, author.input.value.trim()]
      .filter(Boolean)
      .join(" · ");
  };
  let release: (() => void) | undefined;
  let busy = false;
  let panel: Panel;
  root.setAttribute("aria-label", t.region);
  const nav = node("nav", "", "reviewNav");
  root.replaceChildren(nav, alert, body, host.agent.element);
  host.agent.element.hidden = true;
  /** What the project looked like when it was last read, and what it looks like now. */
  let loaded = "",
    wanted = "",
    closed = false;
  /** Leaves the review of a change, back to the points. */
  let goBack: (() => void) | undefined;
  root.onkeydown = (event) => {
    if (event.key !== "Escape" || busy) return;
    event.preventDefault();
    if (goBack) goBack();
    else host.leave();
  };
  async function run(task: () => Promise<void>) {
    if (busy || closed) return;
    busy = true;
    host.talk.keep();
    body.inert = true;
    alert.textContent = "";
    try {
      await task();
    } catch (e) {
      alert.textContent = String(e instanceof Error ? e.message : e);
    } finally {
      busy = false;
      body.inert = false;
      if (view === "comments") host.talk.ready();
      // The project changed while this was at work.
      if (!closed && loaded !== wanted) queueMicrotask(() => run(reload));
    }
  }
  function reset() {
    release?.();
    release = undefined;
    goBack = undefined;
    body.replaceChildren();
    root.scrollTop = 0;
    alert.textContent = "";
    nav.hidden = false;
  }
  function wording(value: Choice, facet: string) {
    const text = value.empty ? t.none : value.text;
    if (facet === "place")
      return (
        text +
        " · " +
        (value.anchor ? t.after + " " + (value.after ?? value.anchor) : t.first)
      );
    return text;
  }
  function choiceRow(label: string, value: Choice, facet: string) {
    const row = node("div", "", "pointChoice");
    row.append(node("strong", label), node("p", wording(value, facet)));
    if (value.style) {
      const preview = node("div", "", "pointStyle");
      const block = value.style;
      const destroy = show(preview, [
        block.kind === "cell" ? { ...block, kind: "paragraph" } : block,
      ]);
      row.lastChild?.remove();
      row.append(preview);
      disposers.push(destroy);
    }
    return row;
  }
  let disposers: (() => void)[] = [];
  /** Fill in the new wording of a card from elsewhere. */
  const writers = new Map<string, (text: string) => void>();
  const place = (key: string) => host.place + "\n" + key;
  const written = (p: Point) => drafts.get(place(p.key))?.custom.trim() ?? "";
  function list(points: Point[], interactive: boolean) {
    const box = node("div", "", "pointList");
    const count = points.filter(
      (p) => !p.decision || !["approved", "agreed"].includes(p.decision.state),
    ).length;
    box.append(
      node(
        "h3",
        points.length
          ? t.openCount + " · " + count + " / " + points.length
          : t.empty,
      ),
    );
    for (const point of points) {
      const facet = point.key.split(".")[1] as keyof typeof t.facets;
      const d = point.decision;
      const state = d?.state ?? "open";
      const card = node("details", "", "pointCard");
      card.dataset.state = state;
      // One open point at a time keeps the pane short.
      if (interactive) card.name = "point";
      const summary = node("summary");
      summary.append(
        node("span", t.states[state], "pointState"),
        ...(facet === "text" ? [] : [node("strong", t.facets[facet])]),
        node(
          "span",
          (d?.value.empty
            ? t.none
            : d?.value.text ||
              point.base.text ||
              point.options[0]?.value.text ||
              t.added
          ).slice(0, 120),
        ),
      );
      if (d?.moved.length)
        summary.append(node("strong", t.changed, "pointWarning"));
      card.append(summary, choiceRow(t.original, point.base, facet));
      for (const option of point.options)
        card.append(choiceRow(option.source, option.value, facet));
      function record(item: Decision) {
        const row = choiceRow(
          t.states[item.state] +
            " · " +
            item.by +
            " · " +
            new Date(item.time * 1000).toLocaleDateString(
              host.french ? "fr" : "en",
            ),
          item.value,
          facet,
        );
        row.classList.add("pointDecision");
        if (item.selected.length)
          row.append(
            node(
              "small",
              item.selected.map((s) => s || t.original).join(" → "),
            ),
          );
        if (item.reason) row.append(node("p", t.reason + " · " + item.reason));
        if (item.condition)
          row.append(node("p", t.condition + " · " + item.condition));
        if (item.moved.length)
          row.append(
            node(
              "strong",
              t.changed + " · " + item.moved.join(", "),
              "pointWarning",
            ),
          );
        card.append(row);
      }
      if (point.conflicts.length) {
        card.append(node("h4", t.previous));
        point.conflicts.forEach(record);
      }
      if (d) record(d);
      if (interactive) {
        const id = place(point.key);
        const draft = drafts.get(id);
        const selected: string[] = (draft?.selected ?? []).filter(
          (name) => !name || point.options.some((o) => o.source === name),
        );
        const custom = field(t.custom, draft?.custom),
          reason = field(t.reason, draft?.reason ?? d?.reason),
          condition = field(t.condition, draft?.condition ?? d?.condition);
        const remember = () =>
          drafts.set(id, {
            selected: [...selected],
            custom: custom.input.value,
            reason: reason.input.value,
            condition: condition.input.value,
          });
        reason.input.oninput = condition.input.oninput = remember;
        const act = (mode: string, label: string) =>
          preview(
            {
              mode,
              key: point.key,
              selected,
              reason: reason.input.value,
              condition: condition.input.value,
              ...(custom.input.value.trim() && mode === "proposed"
                ? { wording: custom.input.value }
                : {}),
            },
            label + " · " + t.facets[facet],
          );
        if (state !== "agreed" && state !== "approved") {
          const multiple = facet === "text" || point.key.startsWith("add-");
          const choices = tools();
          const propose = button(
            t.propose,
            () => act("proposed", t.propose),
            true,
          );
          const refresh = () => {
            propose.disabled = !selected.length && !custom.input.value.trim();
            [...choices.children].forEach((b, i) => {
              const name = i ? point.options[i - 1].source : "";
              if (name) (b as HTMLElement).dataset.source = name;
              const at = selected.indexOf(name);
              b.setAttribute("aria-pressed", String(at >= 0));
              b.textContent =
                (at >= 0 ? at + 1 + " · " : "") + (name || t.original);
            });
          };
          for (const name of ["", ...point.options.map((o) => o.source)]) {
            choices.append(
              button(name || t.original, () => {
                custom.input.value = "";
                const index = selected.indexOf(name);
                if (index >= 0) selected.splice(index, 1);
                else {
                  if (!multiple) selected.length = 0;
                  selected.push(name);
                }
                refresh();
                remember();
              }),
            );
          }
          custom.input.oninput = () => {
            selected.length = 0;
            refresh();
            remember();
          };
          refresh();
          if (facet === "text")
            writers.set(point.key, (text) => {
              custom.input.value = text;
              custom.input.dispatchEvent(new Event("input"));
            });
          if (facet === "text") card.append(node("p", t.choose, "pointHint"));
          card.append(choices);
          if (facet === "text") card.append(custom.label);
          const details = node("div");
          details.append(reason.label, condition.label);
          details.hidden = !reason.input.value && !condition.input.value;
          const more = button(t.detail, () => {
            details.hidden = false;
            more.hidden = true;
            reason.input.focus();
          });
          more.hidden = !details.hidden;
          card.append(details);
          const actions = tools(propose);
          if (state === "proposed")
            actions.append(
              button(t.agree, () => act("agreed", t.agree)),
              button(t.approve, () => act("approved", t.approve)),
            );
          if (state !== "parked")
            actions.append(button(t.park, () => act("parked", t.park)));
          actions.append(more);
          if (d) actions.append(button(t.reopen, () => act("open", t.reopen)));
          card.append(actions);
        } else
          card.append(tools(button(t.reopen, () => act("open", t.reopen))));
      }
      box.append(card);
    }
    return box;
  }
  function preview(
    request: {
      mode: string;
      key?: string;
      wordings?: Record<string, string>;
      [other: string]: unknown;
    },
    message: string,
  ) {
    if (!author.input.value.trim()) signature.open = true;
    if (!author.input.reportValidity()) return;
    run(async () => {
      const result: Preview = await host.run({
        do: "negotiate",
        head: panel.head,
        who: author.input.value,
        ...request,
      });
      const previous = Array.from(body.childNodes);
      nav.hidden = true;
      const scroll = root.scrollTop;
      body.replaceChildren(
        node("h3", t.preview),
        node("p", message),
        list(result.points, false),
        ...(result.pageClash
          ? [
              node(
                "p",
                tr(
                  "Both versions change the page setup. This branch keeps its own where they differ.",
                  "Les deux versions changent la mise en page. Cette branche garde la sienne là où elles diffèrent.",
                ),
              ),
            ]
          : []),
        ...result.changes
          .filter((change: Change) => change.page)
          .map(host.changeLine),
        node("h3", t.result),
      );
      root.scrollTop = 0;
      const doc = node("div", "", "pointDocument");
      release = show(doc, result.doc);
      const subject = field(t.message, message);
      subject.input.required = true;
      const commit = button(
        t.save + " " + host.branch,
        () => {
          if (!subject.input.reportValidity()) return;
          run(async () => {
            await host.commit(
              result.token,
              subject.input.value,
              author.input.value,
            );
            const about = Object.keys(request.wordings ?? {});
            if (request.key) about.push(request.key);
            for (const key of about) drafts.delete(place(key));
            opened = "";
            await reload();
          });
        },
        true,
      );
      goBack = () => {
        reset();
        body.append(...previous);
        root.scrollTop = scroll;
      };
      body.append(doc, subject.label, tools(button(t.back, goBack), commit));
    });
  }
  function origins() {
    const section = node("details", "", "pointHistory fold");
    section.append(node("summary", t.origin));
    const select = node("select");
    select.setAttribute("aria-label", t.clause);
    panel.clauses.forEach((c, i) =>
      select.add(new Option(i + 1 + " · " + c.text.slice(0, 100), c.id)),
    );
    const output = node("div");
    select.onchange = () => output.replaceChildren();
    const load = () =>
      run(async () => {
        const result = await host.run({ do: "origin", block: select.value });
        output.replaceChildren();
        for (const part of ["direct", "other"] as const) {
          output.append(node("h4", t[part]));
          if (!result[part].length) output.append(node("p", "—"));
          for (const item of result[part]) {
            const row = node("div", "", "pointChoice");
            row.append(
              node(
                "strong",
                item.by + " · " + item.message + " · " + item.id.slice(0, 8),
              ),
              node("p", item.text),
            );
            for (const d of item.decisions) {
              row.append(
                node(
                  "p",
                  [
                    t.states[d.state as keyof typeof t.states],
                    d.by,
                    d.sources.join(", "),
                    d.reason,
                    d.condition,
                  ]
                    .filter(Boolean)
                    .join(" · "),
                ),
              );
            }
            output.append(row);
          }
        }
      });
    section.append(select, tools(button(t.show, load)), output);
    return section;
  }
  const tr = (en: string, fr: string) => (host.french ? fr : en);
  const tabs = {
    points: t.title,
    changes: tr("Changes", "Modifications"),
    columns: tr("Table", "Tableau"),
    comments: tr("Comments", "Commentaires"),
    lens: tr("Lens", "Loupe"),
    agent: "Agent",
    session: tr("Session", "Session"),
  };
  const icons: Record<View, string> = {
    points: "point",
    changes: "changes",
    columns: "table",
    comments: "comment",
    lens: "lens",
    agent: "agent",
    session: "history",
  };
  let view: View = "points";
  let selected = "",
    /** The point whose card is open. */
    opened = "",
    filter = "",
    article = "",
    /** The article under the lens. Without one, it is the article of the selected point. */
    lensAt = "",
    source = "";
  let order: string[] = [];
  /** The source whose column stays in view, first. Without one, it is the original. */
  let pin = "";
  /** Sources that say the same share a column. */
  let together = true;
  const hidden = new Set<string>();
  let managing = false;
  nav.setAttribute("aria-label", tr("Review views", "Vues de comparaison"));
  const desk = node("section", "", "reviewDesk");
  const intake = node("details", "", "fold");
  let cards: HTMLElement[] = [];
  let historyBox: HTMLElement;
  let lensDestroy: (() => void) | undefined;
  const visible = () =>
    [...order]
      .sort((a, b) => Number(b === pin) - Number(a === pin))
      .filter((s) => !hidden.has(s));
  const keepColumns = () =>
    keep(host.file, (all) => {
      (all.columns ??= {})[host.branch] = { order: [...order], pin };
    });
  /** What a source proposes for a point, to compare it with the others. */
  const position = (p: Point, name: string) => {
    const option = p.options.find((o) => o.source === name);
    return option ? JSON.stringify(option.value) : "";
  };
  /** Sources with the same position on all these points, in the order of the columns. */
  function alike(names: string[], points: Point[]) {
    const groups = new Map<string, string[]>();
    for (const name of names) {
      const all = JSON.stringify(points.map((p) => position(p, name)));
      const group = groups.get(all);
      if (group) group.push(name);
      else groups.set(all, [name]);
    }
    return [...groups.values()];
  }
  /** Names that stand for one position, and how many they are. */
  function namesOf(names: string[]) {
    const box = node("span", names.join(", "), "alike");
    if (names.length > 1)
      box.append(
        node(
          "small",
          tr(`${names.length} identical`, `${names.length} identiques`),
        ),
      );
    return box;
  }
  const settled = (p: Point) =>
    ["approved", "agreed"].includes(p.decision?.state ?? "");
  const status = (p: Point) => t.states[p.decision?.state ?? "open"];
  function articles(doc: Block[]) {
    const groups: { id: string; title: string; blocks: Block[] }[] = [];
    for (const block of doc) {
      if (!groups.length || block.kind === "heading")
        groups.push({
          id: block.kind === "heading" ? block.id : "start",
          title:
            block.kind === "heading"
              ? block.runs
                  ?.map((r) => (Array.isArray(r) ? r[0] : ""))
                  .join("") || t.first
              : t.first,
          blocks: [],
        });
      groups[groups.length - 1].blocks.push(block);
    }
    return groups;
  }
  let locations = new Map<string, string>();
  function section(p: Point) {
    const id = p.key.split(".")[0].replace(/^add-/, "");
    return locations.get(id) ?? "start";
  }
  function choices(
    label: string,
    items: [string, string][],
    value: string,
    change: (v: string) => void,
  ) {
    const s = node("select");
    s.setAttribute("aria-label", label);
    for (const [key, text] of items) s.add(new Option(text, key));
    s.value = value;
    s.onchange = () => change(s.value);
    return s;
  }
  /** The passage of the page that a point is about. An addition stands after another one. */
  function blockOf(p: Point) {
    const id = p.key.split(".")[0];
    if (!id.startsWith("add-")) return id;
    return p.options[0]?.value.anchor || p.decision?.value.anchor || null;
  }
  function pick(p: Point) {
    if (selected !== p.key) lensAt = "";
    selected = p.key;
    for (const row of desk.querySelectorAll<HTMLElement>("[data-point]"))
      row.classList.toggle("chosen", row.dataset.point === selected);
  }
  function active() {
    return panel.points.filter(
      (p) =>
        (!article || section(p) === article) &&
        (!filter ||
          (filter === "open"
            ? !settled(p)
            : panel.changed.includes(p.key) || !!p.decision?.moved.length)),
    );
  }
  function filters() {
    const items = articles(panel.doc);
    const bar = tools(
      choices(
        tr("Filter points", "Filtrer les points"),
        [
          ["", tr("All points", "Tous les points")],
          ["open", t.openCount],
          ["moved", tr("Positions changed", "Positions modifiées")],
        ],
        filter,
        (v) => {
          filter = v;
          paint();
        },
      ),
      choices(
        tr("Article", "Article"),
        [
          ["", tr("All articles", "Tous les articles")],
          ...items.map((g) => [g.id, g.title] as [string, string]),
        ],
        article,
        (v) => {
          article = v;
          paint();
        },
      ),
    );
    const manage = node("details", "", "fold filter");
    manage.open = managing;
    manage.ontoggle = () => {
      if (manage.isConnected) managing = manage.open;
    };
    manage.append(
      node(
        "summary",
        t.filter + " · " + active().length + " / " + panel.points.length,
      ),
      bar,
    );
    if (order.length)
      manage.append(node("h4", tr("Visible sources", "Sources visibles")));
    order.forEach((s, i) => {
      const toggle = button(s, () => {
        if (hidden.has(s)) hidden.delete(s);
        else hidden.add(s);
        paint();
      });
      toggle.setAttribute("aria-pressed", String(!hidden.has(s)));
      const move = (d: number) => {
        [order[i], order[i + d]] = [order[i + d], order[i]];
        keepColumns();
        paint();
      };
      const prev = iconButton(
          "left",
          tr("Move left ", "Déplacer à gauche ") + s,
          () => move(-1),
        ),
        next = iconButton(
          "right",
          tr("Move right ", "Déplacer à droite ") + s,
          () => move(1),
        );
      prev.disabled = !i;
      next.disabled = i === order.length - 1;
      const hold = iconButton(
        "pin",
        tr("Keep in view ", "Garder en vue ") + s,
        () => {
          pin = pin === s ? "" : s;
          keepColumns();
          paint();
        },
      );
      hold.setAttribute("aria-pressed", String(pin === s));
      manage.append(tools(toggle, prev, next, hold));
    });
    const all = tools(manage);
    if (filter || article || hidden.size)
      all.append(
        button(tr("Reset filters", "Réinitialiser les filtres"), () => {
          filter = article = "";
          hidden.clear();
          paint();
        }),
      );
    return all;
  }
  function variant(p: Point, name: string) {
    const index = p.options.findIndex((o) => o.source === name);
    const cell = node("div", "", "reviewWords");
    if (index < 0) {
      cell.append(
        node("small", tr("No change proposed", "Aucune modification proposée")),
      );
      return cell;
    }
    const v = p.options[index].value;
    if (v.style) {
      cell.append(choiceRow("", v, "style"));
      return cell;
    }
    if (v.empty || p.key.endsWith(".place")) {
      cell.textContent = wording(v, p.key.split(".")[1]);
      return cell;
    }
    for (const g of p.groups) {
      cell.append(g.prefix);
      if (g.words[index] === g.base) cell.append(g.base);
      else {
        if (g.base) cell.append(node("del", g.base));
        if (g.words[index]) cell.append(node("ins", g.words[index]));
      }
    }
    return cell;
  }
  function presentation(p: Point) {
    const box = node("div", "", "presentation");
    const content = node("div");
    content.hidden = true;
    const toggle = button(tr("Room preview", "Aperçu en salle"), () => {
      content.hidden = !content.hidden;
      toggle.setAttribute("aria-expanded", String(!content.hidden));
    });
    toggle.setAttribute("aria-expanded", "false");
    box.append(toggle, content);
    const text = node("textarea");
    text.setAttribute(
      "aria-label",
      tr("Public wording", "Formulation publique"),
    );
    text.value = wording(p.decision?.value ?? p.base, p.key.split(".")[1]);
    const preview = node("section", "", "roomCopy");
    const chosen = new Set<string>();
    const refresh = () => {
      const state =
        text.value === wording(p.decision?.value ?? p.base, p.key.split(".")[1])
          ? status(p)
          : t.states.proposed;
      preview.replaceChildren(node("small", state), node("h2", text.value));
      for (const [i, name] of visible().entries()) {
        const opt = p.options.find((o) => o.source === name);
        if (opt && chosen.has(name))
          preview.append(
            node("h3", "Position " + (i + 1)),
            node("p", wording(opt.value, p.key.split(".")[1])),
          );
      }
    };
    text.oninput = refresh;
    const clear = button(tr("Clear room", "Effacer la projection"), () => {
      projecting = true;
      blankRoom();
    });
    clear.title = `${clear.textContent} (${key("⌥B")})`;
    const sources = tools();
    for (const name of visible().filter((n) =>
      p.options.some((o) => o.source === n),
    )) {
      const b = button(name, () => {
        if (chosen.has(name)) chosen.delete(name);
        else chosen.add(name);
        b.setAttribute("aria-pressed", String(chosen.has(name)));
        refresh();
      });
      b.setAttribute("aria-pressed", "false");
      sources.append(b);
    }
    refresh();
    content.append(
      text,
      sources,
      preview,
      tools(
        button(
          tr("Show this to the room", "Projeter en salle"),
          () => {
            projecting = true;
            if (native) {
              // The app shows a copy of this in a window without scripts or access to anything.
              tell({
                action: "room",
                html: preview.outerHTML,
                language: host.french ? "fr" : "en",
              });
              return;
            }
            // The window has no app scripts, opener, storage reader or live bindings.
            // Copy only the text nodes from the public preview, never the editable card.
            if (!room || room.closed) {
              room = window.open(
                "about:blank",
                "_blank",
                "popup,width=1000,height=700",
              );
              if (!room) {
                alert.textContent = tr(
                  "Allow pop-ups to open the room.",
                  "Autorisez les fenêtres pour ouvrir la projection.",
                );
                return;
              }
              room.opener = null;
              room.document.title = tr("Room", "Salle");
              room.document.documentElement.lang = host.french ? "fr" : "en";
              const css = room.document.createElement("link");
              css.rel = "stylesheet";
              css.href = new URL("style.css", location.href).href;
              room.document.head.append(css);
              room.document.body.className = "projection";
            }
            room.document.body.replaceChildren(preview.cloneNode(true));
          },
          true,
        ),
        clear,
      ),
      node(
        "p",
        tr(
          "If the screen is unplugged, it comes back empty. Show the wording again when you are ready.",
          "Si l’écran est débranché, il revient vide. Projetez de nouveau le texte quand vous êtes prêt.",
        ),
        "pointHint",
      ),
    );
    return box;
  }
  function compareTime() {
    const holder = node("section", "", "timeReview");
    const output = node("div");
    const compare = (name?: string) =>
      run(async () => {
        const from = name ? panel.previous[name] : panel.last;
        const to = name ? panel.sources[name] : panel.head;
        if (!from || !to) return;
        const reply = await host.run({
          do: "compare",
          from: { commit: from },
          to: { commit: to },
        });
        output.replaceChildren(
          node(
            "strong",
            (name ?? host.branch) +
              " · " +
              from.slice(0, 8) +
              " → " +
              to.slice(0, 8),
          ),
          ...reply.changes.map(host.changeLine),
        );
        if (!reply.changes.length)
          output.append(
            node("p", tr("No text changes", "Aucun changement de texte")),
          );
      });
    const bar = tools();
    if (panel.last)
      bar.append(
        button(tr("Since last session", "Depuis la dernière séance"), () =>
          compare(),
        ),
      );
    for (const s of visible())
      if (panel.previous[s])
        bar.append(
          button(s + " · " + tr("Previous version", "Version précédente"), () =>
            compare(s),
          ),
        );
    holder.append(bar, output);
    return holder;
  }
  function lens(p: Point | undefined) {
    if (!visible().length && order.length) desk.append(filters());
    const groups = host.outline().map(({ id, label, text }) => ({
      id,
      title: [label, text].filter(Boolean).join(" · ") || t.first,
    }));
    if (panel.doc[0] && panel.doc[0].kind !== "heading")
      groups.unshift({ id: "start", title: t.first });
    const at = Math.max(
      0,
      groups.findIndex((g) => g.id === (lensAt || (p && section(p)))),
    );
    if (!visible().includes(source)) source = visible()[0];
    if (host.branches().length < 2 && !source) return void start();
    if (!source || !groups.length) {
      desk.append(node("p", t.noBranches));
      return;
    }
    const target = groups[at];
    const step = (delta: number) => {
      lensAt = groups[at + delta].id;
      selected = active().find((p) => section(p) === lensAt)?.key ?? selected;
      paint();
      if (lensAt !== "start") host.reveal(lensAt);
    };
    const back = iconButton(
        "left",
        tr("Previous article", "Article précédent"),
        () => step(-1),
      ),
      next = iconButton("right", tr("Next article", "Article suivant"), () =>
        step(1),
      );
    back.disabled = at === 0;
    next.disabled = at === groups.length - 1;
    const page = node("div", "", "lensPage");
    const place = tools(back, node("strong", target.title), next);
    place.classList.add("lensPlace");
    desk.append(
      choices(
        tr("Source", "Source"),
        visible().map((s) => [s, s]),
        source,
        (v) => {
          source = v;
          paint();
        },
      ),
      place,
      page,
    );
    const version = panel.sources[source];
    runLens(version, target.id, page);
  }
  async function runLens(version: string, id: string, page: HTMLElement) {
    try {
      const answer = await host.run({ do: "read", commit: version });
      if (!page.isConnected) return;
      const replacement = articles(answer.doc).find((g) => g.id === id);
      if (!replacement) {
        page.append(
          node(
            "p",
            tr(
              "Article missing in this version.",
              "Article absent de cette version.",
            ),
          ),
        );
        return;
      }
      lensDestroy = show(page, replacement.blocks);
    } catch (e) {
      if (page.isConnected) alert.textContent = String(e);
    }
  }
  /** The tabs: an icon, its name for those who need it, and how much waits there. */
  function switcher() {
    const wide = wideViews.includes(view);
    root.classList.toggle("full", wide);
    root.dataset.view = view;
    const names = (wide ? wideViews : paneViews).filter(
      (name) => name !== "agent" || host.agent.shown(),
    );
    const same = [...nav.children].map((b) => (b as HTMLElement).dataset.view);
    if (same.join() !== names.join())
      nav.replaceChildren(
        ...names.map((name) => {
          const b = button("", () => {
            const other = view !== name;
            view = name;
            paint();
            host.moved(name);
            if (other) arrive(desk.offsetParent ? desk : host.agent.element);
          });
          b.className = "tab";
          b.dataset.view = name;
          const count = node("span", "", "count");
          count.setAttribute("aria-hidden", "true");
          b.append(iconOf(icons[name]), node("span", tabs[name]), count);
          return b;
        }),
      );
    for (const b of nav.children as Iterable<HTMLElement>)
      b.setAttribute("aria-pressed", String(b.dataset.view === view));
    badges();
  }
  function badges() {
    const open = panel?.points.filter((p) => !settled(p)).length ?? 0;
    const counts: Partial<Record<View, [number | string, string]>> = {
      points: [open, tr("unresolved", "à régler")],
      comments: [host.threads(), tr("open", "ouverts")],
      agent: [
        host.agent.waits() ? "!" : 0,
        tr("waits for your answer", "attend votre réponse"),
      ],
    };
    for (const b of nav.children as Iterable<HTMLElement>) {
      const [count, what] = counts[b.dataset.view as View] ?? [0, ""];
      const mark = b.querySelector<HTMLElement>(".count")!;
      mark.textContent = count ? String(count) : "";
      mark.hidden = !count;
      b.title =
        tabs[b.dataset.view as View] +
        (count ? ` · ${count === "!" ? "" : count + " "}${what}` : "");
    }
  }
  // The arrow keys go from tab to tab, as in other apps.
  nav.onkeydown = (event) => {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
    const all = [...nav.children] as HTMLElement[];
    const at = all.indexOf(document.activeElement as HTMLElement);
    if (!step || at < 0) return;
    event.preventDefault();
    const next = all.at((at + step) % all.length)!;
    next.click();
    next.focus();
  };
  function paint() {
    lensDestroy?.();
    lensDestroy = undefined;
    desk.replaceChildren();
    switcher();
    // Nothing of the points is needed for a conversation, and nothing may disturb it.
    body.hidden = view === "agent";
    host.agent.element.hidden = view !== "agent";
    if (view === "agent" || !panel) return;
    intake.hidden = view !== "points" || !intake.childElementCount;
    historyBox.hidden = view !== "points";
    signature.hidden = view === "lens" || view === "comments";
    desk.dataset.view = view;
    if (view === "comments") {
      desk.append(host.talk.element);
      return host.talk.refresh();
    }
    const visibleNames = JSON.stringify(visible());
    cards.forEach((card, i) => {
      const p = panel.points[i];
      for (const b of card.querySelectorAll<HTMLButtonElement>(
        "button[data-source]",
      )) {
        b.hidden = hidden.has(b.dataset.source!);
        if (b.hidden && b.getAttribute("aria-pressed") === "true") b.click();
      }
      const old = card.querySelector(".presentation");
      const names = visibleNames;
      if (old && old.getAttribute("data-names") !== names) {
        const replacement = presentation(p);
        replacement.dataset.names = names;
        old.replaceWith(replacement);
      }
      const opts = card.querySelectorAll(":scope > .pointChoice");
      p.options.forEach((o, j) => {
        if (opts[j + 1])
          (opts[j + 1] as HTMLElement).hidden = hidden.has(o.source);
      });
    });
    const groups = view === "session" ? agenda(active()) : [];
    const points = groups.length ? groups.flatMap((g) => g.points) : active();
    const pos = Math.max(
      0,
      points.findIndex((p) => p.key === selected),
    );
    const current = points[pos];
    if (current) selected = current.key;
    desk.dataset.view = view;
    if (!panel.points.length && wideViews.includes(view)) {
      signature.hidden = true;
      if (view !== "session") return start();
    } else if (view === "points" && !panel.points.length) {
      // Filters and history are about points, and there are none.
      signature.hidden = historyBox.hidden = true;
      return host.branches().length < 2
        ? start()
        : desk.append(node("p", t.empty));
    } else if (view !== "lens") desk.append(filters());
    // The lens goes from article to article instead.
    if (current && view !== "lens") {
      const step = (delta: number) => {
        const target = points[pos + delta];
        selected = target.key;
        lensAt = "";
        if (view === "points") open(target);
        paint();
        desk.querySelector(".chosen")?.scrollIntoView({ block: "nearest" });
        host.reveal(blockOf(target));
      };
      const prev = iconButton(
          "up",
          tr("Previous point", "Point précédent"),
          () => step(-1),
        ),
        next = iconButton("down", tr("Next point", "Point suivant"), () =>
          step(1),
        );
      prev.disabled = !pos;
      next.disabled = pos === points.length - 1;
      const place = tools(
        node("strong", `${tr("Point", "Point")} ${pos + 1} / ${points.length}`),
        prev,
        next,
      );
      place.classList.add("placeBar");
      desk.prepend(place);
    }
    if (view === "lens") {
      lens(current);
      return;
    }
    const getCard = (p: Point) => cards[panel.points.indexOf(p)];
    if (view === "session") {
      const stats = Object.entries(t.states).flatMap(([state, name]) => {
        const count = panel.points.filter(
          (p) => (p.decision?.state ?? "open") === state,
        ).length;
        if (!count) return [];
        const part = node("span", name + " · " + count, "pointState");
        part.dataset.state = state;
        return [part];
      });
      const standing = node("div", "", "standing");
      standing.append(...stats);
      desk.append(standing);
      const edits = host.edits();
      if (edits.length)
        desk.append(
          node(
            "h3",
            tr("Uncommitted edits", "Modifications non validées") +
              " · " +
              edits.length,
          ),
          ...edits,
        );
      desk.append(compareTime());
      if (!host.locked()) {
        const agreed = panel.points.filter(settled).length;
        const message = tr(
          "Session · " +
            agreed +
            " settled, " +
            (panel.points.length - agreed) +
            " unresolved",
          "Séance · " +
            agreed +
            " réglés, " +
            (panel.points.length - agreed) +
            " en suspens",
        );
        desk.append(
          tools(
            button(
              tr("Close session", "Clore la séance"),
              () => preview({ mode: "close-session" }, message),
              true,
            ),
          ),
        );
      }
    }
    if (view === "columns") {
      const wrap = node("div", "", "columnWrap"),
        table = node("table"),
        header = table.createTHead().insertRow();
      const names = visible();
      const columns = together
        ? alike(names, points)
        : names.map((name) => [name]);
      // The first column stays in view: the original, or the source that is pinned.
      const pinned = names[0] === pin;
      const heads = columns.map(namesOf);
      const original = node("span", t.original);
      for (const head of [
        ...(pinned ? [heads[0], original] : [original, heads[0]]),
        ...heads.slice(1),
        node("span", tr("Compromise", "Compromis")),
      ]) {
        if (!head) continue;
        const cell = node("th");
        cell.append(head);
        header.append(cell);
      }
      const body = table.createTBody();
      const send = button("", () => proposeWritten(points), true);
      const review = () => {
        const count = points.filter(written).length;
        send.hidden = !count;
        send.textContent = t.preview + " · " + count;
      };
      const titles = new Map(articles(panel.doc).map((g) => [g.id, g.title]));
      const several = new Set(points.map(section)).size > 1;
      let last = "";
      for (const p of points) {
        if (several && section(p) !== last) {
          last = section(p);
          const head = node("th", titles.get(last) ?? t.first);
          head.colSpan = columns.length + 2;
          head.scope = "colgroup";
          const group = body.insertRow();
          group.className = "articleRow";
          group.append(head);
        }
        const row = body.insertRow();
        row.dataset.point = p.key;
        row.onclick = () => pick(p);
        const said = columns.map(([name]) => variant(p, name));
        const base = [
          node("p", wording(p.base, p.key.split(".")[1])),
          node("small", "№ " + p.number),
        ];
        if (pinned) row.insertCell().append(said.shift()!);
        row.insertCell().append(...base);
        for (const cell of said) row.insertCell().append(cell);
        row.insertCell().append(compromise(p, review), getCard(p));
      }
      wrap.append(table);
      review();
      if (points.length) desk.append(tools(send), wrap);
      if (columns.length < names.length || !together) {
        const fold = button(
          tr("Group identical positions", "Regrouper les positions identiques"),
          () => {
            together = !together;
            paint();
          },
        );
        fold.setAttribute("aria-pressed", String(together));
        fold.classList.add("foldSame");
        wrap.before(fold);
      }
      // Beside the arrows, so that the table starts higher.
      desk.querySelector(".placeBar strong")?.after(
        ...(["docx", "pdf"] as const).map((format) => {
          const action = button("", () =>
            run(() =>
              host.columns(
                names,
                points.map((p) => p.key),
                panel.head,
                format,
              ),
            ),
          );
          action.append(iconOf("out"), format === "pdf" ? "PDF" : "Word");
          action.title = tr(
            `Export visible columns (.${format})`,
            `Exporter les colonnes visibles (.${format})`,
          );
          action.setAttribute("aria-label", action.title);
          return action;
        }),
      );
    } else if (view === "session") {
      if (points.length) meeting(groups, getCard);
    } else {
      const list = node("div", "", "pointList");
      for (const p of points) {
        const row = node("section", "", "pointRow");
        row.dataset.point = p.key;
        row.onclick = () => pick(p);
        if (view === "changes") {
          if (p.key.endsWith(".place"))
            row.append(
              node("p", t.original + " · " + wording(p.base, "place")),
            );
          const names = visible();
          const some = names.filter((name) => position(p, name));
          for (const same of alike(some, [p])) {
            const i = names.indexOf(same[0]);
            const head = node(
              "h4",
              ["●", "◆", "▲", "■", "✦", "◉"][i % 6] + " ",
              "party" + (i % 6),
            );
            head.append(namesOf(same));
            row.append(head, variant(p, same[0]));
          }
        }
        row.append(getCard(p));
        list.append(row);
      }
      desk.append(list);
    }
    if (!points.length) desk.append(node("p", t.empty));
    if (current) pick(current);
  }
  // ---- The agenda of a meeting ----

  type Group = {
    kind: "topic" | "parked" | "settled";
    topic: string;
    points: Point[];
  };
  const kindOf = (p: Point): Group["kind"] =>
    settled(p)
      ? "settled"
      : p.decision?.state === "parked"
        ? "parked"
        : "topic";
  /** Topics in the order chosen for the meeting, then what is carried forward and what is settled. */
  function agenda(points: Point[]): Group[] {
    const { order = [], topics = {} } =
      kept(host.file).agenda?.[host.branch] ?? {};
    const titles = new Map(articles(panel.doc).map((g) => [g.id, g.title]));
    // A point that is new since then follows the others, in the order of the text.
    const rank = (p: Point) => {
      const at = order.indexOf(p.key);
      return at < 0 ? order.length + panel.points.indexOf(p) : at;
    };
    const groups: Group[] = [];
    for (const p of [...points].sort((a, b) => rank(a) - rank(b))) {
      const kind = kindOf(p);
      const topic =
        kind === "topic"
          ? topics[p.key] || titles.get(section(p)) || t.first
          : "";
      const known = groups.find((g) => g.kind === kind && g.topic === topic);
      if (known) known.points.push(p);
      else groups.push({ kind, topic, points: [p] });
    }
    const place = { topic: 0, parked: 1, settled: 2 };
    return groups.sort((a, b) => place[a.kind] - place[b.kind]);
  }
  function keepAgenda(
    change: (all: Point[], topics: Record<string, string>) => Point[] | void,
  ) {
    const all = agenda(panel.points).flatMap((g) => g.points);
    keep(host.file, (kept) => {
      const old = kept.agenda?.[host.branch];
      const topics = { ...old?.topics };
      const order = (change(all, topics) ?? all).map((p) => p.key);
      (kept.agenda ??= {})[host.branch] = { order, topics };
    });
    paint();
  }
  function meeting(groups: Group[], card: (p: Point) => HTMLElement) {
    const box = node("section", "", "agenda");
    box.setAttribute("aria-label", tr("Agenda", "Ordre du jour"));
    box.append(
      node("h3", tr("Agenda", "Ordre du jour")),
      node(
        "p",
        tr(
          "The order and the topics stay on this device.",
          "L’ordre et les thèmes restent sur cet appareil.",
        ),
        "pointHint",
      ),
    );
    const own = groups.filter((g) => g.kind === "topic");
    const arrow = (up: boolean, name: string, id: string, go?: () => void) => {
      const b = iconButton(up ? "up" : "down", name, () => {
        go?.();
        // The same button again, or the other one at the end of the list.
        const again = [
          ...desk.querySelectorAll<HTMLButtonElement>("[data-move]"),
        ].filter((other) => other.dataset.move!.slice(1) === id);
        (
          again.find(
            (o) => !o.disabled && o.dataset.move![0] === (up ? "u" : "d"),
          ) ?? again.find((o) => !o.disabled)
        )?.focus();
      });
      b.dataset.move = (up ? "u" : "d") + id;
      b.disabled = !go;
      return b;
    };
    /** Put these points before or after those. */
    const shift = (moved: Point[], beside: Point[], after: boolean) => () =>
      keepAgenda((all) => {
        const rest = all.filter((p) => !moved.includes(p));
        const at = after
          ? Math.max(...beside.map((p) => rest.indexOf(p))) + 1
          : Math.min(...beside.map((p) => rest.indexOf(p)));
        return [...rest.slice(0, at), ...moved, ...rest.slice(at)];
      });
    for (const group of groups) {
      const part = node("section", "", "agendaGroup");
      part.dataset.kind = group.kind;
      const head = node("header");
      if (group.kind === "topic") {
        const i = own.indexOf(group);
        const [before, after] = [own[i - 1], own[i + 1]];
        const name = node("input");
        name.value = group.topic;
        name.setAttribute("aria-label", tr("Topic", "Thème"));
        name.onkeydown = (event) => {
          if (event.key === "Enter" && !event.isComposing) name.blur();
        };
        name.onchange = () =>
          keepAgenda((_, topics) => {
            for (const p of group.points) topics[p.key] = name.value.trim();
          });
        head.append(
          name,
          arrow(
            true,
            tr("Move the topic up", "Monter le thème"),
            "topic " + group.topic,
            before && shift(group.points, before.points, false),
          ),
          arrow(
            false,
            tr("Move the topic down", "Descendre le thème"),
            "topic " + group.topic,
            after && shift(group.points, after.points, true),
          ),
        );
      } else
        head.append(
          node(
            "h4",
            group.kind === "parked"
              ? tr("Carried forward", "Reporté à une prochaine séance")
              : tr("Settled", "Réglé"),
          ),
          node("small", String(group.points.length)),
        );
      part.append(head);
      group.points.forEach((p, i) => {
        const row = node("section", "", "pointRow");
        row.dataset.point = p.key;
        row.onclick = () => pick(p);
        const [before, after] = [group.points[i - 1], group.points[i + 1]];
        const bar = tools(
          arrow(
            true,
            tr("Move the point up", "Monter le point"),
            p.key,
            before && shift([p], [before], false),
          ),
          arrow(
            false,
            tr("Move the point down", "Descendre le point"),
            p.key,
            after && shift([p], [after], true),
          ),
        );
        if (group.kind === "topic") {
          const fresh = "\n";
          const other = choices(
            tr("Topic of the point", "Thème du point"),
            [
              ...own.map((g) => [g.topic, g.topic] as [string, string]),
              [fresh, tr("New topic…", "Nouveau thème…")],
            ],
            group.topic,
            (topic) => {
              let name = topic;
              if (topic === fresh) {
                const start = tr("New topic", "Nouveau thème");
                name = start;
                for (let n = 2; own.some((g) => g.topic === name); n++)
                  name = `${start} ${n}`;
              }
              const last = own.find((g) => g.topic === name)?.points.at(-1);
              keepAgenda((all, topics) => {
                topics[p.key] = name;
                // It joins the others at their end.
                const rest = all.filter((other) => other !== p);
                const at = last ? rest.indexOf(last) + 1 : rest.length;
                return [...rest.slice(0, at), p, ...rest.slice(at)];
              });
              if (topic !== fresh) return;
              const field = [
                ...desk.querySelectorAll<HTMLInputElement>(
                  ".agenda header input",
                ),
              ].find((input) => input.value === name);
              field?.focus();
              field?.select();
            },
          );
          bar.append(other);
        }
        bar.classList.add("agendaTools");
        row.append(bar);
        // Why it waits is what the next meeting needs first.
        if (group.kind === "parked") {
          const { reason, condition } = p.decision!;
          row.append(
            node(
              "p",
              [
                reason && t.reason + " · " + reason,
                condition && t.condition + " · " + condition,
              ]
                .filter(Boolean)
                .join(" · ") ||
                tr("No reason was given.", "Aucun motif indiqué."),
              "agendaReason",
            ),
          );
        }
        row.append(card(p));
        part.append(row);
      });
      box.append(part);
    }
    desk.append(box);
  }
  /** Without points, Compare shows how the branches differ, and says what to do next. */
  async function start() {
    const box = node("div", "", "startCompare");
    desk.append(box);
    const lead = (title: string, text: string, ...actions: HTMLElement[]) =>
      box.append(node("h3", title), node("p", text), tools(...actions));
    if (host.branches().length < 2)
      return lead(
        tr("One version so far", "Une seule version pour l’instant"),
        tr(
          "DocGit shows where versions differ, side by side. Add a second one: a branch for another wording, or a copy that someone sent back.",
          "DocGit montre côte à côte ce qui sépare des versions. Ajoutez-en une deuxième\u00a0: une branche pour une autre rédaction, ou une copie que quelqu’un vous a renvoyée.",
        ),
        button(
          tr("New branch", "Nouvelle branche"),
          () => host.go("branch"),
          true,
        ),
        button(tr("Import a copy", "Importer une copie"), () =>
          host.go("import"),
        ),
      );
    let live: Live;
    try {
      live = await host.run({ do: "differ" });
    } catch (e) {
      if (box.isConnected) alert.textContent = String(e);
      return;
    }
    if (!box.isConnected) return;
    const others = live.sources.filter((s) => s !== host.branch);
    if (!live.points.length)
      return lead(
        tr("The branches have the same text", "Les branches ont le même texte"),
        tr(
          "Edit and commit on one of them. The passages that differ then show here.",
          "Modifiez l’une d’elles, puis validez. Les passages différents apparaîtront ici.",
        ),
        button(tr("Write", "Rédiger"), host.leave, true),
      );
    // The branch that has not moved is the one that can receive the others.
    const target = live.same.includes("main") ? "main" : live.same[0];
    const next = others.length
      ? button(
          tr("Settle on ", "Trancher sur ") + host.branch,
          () =>
            preview(
              { mode: "take", sources: others },
              t.take + " · " + others.join(", "),
            ),
          true,
        )
      : button(
          tr("Go to ", "Aller sur ") + target,
          () => host.go({ open: target }),
          true,
        );
    (next as HTMLButtonElement).disabled = !!others.length && host.locked();
    lead(
      tr("How the branches differ", "Ce qui sépare les branches"),
      others.length
        ? host.locked()
          ? t.uncommitted
          : tr(
              "Nothing is decided yet. Settling makes a point of each passage, to choose or write a wording.",
              "Rien n’est encore décidé. Trancher fait un point de chaque passage, pour choisir ou écrire une formulation.",
            )
        : tr(
            `Only ${host.branch} has changed. Go to ${target} to choose what it takes in.`,
            `Seule ${host.branch} a changé. Allez sur ${target} pour choisir ce qu’elle reprend.`,
          ),
      next,
    );
    const wrap = node("div", "", "columnWrap");
    const table = node("table");
    const header = table.createTHead().insertRow();
    for (const name of [t.original, ...live.sources])
      header.append(node("th", name));
    const body = table.createTBody();
    for (const p of live.points) {
      const row = body.insertRow();
      row.insertCell().append(node("p", wording(p.base, p.key.split(".")[1])));
      for (const name of live.sources) {
        const cell = row.insertCell();
        cell.append(variant(p, name));
        const source = p.options.find((o) => o.source === name);
        if (
          source &&
          name !== host.branch &&
          !panel.points.some((pt) => pt.key === p.key)
        ) {
          const label = tr("Take this change", "Reprendre ce changement");
          const take = button(label, () =>
            preview(
              {
                mode: "pick",
                source: name,
                key: p.key,
                version: source.commit,
              },
              label + " · " + name,
            ),
          );
          take.disabled = host.locked();
          cell.append(take);
        }
      }
    }
    wrap.append(table);
    box.append(wrap);
  }
  /** The compromise of a point, which can be written in its place in the table. */
  function compromise(p: Point, changed: () => void): HTMLElement {
    const facet = p.key.split(".")[1];
    const current = p.decision?.value ?? p.base;
    const write = writers.get(p.key);
    if (!write || settled(p)) return node("p", wording(current, facet));
    const known = current.empty ? "" : current.text;
    const start = () => written(p) || known;
    const cell = button("", () => {
      const text = node("textarea");
      text.setAttribute("aria-label", tr("Compromise", "Compromis"));
      text.value = start().replaceAll(BREAK, "\n");
      text.rows = 1;
      const fit = () => {
        text.style.height = "auto";
        text.style.height = text.scrollHeight + "px";
      };
      text.oninput = fit;
      let done = false;
      const finish = (keep: boolean, focus: boolean) => {
        if (done) return;
        done = true;
        if (keep) {
          const next = text.value.trim().replace(/\r?\n/g, BREAK);
          // Writing the current wording again proposes nothing.
          write(next === known ? "" : next);
        }
        label();
        text.replaceWith(cell);
        if (focus) cell.focus();
        changed();
      };
      text.onblur = () => finish(true, false);
      text.onkeydown = (event) => {
        if (event.isComposing) return;
        const enter = event.key === "Enter" && !event.shiftKey;
        if (!enter && event.key !== "Escape") return;
        event.preventDefault();
        event.stopPropagation();
        finish(enter, true);
      };
      cell.replaceWith(text);
      fit();
      text.focus();
    });
    cell.className = "wording";
    cell.title = tr(
      "Click to write. Enter keeps it, Escape leaves it as it was.",
      "Cliquez pour rédiger. Entrée conserve le texte, Échap le laisse tel quel.",
    );
    const label = () => {
      cell.textContent = start() || t.none;
      cell.classList.toggle("draft", !!written(p));
    };
    label();
    return cell;
  }
  /** Everything written in the table becomes one reviewed change. */
  function proposeWritten(points: Point[]) {
    const wordings = Object.fromEntries(
      points.filter(written).map((p) => [p.key, written(p)]),
    );
    const count = Object.keys(wordings).length;
    preview(
      { mode: "proposed", wordings },
      t.propose + " · " + count + " " + "passage" + (count > 1 ? "s" : ""),
    );
  }
  /** Open the card of a point, and close the others. */
  function open(p: Point) {
    opened = p.key;
    cards.forEach((card, i) => {
      (card as HTMLDetailsElement).open = panel.points[i] === p;
    });
  }
  async function reload() {
    const now = wanted;
    const locked = host.locked();
    const scroll = goBack ? 0 : root.scrollTop;
    const next = await host.run({ do: "points" });
    if (closed) return;
    panel = next;
    loaded = now;
    locations = new Map();
    for (const g of articles(panel.doc))
      for (const b of g.blocks) {
        locations.set(b.id, g.id);
        for (const c of b.rows?.flat() ?? []) locations.set(c.id, g.id);
      }
    reset();
    disposers.forEach((f) => f());
    disposers = [];
    intake.replaceChildren();
    if (locked && (panel.points.length || host.branches().length > 1))
      body.append(node("p", t.uncommitted, "pointWarning"));
    else {
      author.input.required = true;
      const names = host.branches().filter((name) => name !== host.branch);
      if (names.length) {
        intake.append(node("summary", t.sources));
        const selected = new Set<string>();
        const pick = tools();
        const action = (mode: "take" | "merge") =>
          preview(
            { mode, sources: [...selected] },
            t[mode] + " · " + [...selected].join(", "),
          );
        const take = button(t.take, () => action("take"), true);
        const merge = button(t.merge, () => action("merge"));
        take.disabled = merge.disabled = true;
        for (const name of names) {
          const b = button(name, () => {
            if (selected.has(name)) selected.delete(name);
            else selected.add(name);
            b.setAttribute("aria-pressed", String(selected.has(name)));
            take.disabled = merge.disabled = !selected.size;
          });
          b.setAttribute("aria-pressed", "false");
          pick.append(b);
        }
        intake.append(pick, node("p", t.hint, "pointHint"), tools(take, merge));
        intake.open = !panel.points.length;
      }
    }
    const saved = kept(host.file).columns?.[host.branch];
    if (!order.length) order = saved?.order ?? [];
    pin = saved?.pin ?? "";
    order = [...new Set([...order, ...Object.keys(panel.sources)])].filter(
      (s) => Object.hasOwn(panel.sources, s),
    );
    writers.clear();
    cards = Array.from(
      list(panel.points, !locked).querySelectorAll<HTMLElement>(
        ":scope > details",
      ),
    );
    cards.forEach((card, i) => {
      const p = panel.points[i];
      card.append(node("div", "", "presentation"));
      card.append(node("small", "№ " + p.number));
      card.addEventListener("focusin", () => pick(p));
      // Opening a point shows its place on the page. The click comes before the card opens.
      const summary = card.querySelector("summary")!;
      summary.addEventListener("click", () => {
        const opens = !(card as HTMLDetailsElement).open;
        opened = opens ? p.key : "";
        if (!opens) return;
        pick(p);
        host.reveal(blockOf(p));
      });
      if (p.key === opened) (card as HTMLDetailsElement).open = true;
    });
    historyBox = origins();
    body.append(desk, intake, historyBox);
    if (!locked) {
      signature.open = !author.input.value.trim();
      author.input.dispatchEvent(new Event("input"));
      body.append(signature);
    }
    paint();
    root.scrollTop = scroll;
  }
  return {
    /** Show one of the views. */
    show(next: View, at?: string) {
      if (at) lensAt = at;
      if (view === next && !at) return;
      view = next;
      if (goBack && view === "agent") goBack();
      if (!goBack) paint();
      else root.classList.toggle("full", wideViews.includes(view));
    },
    /** What waits behind the tabs has changed. */
    badges() {
      if (nav.childElementCount) switcher();
    },
    get view() {
      return view;
    },
    /** The project is now in this state. Read it again if that is a new one. */
    refresh(state: string) {
      wanted = state;
      if (loaded !== wanted) run(reload);
    },
    /** The caret of the page went to this passage, in this article. */
    follow(block: string, heading: string) {
      if (!panel || goBack || busy) return;
      if (view === "lens") {
        if (heading === lensAt) return;
        lensAt = heading;
        selected = active().find((p) => section(p) === lensAt)?.key ?? selected;
        paint();
      } else if (view === "points") {
        const here = active().filter((p) => blockOf(p) === block);
        const target = here.find((p) => p.key === selected) ?? here[0];
        if (!target || target.key === opened) return;
        pick(target);
        open(target);
        host.reveal(block, false);
        desk.querySelector(".chosen")?.scrollIntoView({ block: "nearest" });
      }
    },
    close() {
      closed = true;
      lensDestroy?.();
      release?.();
      disposers.forEach((f) => f());
      root.onkeydown = null;
      host.agent.element.remove();
      root.replaceChildren();
    },
  };
}
