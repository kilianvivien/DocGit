// The same sheet handles working branches and sources. Only a reviewed tree can be saved.
import { show, type Block } from "./editor.js";

const english = {
  title: "Points",
  close: "Close",
  empty: "No points on this branch.",
  sources: "Choose committed branches",
  take: "Take in positions",
  merge: "Merge branches",
  hint: "Take in a source to review its alternatives. Merge a working branch to apply independent edits and review conflicts.",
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
  choose:
    "Choose alternatives in the order to keep them, or write your own text.",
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
  commit: "Commit",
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
  close: "Fermer",
  empty: "Aucun point sur cette branche.",
  sources: "Choisir les branches validées",
  take: "Intégrer les positions",
  merge: "Fusionner les branches",
  hint: "Intégrez une source pour examiner ses variantes. Fusionnez une branche de travail pour appliquer les modifications indépendantes et examiner les conflits.",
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
    "Choisissez les variantes dans l’ordre souhaité ou rédigez un nouveau texte.",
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
  commit: "Commit",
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
  key: string;
  base: Choice;
  options: { source: string; value: Choice; commit: string }[];
  decision: Decision | null;
  conflicts: Decision[];
};
type Panel = {
  head: string;
  points: Point[];
  clauses: { id: string; text: string }[];
};
type Preview = { token: string; points: Point[]; doc: Block[] };
type Host = {
  french: boolean;
  branch: string;
  branches: string[];
  author: string;
  locked: boolean;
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
export function openPoints(host: Host) {
  const t = host.french ? french : english;
  const modal = document.querySelector<HTMLDialogElement>("#points")!;
  const body = node("div");
  const alert = node("p", "", "pointError");
  alert.setAttribute("role", "alert");
  const title = node("h2", t.title + " · " + host.branch);
  title.id = "pointsTitle";
  const close = button(t.close, () => modal.close());
  const author = field(t.author, host.author);
  let release: (() => void) | undefined;
  let busy = false;
  let panel: Panel;
  modal.replaceChildren(tools(title, close), alert, body);
  modal.oncancel = (e) => {
    if (busy) e.preventDefault();
  };
  modal.showModal();
  async function run(task: () => Promise<void>) {
    if (busy) return;
    busy = true;
    close.disabled = true;
    body.inert = true;
    alert.textContent = "";
    try {
      await task();
    } catch (e) {
      alert.textContent = String(e instanceof Error ? e.message : e);
    } finally {
      busy = false;
      body.inert = false;
      close.disabled = false;
    }
  }
  function reset() {
    release?.();
    release = undefined;
    body.replaceChildren();
    modal.scrollTop = 0;
    alert.textContent = "";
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
      const card = node("details");
      const summary = node("summary");
      summary.append(
        node("span", t.states[state], "pointState"),
        node("strong", t.facets[facet]),
        node(
          "span",
          (point.base.text || point.options[0]?.value.text || t.added).slice(
            0,
            120,
          ),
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
        const selected: string[] = [];
        const custom = field(t.custom),
          reason = field(t.reason, d?.reason),
          condition = field(t.condition, d?.condition);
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
              }),
            );
          }
          custom.input.oninput = () => {
            selected.length = 0;
            refresh();
          };
          refresh();
          if (facet === "text") card.append(node("p", t.choose, "pointHint"));
          card.append(choices);
          if (facet === "text") card.append(custom.label);
          card.append(reason.label, condition.label);
          const actions = tools(propose);
          if (state === "proposed")
            actions.append(
              button(t.agree, () => act("agreed", t.agree)),
              button(t.approve, () => act("approved", t.approve)),
            );
          if (state !== "parked")
            actions.append(button(t.park, () => act("parked", t.park)));
          if (d) actions.append(button(t.reopen, () => act("open", t.reopen)));
          card.append(actions);
        } else
          card.append(tools(button(t.reopen, () => act("open", t.reopen))));
      }
      box.append(card);
    }
    return box;
  }
  function preview(request: object, message: string) {
    if (!author.input.reportValidity()) return;
    run(async () => {
      const result: Preview = await host.run({
        do: "negotiate",
        head: panel.head,
        who: author.input.value,
        ...request,
      });
      const previous = Array.from(body.childNodes);
      const scroll = modal.scrollTop;
      body.replaceChildren(
        node("h3", t.preview),
        node("p", message),
        list(result.points, false),
        node("h3", t.result),
      );
      modal.scrollTop = 0;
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
            await reload();
          });
        },
        true,
      );
      body.append(
        doc,
        subject.label,
        tools(
          button(t.back, () => {
            reset();
            body.append(...previous);
            modal.scrollTop = scroll;
          }),
          commit,
        ),
      );
    });
  }
  function origins() {
    const section = node("details", "", "pointHistory");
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
  async function reload() {
    panel = await host.run({ do: "points" });
    reset();
    disposers.forEach((f) => f());
    disposers = [];
    if (host.locked) body.append(node("p", t.uncommitted, "pointWarning"));
    else {
      author.input.required = true;
      const names = host.branches.filter((name) => name !== host.branch);
      if (names.length) {
        body.append(node("h3", t.sources), node("p", t.hint, "pointHint"));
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
        body.append(pick, tools(take, merge));
      } else body.append(node("p", t.noBranches, "pointHint"));
      body.append(author.label);
    }
    body.append(list(panel.points, !host.locked), origins());
  }
  modal.onclose = () => {
    release?.();
    disposers.forEach((f) => f());
    modal.replaceChildren();
  };
  run(reload);
}
