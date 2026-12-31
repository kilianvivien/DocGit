// The desktop app puts `docgitHost` in the page before it loads. Messages in both directions are
// JSON text, the same on every system. In a browser none of this runs.
import type { buildSample as Build } from "./samples.js";

type Host = { platform: string; post(message: string): void };
declare global {
  interface Window {
    docgitHost?: Host;
    docgitReceive?: (message: string) => void;
  }
}
const host = window.docgitHost;
export const native = !!host;
const mac = host?.platform === "mac";

export const tell = (message: object) => host?.post(JSON.stringify(message));

function encode(buffer: ArrayBuffer | Uint8Array) {
  const bytes = new Uint8Array(buffer);
  let text = "";
  for (let i = 0; i < bytes.length; i += 0x8000)
    text += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(text);
}
const decode = (text: string) =>
  Uint8Array.from(atob(text), (c) => c.charCodeAt(0));

let count = 0;
const waiting = new Map<number, (reply: any) => void>();
/** Ask the desktop host for something. It has the same actions as the worker, and a few more. */
export function call(action: string, message: any = {}) {
  return new Promise<any>((done) => {
    waiting.set(++count, done);
    const bytes = message.bytes && encode(message.bytes);
    tell({ ...message, bytes, action, id: count });
  });
}

/** Samples are made of ordinary requests, so the page makes them here too. */
export async function sample(
  build: typeof Build,
  { kind, fr, titles }: { kind: string; fr: boolean; titles: string[] },
) {
  if (kind !== "river" && kind !== "plan") return { error: "unknown" };
  let file: string | undefined;
  try {
    const made = await build(kind, fr, titles, async (request, bytes) => {
      const sample = `${kind}-${fr ? "fr" : "en"}`;
      const reply = file
        ? await call("run", { file, request, bytes })
        : await call("create", { sample, request, bytes });
      file ??= reply.file;
      return reply;
    });
    return { ...made, file };
  } catch (error) {
    if (file) await call("unlist", { file });
    return { error: error instanceof Error ? error.message : "storage" };
  }
}

export type Events = {
  /** Something asked for by a menu, a shortcut or the system. */
  command(name: string): void;
  arrived(files: { file: string; name: string }[]): void;
  /** Whether the person uses agents at all. */
  agents(): boolean;
  /** Save everything before the window closes. */
  close(): Promise<boolean>;
};

export function listen(events: Events) {
  window.docgitReceive = async (text) => {
    const message = JSON.parse(text);
    if (message.id) {
      const { reply } = message;
      if (typeof reply.bytes === "string") reply.bytes = decode(reply.bytes);
      waiting.get(message.id)?.(reply);
      waiting.delete(message.id);
    } else if (message.command) events.command(message.command);
    else if (message.arrived) events.arrived(message.arrived);
    else if (message.close)
      tell({ action: "closed", ok: await events.close() });
    else if (typeof message.top === "number")
      document.documentElement.style.setProperty("--top", message.top + "px");
    // The system draws its own glass, and follows this setting for it.
    else if ("opaque" in message)
      document.documentElement.toggleAttribute("data-opaque", message.opaque);
  };
  document.documentElement.dataset.host = host!.platform;
  // On a Mac the menu bar has these. Elsewhere the page is the only place for them.
  if (!mac)
    addEventListener("keydown", (event) => {
      // The text, or the page itself, may have used these keys already.
      if (event.isComposing || event.defaultPrevented) return;
      if (event.ctrlKey && event.altKey && event.code === "KeyI") {
        event.preventDefault();
        return events.command("openPoints");
      }
      if (!event.ctrlKey || event.altKey || event.shiftKey) return;
      const command = {
        s: "save",
        p: "print",
        o: "openFile",
        n: "newWindow",
        "=": "zoomIn",
        "+": "zoomIn",
        "-": "zoomOut",
        0: "zoomReset",
        Enter: "commit",
      }[event.key];
      if (!command) return;
      event.preventDefault();
      events.command(command);
    });
  // Menus and the toolbar of the window show the state of the page's own buttons.
  let last = "";
  let soon = false;
  const report = () => {
    soon = false;
    const next = JSON.stringify(chrome(events.agents()));
    if (next !== last) host!.post(next);
    last = next;
  };
  const later = () => {
    if (!soon) setTimeout(report, 30);
    soon = true;
  };
  new MutationObserver(later).observe(document.documentElement, {
    subtree: true,
    attributes: true,
    attributeFilter: [
      "hidden",
      "disabled",
      "open",
      "aria-pressed",
      "lang",
      "data-file",
      "data-agent",
    ],
  });
  for (const id of ["bar", "branchList", "projectTitle", "moreMenu", "sidebar"])
    new MutationObserver(later).observe(document.getElementById(id)!, {
      subtree: true,
      childList: true,
      characterData: true,
    });
  later();
}

