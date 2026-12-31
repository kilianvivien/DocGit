// The projects in the storage settings: one folded line each, with what can be done to it.
export type Stored = {
  file: string;
  name: string;
  /** Unknown when the file is away or cannot be read. */
  size?: number;
  /** Why it cannot be opened. */
  problem?: string;
  current: boolean;
  actions: { label: string; run: () => void }[];
};

export function sizeOf(bytes: number, french: boolean) {
  const large = bytes >= 1e6;
  return new Intl.NumberFormat(french ? "fr" : "en", {
    style: "unit",
    unit: large ? "megabyte" : "kilobyte",
    maximumFractionDigits: large ? 1 : 0,
  }).format(large ? bytes / 1e6 : Math.ceil(bytes / 1e3));
}

export function drawStored(
  root: HTMLElement,
  projects: Stored[],
  french: boolean,
) {
  const t = (en: string, fr: string) => (french ? fr : en);
  // A line that was unfolded stays so, and the focus stays where it was.
  const open = new Set(
    [...root.querySelectorAll<HTMLElement>("details[open]")].map(
      (part) => part.dataset.file,
    ),
  );
  const used = document.activeElement?.closest<HTMLElement>(
    "#storedList details",
  )?.dataset.file;
  // The largest first, because they matter most when room is short.
  const sorted = [...projects].sort((a, b) => (b.size ?? -1) - (a.size ?? -1));
  root.replaceChildren(
    ...sorted.map((project) => {
      const part = document.createElement("details");
      part.dataset.file = project.file;
      part.open = open.has(project.file);
      const summary = document.createElement("summary");
      const name = document.createElement("strong");
      name.textContent = project.name;
      const size = document.createElement("small");
      size.textContent = [
        ...(project.current ? [t("Open now", "Ouvert")] : []),
        project.size === undefined
          ? t("Size unknown", "Taille inconnue")
          : sizeOf(project.size, french),
      ].join(" · ");
      summary.append(name, " ", size);
      part.append(summary);
      if (project.problem) {
        const problem = document.createElement("p");
        problem.textContent = project.problem;
        part.append(problem);
      }
      const actions = document.createElement("div");
      actions.setAttribute("role", "group");
      actions.setAttribute("aria-label", project.name);
      for (const { label, run } of project.actions) {
        const button = document.createElement("button");
        button.type = "button";
        button.className = "plain";
        button.textContent = label;
        button.onclick = run;
        actions.append(button);
      }
      part.append(actions);
      return part;
    }),
  );
  if (used && document.activeElement === document.body)
    (
      [...root.children].find(
        (part) => (part as HTMLElement).dataset.file === used,
      )?.firstElementChild as HTMLElement | undefined
    )?.focus();
}

export type Backup = {
  key: string;
  project: string;
  title: string;
  time: number;
  size: number;
  branches: string[];
  available: boolean;
};

export function drawBackups(
  root: HTMLElement,
  french: boolean,
  data: { enabled: boolean; folder: string; copies: Backup[] } | undefined,
  act: (action: string, args: object) => void,
) {
  const t = (en: string, fr: string) => (french ? fr : en);
  root.replaceChildren();
  const text = (tag: string, value: string) => {
    const element = document.createElement(tag);
    element.textContent = value;
    root.append(element);
    return element;
  };
  if (!data) {
    text(
      "p",
      t(
        "Browser storage can be cleared. Download a backup after important changes.",
        "Le navigateur peut effacer les données. Téléchargez une sauvegarde après toute modification importante.",
      ),
    );
    return;
  }
  text("h3", t("Automatic backups", "Sauvegardes automatiques"));
  text(
    "p",
    t(
      "Backups include deleted text and all branches. New copies go to ",
      "Les sauvegardes incluent les textes supprimés et toutes les branches. Dossier des nouvelles copies : ",
    ) + data.folder,
  );
  const button = (label: string, run: () => void) => {
    const b = text("button", label);
    b.className = "plain";
    b.onclick = run;
  };
  button(
    data.enabled
      ? t("Turn off backups", "Désactiver les sauvegardes")
      : t("Turn on backups", "Activer les sauvegardes"),
    () => act("backupEnable", { enabled: !data.enabled }),
  );
  button(t("Change folder…", "Changer de dossier…"), () =>
    act("backupFolder", {}),
  );
  drawStored(
    text("div", ""),
    data.copies.map((c) => ({
      file: c.key,
      name: [
        c.title,
        new Date(c.time * 1000).toLocaleString(french ? "fr" : "en"),
        c.branches.join(", "),
      ].join(" · "),
      size: c.size,
      current: false,
      problem: c.available
        ? undefined
        : t("Copy unavailable", "Copie indisponible"),
      actions: c.available
        ? [
            {
              label: t(
                "Restore as a new project",
                "Restaurer dans un nouveau projet",
              ),
              run: () => act("backupRestore", { key: c.key }),
            },
            {
              label: t("Delete backup…", "Supprimer la sauvegarde…"),
              run: () => {
                if (
                  confirm(
                    t(
                      "Permanently delete this backup?",
                      "Supprimer définitivement cette sauvegarde ?",
                    ),
                  )
                )
                  act("backupDelete", { key: c.key });
              },
            },
          ]
        : [],
    })),
    french,
  );
}
