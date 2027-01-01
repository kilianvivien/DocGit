import type { History, Station } from "./tracks.js";

type Passage = { id: string; text: string; position: number; note: boolean };
type Point = {
  key: string;
  number: string;
  topic?: string;
  state: string;
  text: string;
  reason?: string;
  condition?: string;
  by?: string;
  changed?: boolean;
};
type Snapshot = { rows: Passage[]; points: Point[]; error?: string };
type Host = {
  history: History;
  selected: string;
  branch: string;
  french: boolean;
  read: (request: object) => Promise<Snapshot>;
  jump: (id: string, passage?: string) => void;
  save: (text: string) => void;
};
function node<K extends keyof HTMLElementTagNameMap>(tag: K, text = "") {
  const el = document.createElement(tag);
  el.textContent = text;
  return el;
}
function button(text: string, run: () => void) {
  const el = node("button", text);
  el.type = "button";
  el.className = "plain";
  el.onclick = run;
  return el;
}
function field(name: string, input: HTMLElement) {
  const el = node("label", name);
  input.setAttribute("aria-label", name);
  el.append(input);
  return el;
}
function options(entries: [string, string][], value: string) {
  const el = node("select");
  for (const [id, text] of entries) el.add(new Option(text, id));
  el.value = value;
  return el;
}
const nameOf = (s: Station) =>
  s.message.split("\n")[0] + " · " + s.id.slice(0, 8);

// Follow the first parent so that a merged proposal only enters the minutes
// when it appeared on this negotiating branch.
function lineage(index: Map<string, Station>, tip: Station) {
  const path: Station[] = [];
  let current: Station | undefined = tip;
  while (current) {
    path.push(current);
    current = index.get(current.parents[0]);
  }
  return path.reverse();
}