/** Buttons that a menu or the window's toolbar can press. */
const commands = [
  ...["newProject", "openProject", "startDocument", "openFile", "saveFile"],
  ...["saveFileAs", "keepHistory", "download", "exportWord", "exportPdf"],
  ...["exportWriter", "exportText", "exportReport", "exportGit"],
  ...["focusMode", "openCommands"],
  ...[
    "print",
    "pageSetupOpen",
    "asText",
    "asPages",
    "asPairs",
    "deleteProject",
  ],
  ...["projectContext"],
  ...["importDocument", "watchFolder", "reviewArrivals", "newBranch"],
  ...["renameBranch", "deleteBranch", "commit", "undo", "redo", "openPoints"],
  ...[
    "write",
    "showTracks",
    "showCompare",
    "formatOpen",
    "strong",
    "em",
    "underline",
  ],
  ...["super", "sub", "left", "center", "right", "justify", "newPage"],
  ...["plain", "zoomIn", "zoomOut", "zoomReset"],
  ...[
    "strike",
    "link",
    "comment",
    "note",
    "newTable",
    "row",
    "column",
    "headerRow",
  ],
  ...["dropRow", "dropColumn", "dropTable", "tracked", "findOpen", "pageLens"],
  ...["upwards", "downwards", "guide", "examples", "resetSample", "back"],
];
function chrome(agents: boolean) {
  const el = (id: string) => document.getElementById(id)!;
  const modal = !!document.querySelector("dialog[open]");
  const state: Record<string, { on: boolean; pressed: boolean; text: string }> =
    {};
  for (const id of commands) {
    const button = el(id) as HTMLButtonElement;
    // The formatting tools work from the menu bar even when they are not shown.
    const hidden = button.closest<HTMLElement>("[hidden]");
    const away = hidden?.id === "format" ? el("formatOpen").hidden : !!hidden;
    state[id] = {
      on: !modal && !button.disabled && !away,
      pressed: button.getAttribute("aria-pressed") === "true",
      text: button.getAttribute("aria-label") ?? button.textContent!.trim(),
    };
  }
  // The tab of the agent has an entry of its own, also while the pane is closed.
  const pane = el("points");
  state["points:agent"] = {
    on: state.openPoints.on && agents,
    pressed: !pane.hidden && pane.dataset.view === "agent",
    text: "Agent",
  };
  const branch = (button: Element) => ({
    name: button.textContent!.trim(),
    current: button.getAttribute("aria-current") === "true",
  });
  const open = !el("moreMenu").querySelector("#projectActions[hidden]");
  return {
    action: "chrome",
    commands: state,
    modal,
    language: document.documentElement.lang,
    theme: document.documentElement.dataset.theme ?? "auto",
    file: el("project").dataset.file ?? "",
    title: open ? el("projectTitle").textContent : "",
    ordinary: !el("saveFile").hidden,
    saved: el("saved").textContent,
    branches: el("branchMenu").hidden
      ? []
      : [...el("branchChoices").children].map(branch),
    sidebar: !el("sidebar").hidden,
    agent: el("openPoints").dataset.agent ?? "",
  };
}

/** What is different when projects are files on this computer. */
export const words = {
  en: {
    welcomeText:
      "Projects are files on your computer. DocGit does not send them anywhere.",
    unavailable:
      "DocGit cannot use its folder. Check that the disk is not full and that you can write to it, then restart DocGit.",
    download: "Save a copy of the project…",
    exportOk: "Save .docx…",
    exportOdt: "Save .odt…",
    bracketed: "With brackets…",
    deleteHint:
      "The file and its history go to the Trash. To keep the file, remove it from the list instead.",
    committed: "Changes committed.",
    deleted: "Branch deleted. Undo in the Branch menu brings it back.",
    readonly:
      "This project was made with a newer version of DocGit, or its file is protected. You can only read it or save a copy.",
    nativeStorage:
      "Projects are files on your computer. DocGit does not encrypt them. To protect them, turn on disk encryption.",
  },
  fr: {
    welcomeText:
      "Les projets sont des fichiers sur votre ordinateur. DocGit ne les envoie nulle part.",
    unavailable:
      "DocGit ne peut pas utiliser son dossier. Vérifiez que le disque n’est pas plein et que vous pouvez y écrire, puis relancez DocGit.",
    download: "Enregistrer une copie du projet…",
    exportOk: "Enregistrer le .docx…",
    exportOdt: "Enregistrer le .odt…",
    bracketed: "Avec crochets…",
    deleteHint:
      "Le fichier et son historique vont dans la corbeille. Pour garder le fichier, retirez-le plutôt de la liste.",
    committed: "Modifications validées.",
    deleted:
      "Branche supprimée. Annuler, dans le menu Branche, permet de la rétablir.",
    readonly:
      "Ce projet a été fait avec une version plus récente de DocGit, ou son fichier est protégé. Vous pouvez seulement le lire ou en enregistrer une copie.",
    nativeStorage:
      "Les projets sont des fichiers sur votre ordinateur. DocGit ne les chiffre pas. Pour les protéger, activez le chiffrement du disque.",
  },
};
/** Only the Mac has a menu bar. */
export const deletedElsewhere = {
  en: "Branch deleted. Undo in the ⋯ menu brings it back.",
  fr: "Branche supprimée. Annuler, dans le menu ⋯, la rétablit.",
};
export const hasMenuBar = mac;
