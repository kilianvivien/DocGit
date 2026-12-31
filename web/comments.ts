// The discussions about the text, in the pane beside it. The core says where each one belongs now.
import { readable } from "./editor.js";
import { iconButton, iconOf } from "./icons.js";

/** Characters `from..to` of a block, or all of it. */
export type Spot = { block: string; from: number; to: number; whole?: boolean };
type Event = {
  id: string;
  do: "say" | "resolve" | "reopen" | "accept" | "reject" | "place" | "differ";
  who: string;
  time: number;
  text?: string;
};
export type Thread = {
  change?: import("./editor.js").Change;
  id: string;
  state: "open" | "resolved" | "accepted" | "rejected";
  places: Spot[];
  /** The words it was first about. */
  quote: string;
  /** The words proposed in their place. */
  instead?: string;
  events: Event[];
  /** Its words are gone, or nobody can say which ones they are. */
  lost?: boolean;
  /** About what a change took away, or about the page setup. */
  gone?: boolean;
  /** The passage beside which it stands. */
  near?: string;
  /** Closed on one branch, while another went on. */
  differs?: boolean;
  changed?: boolean;
};
/** The words that a new comment is about. */
export type Held = { places: Spot[]; quote: string; plain: boolean };

type Host = {
  french: boolean;
  /** Tells this branch of this project from all others. */
  place: string;
  threads: () => Thread[];
  author: () => string;
  /** Mark what is selected on the page, and tell what it is. */
  hold: () => Held | undefined;
  release: () => void;
  /** Mark a discussion on the page, and bring it into view. */
  choose: (id: string, scroll: boolean) => void;
  /** An error is given as words. */
  send: (request: object, who: string) => Promise<string>;
  accept: (thread: Thread, who: string) => Promise<string>;
  leave: () => void;
  /** A change as the lists of changes show it. */
  describe: (change: import("./editor.js").Change) => HTMLElement;
};

/** What was written and not yet sent. It outlasts the pane. */
const drafts = new Map<string, string>();
export const hasCommentDrafts = () => drafts.size > 0;

function node<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  className = "",
  ...inside: (string | Element)[]
) {
  const element = document.createElement(tag);
  element.className = className;
  element.append(...inside);
  return element;
}