export function explore(host: Host) {
  const t = (en: string, fr: string) => (host.french ? fr : en);
  const { stations, lines } = host.history;
  const index = new Map(stations.map((s) => [s.id, s]));
  const live = lines.filter((l) => l.live && l.head !== null);
  const heads = new Map(live.map((l) => [l.name, stations[l.head!]]));
  const head = (branch: string) => heads.get(branch)!;
  const seed = index.get(host.selected) ?? head(host.selected.slice(1));
  const dlg = node("dialog");
  dlg.id = "explore";
  const title = node("h2", t("Explore history", "Explorer l’historique"));
  title.id = "exploreTitle";
  dlg.setAttribute("aria-labelledby", title.id);
  const close = button(t("Close", "Fermer"), () => dlg.close());
  const top = node("header");
  top.append(title, close);
  const mode = options(
    [
      ["search", t("Search versions", "Rechercher dans les versions")],
      ["follow", t("Follow a clause", "Suivre une clause")],
      ["minutes", t("Session minutes", "Compte rendu de séance")],
    ],
    "search",
  );
  mode.setAttribute("aria-label", title.textContent!);
  const form = node("form"),
    controls = node("div"),
    status = node("p"),
    results = node("div");
  controls.className = "exploreFields";
  results.className = "exploreResults";
  status.setAttribute("role", "status");
  const go = node("button");
  go.className = "prime";
  form.append(controls, go);
  dlg.append(top, mode, form, status, results);
  document.body.append(dlg);
  let turn = 0;
  const clear = () => {
    turn++;
    results.replaceChildren();
    status.textContent = "";
    go.disabled = false;
  };
  dlg.onclose = () => {
    clear();
    dlg.remove();
  };
  const jump = (s: Station, caption = nameOf(s), passage?: string) =>
    button(caption, () => {
      dlg.close();
      host.jump(s.id, passage);
    });
  const empty = t("No results.", "Aucun résultat.");
  const versions = [...stations]
    .reverse()
    .map((s): [string, string] => [s.id, nameOf(s)]);
  const tip = options(versions, seed.id);
  const base = node("select");
  function boundaries() {
    clear();
    const path = lineage(index, index.get(tip.value)!).reverse();
    base.replaceChildren(...path.map((s) => new Option(nameOf(s), s.id)));
    const prior = path
      .slice(1)
      .find((s) => s.message.includes("DocGit-Kind: close-session"));
    base.value = (prior ?? path[path.length - 1]).id;
  }
  const scope = options(
    [
      ["", t("All branches and tags", "Toutes les branches et étiquettes")],
      ...live.map((l): [string, string] => [l.name, l.name]),
    ],
    "",
  );
  const query = node("input");
  query.type = "search";
  const choices = node("select");
  const label = (p: Passage) =>
    "§ " +
    p.position +
    (p.note ? t(" (note)", " (note)") : "") +
    " · " +
    p.text;
  const stale = Symbol();
  async function run(
    task: (
      get: (s: Station, kind?: string, q?: string) => Promise<Snapshot>,
    ) => Promise<void>,
  ) {
    clear();
    const ticket = turn;
    go.disabled = true;
    status.textContent = t("Reading versions…", "Lecture des versions…");
    const get = async (s: Station, kind = "passages", query = "") => {
      const answer = await host.read({
        do: "snapshot",
        kind,
        commit: s.id,
        query,
      });
      if (ticket !== turn || !dlg.open) throw stale;
      if (answer.error) throw Error();
      return answer;
    };
    try {
      await task(get);
    } catch (e) {
      if (e !== stale) {
        results.replaceChildren();
        status.textContent = t(
          "Could not read this history. Try again.",
          "Lecture impossible. Réessayez.",
        );
      }
    } finally {
      if (ticket === turn) go.disabled = false;
    }
  }
  function search() {
    const words = query.value.trim();
    if (!words) return;
    const reachable = new Set<string>();
    if (scope.value) {
      const pending = [head(scope.value).id];
      while (pending.length) {
        const id = pending.pop()!;
        if (reachable.has(id)) continue;
        reachable.add(id);
        pending.push(...index.get(id)!.parents);
      }
    }
    const path = stations.filter((s) => !scope.value || reachable.has(s.id));
    void run(async (get) => {
      const groups = new Map<
        string,
        {
          first: Station;
          last: Station;
          lastId: string;
          passage: Passage;
          count: number;
        }
      >();
      for (const [i, s] of path.entries()) {
        if (i % 25 === 0)
          status.textContent =
            t("Searching", "Recherche") + " · " + (i + 1) + " / " + path.length;
        const seen = new Set<string>();
        for (const passage of (await get(s, "passages", words)).rows) {
          const text = passage.text;
          if (seen.has(text)) continue;
          seen.add(text);
          const group = groups.get(text);
          if (group) {
            group.last = s;
            group.lastId = passage.id;
            group.count++;
          } else
            groups.set(text, {
              first: s,
              last: s,
              lastId: passage.id,
              passage,
              count: 1,
            });
        }
      }
      status.textContent = groups.size
        ? t("Distinct passages", "Passages distincts") + " · " + groups.size
        : empty;
      for (const [text, { first, last, lastId, count, passage }] of groups) {
        const row = node("article");
        row.append(
          node("p", text),
          node("small", count + (count === 1 ? " version" : " versions")),
          jump(first, t("First", "Début") + " · " + nameOf(first), passage.id),
        );
        if (first !== last)
          row.append(
            jump(last, t("Last", "Fin") + " · " + nameOf(last), lastId),
          );
        row.append(
          button(t("Follow", "Suivre"), () => {
            mode.value = "follow";
            tip.value = first.id;
            setup(passage.id);
          }),
        );
        results.append(row);
      }
    });
  }
  const continuation = node("select");
  function passages(pin?: string) {
    const start = index.get(tip.value)!;
    const eligible = live.filter((l) =>
      lineage(index, head(l.name)).includes(start),
    );
    continuation.replaceChildren(
      ...eligible.map((l) => new Option(l.name, l.name)),
    );
    if (!eligible.length)
      continuation.add(
        new Option(t("Up to this version", "Jusqu’à cette version"), ""),
      );
    else if (eligible.some((l) => l.name === (scope.value || host.branch)))
      continuation.value = scope.value || host.branch;
    choices.replaceChildren();
    choices.disabled = true;
    void run(async (get) => {
      const rows = (await get(index.get(tip.value)!)).rows.filter((r) =>
        r.text.trim(),
      );
      for (const p of rows)
        choices.add(new Option(label(p).slice(0, 140), p.id));
      if (pin) choices.value = pin;
      choices.disabled = !rows.length;
      status.textContent = rows.length ? "" : empty;
    });
  }
  function follow() {
    if (!choices.value) return;
    const start = index.get(tip.value)!;
    const branchPath = lineage(
      index,
      continuation.value ? head(continuation.value) : start,
    );
    const path = branchPath.includes(start)
      ? branchPath
      : lineage(index, start);
    const at = path.indexOf(start),
      id = choices.value;
    void run(async (get) => {
      const initial = (await get(start)).rows.find((r) => r.id === id)!;
      const show = (s: Station, p: Passage, previous?: Passage) => {
        const row = node("article");
        row.append(jump(s, nameOf(s), p.id));
        if (previous) row.append(node("del", label(previous)));
        row.append(node("p", label(p)));
        return row;
      };
      // Walk back by identity and keep the first commit of each wording.
      let next = initial;
      let since = start;
      for (let i = at - 1; i >= 0; i--) {
        const p = (await get(path[i])).rows.find((r) => r.id === id);
        if (!p) break;
        if (p.text !== next.text || p.position !== next.position)
          results.prepend(show(since, next, p));
        next = p;
        since = path[i];
      }
      results.prepend(show(since, next));
      let current = initial;
      const dismissed = new Set<string>();
      let end = path[path.length - 1];
      for (let i = at + 1; i < path.length; i++) {
        const s = path[i],
          rows = (await get(s)).rows;
        const same = rows.find((p) => p.id === current.id);
        const words = current.text.trim();
        const candidates = rows.filter(
          (p) =>
            p === same ||
            (!dismissed.has(p.id) &&
              (p.text.trim() === words ||
                p.text.trim() === same?.text.trim() ||
                (p.text.trim().length > 0 &&
                  words.includes(p.text.trim()) &&
                  Math.abs(p.position - current.position) <= 1))),
        );
        let chosen = same;
        if (!same || candidates.length > 1) {
          const row = node("article");
          row.append(
            jump(s),
            node(
              "p",
              t(
                "This passage may have been split, copied or deleted. Choose the one that follows it.",
                "Ce passage a peut-être été divisé, copié ou supprimé. Choisissez celui qui le suit.",
              ),
            ),
          );
          const pick = node("select");
          pick.setAttribute(
            "aria-label",
            t("Possible successors", "Suites possibles"),
          );
          pick.add(
            new Option(t("Choose a passage…", "Choisir un passage…"), ""),
          );
          for (const p of new Set([...candidates, ...rows]))
            pick.add(new Option(label(p).slice(0, 160), p.id));
          results.append(row);
          row.append(pick);
          status.textContent = "";
          pick.focus();
          chosen = await new Promise<Passage | undefined>((resolve) => {
            pick.onchange = () => {
              if (pick.value) resolve(rows.find((r) => r.id === pick.value));
            };
            row.append(
              button(t("End here", "Arrêter ici"), () => resolve(undefined)),
            );
          });
          row.remove();
        }
        if (!chosen) {
          end = s;
          results.append(
            jump(s, t("End of trail", "Fin du suivi") + " · " + nameOf(s)),
          );
          break;
        }
        for (const candidate of candidates)
          if (candidate !== chosen) dismissed.add(candidate.id);
        if (
          current.text !== chosen.text ||
          current.position !== chosen.position ||
          current.id !== chosen.id
        )
          results.append(show(s, chosen, current));
        current = chosen;
      }
      status.textContent =
        t("Passage history", "Historique du passage") + " · " + nameOf(end);
    });
  }
  function minutes() {
    const path = lineage(index, index.get(tip.value)!);
    const at = path.findIndex((s) => s.id === base.value);
    if (at < 0) {
      clear();
      status.textContent = t(
        "Choose an earlier version of the same branch.",
        "Choisissez une version plus ancienne de la même branche.",
      );
      return;
    }
    void run(async (get) => {
      const groups = new Map<string, { point: Point; events: string[] }>();
      const states: Record<string, string> = {
        open: t("Open", "Ouvert"),
        proposed: t("Proposed", "Proposé"),
        agreed: t("Provisionally agreed", "Accord provisoire"),
        approved: t("Approved", "Approuvé"),
        parked: t("Parked", "Reporté"),
        conflict: t("Conflict", "Conflit"),
      };
      for (const s of path.slice(at)) {
        const points = (await get(s, "minutes")).points;
        const seen = new Set(points.map((p) => p.key));
        for (const [key, g] of groups)
          if (!seen.has(key) && g.point.state !== "absent") {
            g.point = { ...g.point, state: "absent" };
            g.events.push(
              nameOf(s) +
                " — " +
                t("No longer listed", "Ne figure plus dans la liste"),
            );
          }
        for (const p of points) {
          const old = groups.get(p.key);
          if (old && JSON.stringify(old.point) === JSON.stringify(p)) continue;
          const state =
            old && old.point.state !== "open" && p.state === "open"
              ? t("Reopened", "Rouvert")
              : (states[p.state] ?? p.state);
          const event = [
            nameOf(s) + " — " + state,
            p.by,
            p.text,
            p.reason && t("Reason: ", "Motif : ") + p.reason,
            p.condition && t("Condition: ", "Condition : ") + p.condition,
            p.changed && t("Positions changed", "Positions modifiées"),
          ]
            .filter(Boolean)
            .join(" · ");
          groups.set(p.key, {
            point: p,
            events: [...(old?.events ?? []), event],
          });
        }
      }
      if (!groups.size) {
        status.textContent = empty;
        return;
      }
      const heading =
        t("Session minutes", "Compte rendu de séance") +
        "\n" +
        nameOf(path[at]) +
        " → " +
        nameOf(path[path.length - 1]);
      const sections = new Map<string, string[]>();
      for (const { point: p, events } of groups.values()) {
        const topic = p.topic || t("Other points", "Autres points");
        const rows = sections.get(topic) ?? [];
        rows.push(
          "#" +
            p.number +
            " · " +
            (states[p.state] ?? t("No longer listed", "Retiré")) +
            "\n" +
            events.join("\n"),
        );
        sections.set(topic, rows);
      }
      const text = [
        heading,
        ...Array.from(sections, ([topic, rows]) =>
          [topic, ...rows].join("\n\n"),
        ),
      ].join("\n\n");
      status.textContent = t(
        "Contains reasons, conditions and earlier wording, but not your private notes.",
        "Contient les motifs, les conditions et les anciennes formulations, mais pas vos notes privées.",
      );
      results.append(
        node("p", text),
        button(
          t("Export minutes (.txt)", "Exporter le compte rendu (.txt)"),
          () => host.save(text),
        ),
      );
    });
  }
  function setup(pin?: string) {
    clear();
    const action = mode.value;
    query.required = action === "search";
    if (action === "search") {
      controls.replaceChildren(
        field(t("Words or figures", "Mots ou chiffres"), query),
        field(t("Search in", "Chercher dans"), scope),
      );
      go.textContent = t("Search", "Rechercher");
      query.focus();
    } else if (action === "follow") {
      controls.replaceChildren(
        field(t("Pin in version", "Épingler dans la version"), tip),
        field(t("Passage", "Passage"), choices),
        field(
          t("Continue on branch", "Continuer sur la branche"),
          continuation,
        ),
      );
      go.textContent = t("Follow", "Suivre");
      passages(pin);
    } else {
      controls.replaceChildren(
        field(t("From", "De"), base),
        field(t("To", "À"), tip),
      );
      boundaries();
      go.textContent = t("Preview minutes", "Aperçu du compte rendu");
    }
  }
  mode.onchange = () => setup();
  tip.onchange = () => (mode.value === "follow" ? passages() : boundaries());
  query.oninput =
    base.onchange =
    continuation.onchange =
    scope.onchange =
    choices.onchange =
      clear;
  form.onsubmit = (e) => {
    e.preventDefault();
    if (!go.disabled)
      (({ search, follow, minutes }) as Record<string, () => void>)[
        mode.value
      ]();
  };
  dlg.showModal();
  setup();
}
