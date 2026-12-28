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
      if (event.isComposing) return;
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
      "Projects are files on this computer. DocGit sends them nowhere.",
    unavailable:
      "DocGit cannot use its folder on this computer. Check the free space and the access rights, then start DocGit again.",
    download: "Save a copy of the project…",
    exportOk: "Save .docx…",
    exportOdt: "Save .odt…",
    bracketed: "With brackets…",
    deleteHint:
      "The file moves to the Trash, with its history. To keep it, remove it from the list instead.",
    committed: "Changes committed.",
    deleted: "Branch deleted. Undo in the Branch menu brings it back.",
    readonly:
      "A newer version of DocGit made this project, or its file is protected. You can read it and save a copy.",
    nativeStorage:
      "Projects are files on this computer. They are not encrypted by DocGit. Turn on the encryption of the disk to protect them.",
  },
  fr: {
    welcomeText:
      "Les projets sont des fichiers sur cet ordinateur. DocGit ne les envoie nulle part.",
    unavailable:
      "DocGit ne peut pas utiliser son dossier sur cet ordinateur. Vérifiez l’espace libre et les droits d’accès, puis relancez DocGit.",
    download: "Enregistrer une copie du projet…",
    exportOk: "Enregistrer le .docx…",
    exportOdt: "Enregistrer le .odt…",
    bracketed: "Avec crochets…",
    deleteHint:
      "Le fichier va dans la corbeille, avec son historique. Pour le garder, retirez-le plutôt de la liste.",
    committed: "Modifications validées.",
    deleted:
      "Branche supprimée. Annuler, dans le menu Branche, permet de la rétablir.",
    readonly:
      "Ce projet vient d’une version plus récente de DocGit, ou son fichier est protégé. Vous pouvez le lire et en enregistrer une copie.",
    nativeStorage:
      "Les projets sont des fichiers sur cet ordinateur. DocGit ne les chiffre pas. Activez le chiffrement du disque pour les protéger.",
  },
};
/** Only the Mac has a menu bar. */
export const deletedElsewhere = {
  en: "Branch deleted. Undo in the ⋯ menu brings it back.",
  fr: "Branche supprimée. Annuler, dans le menu ⋯, la rétablit.",
};
export const hasMenuBar = mac;
export const guideWords = {
  en: {
    warning: "Preview · Use only fictional or public texts.",
    storage:
      "Keep copies of important projects. DocGit does not make backups for you.",
    backup: "Save a copy",
    project:
      "A project is one file with the entire history and the originals. Only one window or computer can write to it at a time. In a synced folder, close it before opening it on another computer. If a different version arrives meanwhile, DocGit keeps yours in a file beside it. Join another copy, in the project menu, brings the two together. The project is not encrypted.",
    markdown:
      "UTF-8 up to 2 MiB. Code becomes text. Raw HTML and images are omitted. An ordinary file can be edited and saved. Plain text keeps only its paragraphs. In Markdown, underlined text, footnotes and numbered articles need Word or a project.",
    system: "Ordinary files",
    systemText:
      "Open a Word, Markdown or text file to edit it without a project. It changes only when you save. The first time, DocGit says what the new file leaves out and keeps the file as it was beside it.",
  },
  fr: {
    warning: "Aperçu · Utilisez uniquement des textes fictifs ou publics.",
    storage:
      "Gardez des copies des projets importants. DocGit ne fait pas de sauvegarde à votre place.",
    backup: "Enregistrer une copie",
    project:
      "Un projet est un seul fichier, avec tout l’historique et les originaux. Une seule fenêtre ou un seul ordinateur peut y écrire à la fois. Dans un dossier synchronisé, fermez-le avant de l’ouvrir ailleurs. Si une autre version arrive entre-temps, DocGit garde la vôtre dans un fichier voisin. Réunir avec une autre copie, dans le menu du projet, rassemble les deux. Le projet n’est pas chiffré.",
    markdown:
      "UTF-8 jusqu’à 2 Mio. Le code devient du texte. Le HTML brut et les images sont omis. Un fichier ordinaire peut être modifié et enregistré. Le texte brut ne garde que ses paragraphes. En Markdown, le texte souligné, les notes et les articles numérotés demandent Word ou un projet.",
    system: "Fichiers ordinaires",
    systemText:
      "Ouvrez un fichier Word, Markdown ou texte pour le modifier sans projet. Il ne change que lorsque vous l’enregistrez. La première fois, DocGit indique ce que le nouveau fichier omet et garde le fichier d’origine à côté.",
  },
};