export type Talk = ReturnType<typeof createTalk>;
export function createTalk(host: Host) {
  const tr = (en: string, fr: string) => (host.french ? fr : en);
  const root = node("div", "talk");
  const alert = node("p", "pointError");
  alert.setAttribute("role", "alert");
  const list = node("div", "threads");
  root.append(alert, list);
  let chosen = "";
  let closed = false;
  let by = "";
  let drawn = "";
  let busy = false;
  /** The comment being written. */
  let fresh: (Held & { suggest: boolean }) | undefined;
  const moment = new Intl.DateTimeFormat(host.french ? "fr" : "en", {
    dateStyle: "medium",
    timeStyle: "short",
  });

  const button = (text: string, run: () => void, className = "plain") => {
    const b = node("button", className, text);
    b.type = "button";
    b.onclick = (event) => {
      event.stopPropagation();
      run();
    };
    return b;
  };
  /** A field that keeps what is written in it. */
  function area(key: string, label: string, start = "", rows = 1) {
    const text = node("textarea");
    const at = `${host.place}\n${key}`;
    text.dataset.key = key;
    text.setAttribute("aria-label", label);
    text.placeholder = label;
    text.rows = rows;
    text.value = drafts.get(at) ?? start;
    const fit = () => {
      text.style.height = "auto";
      if (text.scrollHeight) text.style.height = text.scrollHeight + 2 + "px";
    };
    text.oninput = () => {
      drafts.set(at, text.value);
      fit();
    };
    text.onclick = (event) => event.stopPropagation();
    requestAnimationFrame(fit);
    return text;
  }
  const done = (...keys: string[]) => {
    for (const key of keys) drafts.delete(`${host.place}\n${key}`);
  };
  /** Asked for once, where the first words are signed. */
  function signature() {
    const input = node("input");
    input.setAttribute("aria-label", tr("Your name", "Votre nom"));
    input.placeholder = tr("Your name", "Votre nom");
    input.dataset.key = "name";
    input.hidden = !!host.author();
    return {
      input,
      name: () => {
        const name = host.author() || input.value.trim();
        if (!name) input.focus();
        return name;
      },
    };
  }
  async function run(task: () => Promise<string>, after?: () => void) {
    if (busy) return;
    busy = true;
    alert.textContent = "";
    try {
      const error = await task();
      alert.textContent = error;
      if (!error) after?.();
    } finally {
      busy = false;
      refresh();
    }
  }
  /** Ctrl or ⌘ and Enter send, as in a message. */
  const sending = (field: HTMLElement, go: () => void, stop?: () => void) =>
    (field.onkeydown = (event) => {
      if (event.isComposing) return;
      if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
        event.preventDefault();
        go();
      } else if (event.key === "Escape" && stop) {
        event.preventDefault();
        event.stopPropagation();
        stop();
      }
    });

  const quoted = (text: string) =>
    // A picture is quoted by the name of its file, which says nothing to a person.
    /^[0-9a-f]{64}$/.test(text)
      ? tr("Image", "Image")
      : readable(text).replace(/\s+/g, " ").trim() || "¶";
  const cut = (text: string) =>
    text.length > 160 ? text.slice(0, 157) + "…" : text;
  function wording(quote: string, instead: string) {
    const change = node("p", "proposal");
    if (quote) change.append(node("del", "", readable(quote)));
    if (quote && instead) change.append(" ");
    if (instead) change.append(node("ins", "", readable(instead)));
    return change;
  }

  function composer() {
    const { quote, suggest, places, plain } = fresh!;
    const card = node("section", "thread chosen");
    const words = area("words", tr("New wording", "Nouvelle rédaction"), quote);
    const text = area(
      "new",
      suggest
        ? tr("Why (optional)", "Pourquoi (facultatif)")
        : tr("Your comment", "Votre commentaire"),
      "",
      suggest ? 1 : 3,
    );
    const name = signature();
    const kinds = node("div", "pair");
    for (const [label, kind] of [
      [tr("Comment", "Commentaire"), false],
      [tr("New wording", "Nouvelle rédaction"), true],
    ] as const) {
      const b = button(label, () => {
        fresh = { ...fresh!, suggest: kind };
        waiting = kind ? "words" : "new";
        refresh();
      });
      b.setAttribute("aria-pressed", String(kind === suggest));
      // Only words of one paragraph can be written another way.
      b.disabled = kind && !plain;
      if (b.disabled)
        b.title = tr(
          "Select words within one paragraph, without its footnotes.",
          "Sélectionnez des mots d’un seul paragraphe, sans ses notes.",
        );
      kinds.append(b);
    }
    const stop = () => {
      fresh = undefined;
      done("new", "words");
      host.release();
      refresh();
      host.leave();
    };
    const go = () => {
      const who = name.name();
      if (!who) return;
      const instead = words.value.replace(/\r?\n/g, "\u2028");
      if (!suggest && !text.value.trim()) return text.focus();
      if (suggest && instead === quote) return words.focus();
      const request = {
        act: "start",
        places,
        text: text.value,
        ...(suggest && { instead }),
      };
      const known = new Set(host.threads().map((t) => t.id));
      run(
        () => host.send(request, who),
        () => {
          fresh = undefined;
          done("new", "words");
          host.release();
          closed = false;
          by = "";
          chosen = host.threads().find((t) => !known.has(t.id))?.id ?? "";
          host.choose(chosen, false);
        },
      );
    };
    for (const field of [words, text, name.input]) sending(field, go, stop);
    card.append(
      kinds,
      node("blockquote", "", cut(quoted(quote))),
      ...(suggest ? [words] : []),
      text,
      name.input,
      node(
        "div",
        "pointTools",
        button(
          suggest ? tr("Suggest", "Proposer") : tr("Comment", "Commenter"),
          go,
          "prime",
        ),
        button(tr("Cancel", "Annuler"), stop),
      ),
    );
    return card;
  }

  const acts: Record<string, string> = {
    resolve: tr("Resolved", "Réglé"),
    reopen: tr("Reopened", "Rouvert"),
    accept: tr("Accepted", "Accepté"),
    reject: tr("Declined", "Refusé"),
    place: tr("Placed again", "Repositionné"),
    differ: tr(
      "Closed on one branch, still open on another.",
      "Clos sur une branche, encore ouvert sur une autre.",
    ),
  };
  function message(event: Event) {
    const line = node("div", event.do === "say" ? "said" : "said act");
    const when = node("time", "", moment.format(event.time * 1000));
    if (event.who) line.append(node("strong", "", event.who), when);
    const text = [acts[event.do], event.text].filter(Boolean).join(" · ");
    if (text) line.append(node("p", "", text));
    return line;
  }

  function card(thread: Thread) {
    const open = thread.id === chosen;
    const box = node("section", "thread");
    box.classList.toggle("chosen", open);
    box.dataset.thread = thread.id;
    const [first, ...rest] = thread.events;
    const head = button("", () => pick(open ? "" : thread.id, true), "about");
    head.setAttribute("aria-expanded", String(open));
    const { quote, instead } = thread;
    // A change shows its own words.
    if (thread.change) head.append(host.describe(thread.change));
    else if (instead === undefined)
      head.append(node("blockquote", "", cut(quoted(quote))));
    else head.append(wording(quote, instead));
    box.append(head);
    if (thread.lost)
      box.append(
        node(
          "p",
          "state",
          thread.instead === undefined
            ? tr(
                "Choose a new place. These words were deleted, or appear more than once.",
                "Choisissez un nouvel emplacement. Ces mots ont été supprimés, ou apparaissent plusieurs fois.",
              )
            : tr(
                "Choose a new place. The words it changes were deleted.",
                "Choisissez un nouvel emplacement. Les mots qu’elle modifie ont été supprimés.",
              ),
        ),
      );
    else if (thread.gone && !thread.change?.page)
      box.append(
        node(
          "p",
          "state",
          tr("This passage was deleted.", "Ce passage a été supprimé."),
        ),
      );
    else if (thread.changed && thread.state === "open")
      box.append(
        node(
          "p",
          "state",
          tr("The words have changed since.", "Les mots ont changé depuis."),
        ),
      );
    if (first.text || instead === undefined || open) box.append(message(first));
    if (!open) {
      const said = rest.filter((e) => e.do === "say").length;
      const replies = tr(
        said > 1 ? "replies" : "reply",
        said > 1 ? "réponses" : "réponse",
      );
      const end = [
        thread.state === "open" ? "" : ending(thread.state),
        said ? `${said} ${replies}` : "",
        thread.differs ? acts.differ : "",
      ].filter(Boolean);
      if (end.length) box.append(node("small", "", end.join(" · ")));
      box.onclick = () => pick(thread.id, true);
      return box;
    }
    box.append(...rest.map(message));
    const key = "re " + thread.id;
    const reply = area(key, tr("Reply", "Répondre"));
    const name = signature();
    const act = (what: string, more: object = {}) => {
      const who = name.name();
      if (!who) return;
      const text = reply.value;
      run(
        () => host.send({ act: what, thread: thread.id, text, ...more }, who),
        () => done(key),
      );
    };
    const say = () => (reply.value.trim() ? act("say") : reply.focus());
    sending(reply, say);
    const tools = node("div", "pointTools");
    if (thread.state !== "open")
      tools.append(button(tr("Reopen", "Rouvrir"), () => act("reopen")));
    else if (thread.lost)
      tools.append(
        button(
          tr("Place on the selection", "Placer sur la sélection"),
          () => {
            const held = host.hold();
            host.release();
            if (held) act("place", { places: held.places });
          },
          "prime",
        ),
      );
    if (thread.state === "open") {
      const send = button(tr("Reply", "Répondre"), say);
      if (instead === undefined)
        tools.append(
          send,
          button(tr("Resolve", "Régler"), () => act("resolve")),
        );
      else {
        const accept = button(
          tr("Accept", "Accepter"),
          () => {
            const who = name.name();
            if (who) run(() => host.accept(thread, who));
          },
          "prime",
        );
        accept.disabled = !!thread.lost || !!thread.changed;
        if (!thread.lost) tools.append(accept);
        tools.append(
          button(tr("Decline", "Refuser"), () => act("reject")),
          send,
        );
      }
    }
    // The second click deletes. What was committed stays in the history.
    const remove = button(
      tr("Delete", "Supprimer"),
      () => {
        if (remove.dataset.sure) return act("remove");
        remove.dataset.sure = "true";
        remove.textContent = tr("Delete it?", "Supprimer ?");
      },
      "plain quiet",
    );
    tools.append(remove);
    if (thread.state === "open") box.append(reply);
    box.append(name.input, tools);
    return box;
  }
  const ending = (state: string) =>
    acts[{ resolved: "resolve", accepted: "accept" }[state] ?? "reject"];

  function pick(id: string, scroll = false) {
    chosen = id;
    host.choose(id, scroll);
    refresh();
  }

  const shown = () =>
    host
      .threads()
      .filter((t) => (t.state !== "open") === closed)
      .filter((t) => !by || t.events.some((e) => e.who === by));

  function refresh() {
    const threads = host.threads();
    // One that was just closed, or that another filter hides, has no mark in the text either.
    if (chosen && !shown().some((t) => t.id === chosen)) {
      chosen = "";
      host.choose("", false);
    }
    const now = JSON.stringify([
      threads,
      chosen,
      closed,
      by,
      fresh,
      host.author(),
    ]);
    if (now === drawn) return;
    drawn = now;
    const used = document.activeElement as HTMLTextAreaElement | null;
    const key = root.contains(used) ? used?.dataset.key : undefined;
    const caret = key && used!.selectionStart;
    const open = threads.filter((t) => t.state === "open").length;
    const parts: HTMLElement[] = [];
    const names = new Set(
      threads.flatMap((t) => t.events.map((e) => e.who)).filter(Boolean),
    );
    if (!names.has(by)) by = "";
    if (fresh) parts.push(composer());
    if (threads.length) {
      const bar = node("div", "pointTools");
      const views = node("div", "pair");
      for (const [name, count, on] of [
        [tr("Open", "Ouverts"), open, false],
        [tr("Closed", "Clos"), threads.length - open, true],
      ] as const) {
        const b = button(`${name} · ${count}`, () => {
          closed = on;
          refresh();
        });
        b.setAttribute("aria-pressed", String(closed === on));
        views.append(b);
      }
      bar.append(views);
      const arrows = node("div", "arrows");
      arrows.append(
        iconButton("plus", tr("New comment", "Nouveau commentaire"), () =>
          compose(),
        ),
        iconButton("up", tr("Previous comment", "Commentaire précédent"), () =>
          step(-1),
        ),
        iconButton("down", tr("Next comment", "Commentaire suivant"), () =>
          step(1),
        ),
      );
      if (names.size > 1) {
        const pickBy = node("select");
        pickBy.setAttribute("aria-label", tr("Person", "Personne"));
        pickBy.append(new Option(tr("Everyone", "Tous"), ""));
        for (const name of names) pickBy.append(new Option(name, name));
        pickBy.value = by;
        pickBy.onchange = () => {
          by = pickBy.value;
          refresh();
        };
        bar.append(pickBy);
      }
      bar.append(arrows);
      parts.push(bar);
    }
    parts.push(...shown().map(card));
    if (!shown().length && !fresh)
      parts.push(
        node(
          "div",
          "hello",
          iconOf("comment"),
          node(
            "p",
            "",
            tr(
              "Select words in the text, then comment on them or suggest a new wording.",
              "Sélectionnez des mots dans le texte, puis commentez-les ou proposez une autre rédaction.",
            ),
          ),
          node(
            "div",
            "pointTools",
            button(tr("Comment", "Commenter"), () => compose(), "prime"),
          ),
        ),
      );
    list.replaceChildren(...parts);
    ready();
    if (!key) return;
    const again = list.querySelector<HTMLTextAreaElement>(
      `[data-key="${key}"]`,
    );
    again?.focus();
    if (caret) again?.setSelectionRange(caret, caret);
  }

  /** The field to go to, once the pane has it. */
  let waiting = "";
  function ready() {
    if (!waiting || root.closest("[inert]") || !root.isConnected) return;
    const field = list.querySelector<HTMLTextAreaElement>(
      `[data-key="${waiting}"]`,
    );
    waiting = "";
    field?.focus();
    if (field?.dataset.key === "words") field.select();
  }

  /** Write about what is selected on the page. */
  function compose(suggest = false) {
    host.release();
    const held = host.hold();
    if (!held) return;
    alert.textContent = "";
    done("new", "words");
    suggest &&= held.plain;
    fresh = { ...held, suggest };
    chosen = "";
    host.choose("", false);
    // Until the field is there, nothing typed may replace the words on the page.
    (document.activeElement as HTMLElement | null)?.blur();
    waiting = suggest ? "words" : "new";
    refresh();
  }

  /** The next one, before or after. */
  function step(by: number) {
    const all = shown();
    if (!all.length) return;
    const at = all.findIndex((t) => t.id === chosen);
    const next = at < 0 ? (by > 0 ? 0 : -1) : (at + by) % all.length;
    pick(all.at(next)!.id, true);
    list.querySelector(".chosen")?.scrollIntoView({ block: "nearest" });
  }

  return {
    element: root,
    refresh,
    compose,
    /** Show one discussion, from its mark on the page. */
    open(id: string) {
      const thread = host.threads().find((t) => t.id === id);
      if (!thread) return;
      closed = thread.state !== "open";
      by = "";
      pick(id);
      list.querySelector(".chosen")?.scrollIntoView({ block: "nearest" });
    },
    ready,
    /** The pane is about to be drawn again. */
    keep() {
      const used = document.activeElement as HTMLElement | null;
      if (root.contains(used)) waiting = used!.dataset.key ?? "";
    },
  };
}
