// Store only presentation preferences. Never repeat permission to disclose
// comments or leave content out of the next copy.
function preference(key: string, value?: string) {
  try {
    if (value !== undefined)
      localStorage.setItem("docgit-export-" + key, value);
    return localStorage.getItem("docgit-export-" + key);
  } catch {
    return null;
  }
}
export const textFormat = (next?: string) =>
  preference("text", next) === "txt" ? "txt" : "md";
/** Whether the names of this format hold the version. One choice used to stand for them all. */
export function versioned(format: string, on?: boolean) {
  const saved = preference(format, on === undefined ? on : on ? "on" : "off");
  if (saved !== null) return saved === "on";
  try {
    return localStorage.getItem("docgit-versionNames") === "on";
  } catch {
    return false;
  }
}

type Review = {
  open: number;
  lost: number;
  suggestions: number;
  missingAlt?: number[];
  error?: string;
};
/** What a Word copy takes from the file that the project began with. */
export type Rehearsal = {
  original?: boolean;
  kept: number;
  shaped: number;
  made: number;
  lost: string[];
  error?: string;
};
export function preflight(
  at: string,
  french: boolean,
  review: Promise<Review>,
  errorText: (key: string) => string,
) {
  const t = (en: string, fr: string) => (french ? fr : en);
  const root = document.getElementById("preflight")!;
  const ok = document.getElementById("askOk") as HTMLButtonElement;
  const extra = document.getElementById("askExtra") as HTMLButtonElement;
  const original = [ok.textContent!, extra.textContent!];
  const summary = document.createElement("p");
  summary.setAttribute("role", "status");
  const label = document.createElement("label");
  const version = document.createElement("input");
  version.type = "checkbox";
  label.append(
    version,
    t(
      "Include version in filename",
      "Inclure la version dans le nom du fichier",
    ),
  );
  root.replaceChildren(summary, label);
  let format = "";
  // A format switch invalidates any earlier loss estimate, even in the same dialog.
  function check(next: string) {
    if (next !== format) {
      format = next;
      version.checked = versioned(next);
      version.onchange = () => versioned(next, version.checked);
    }
    const pending = document.createElement("span");
    summary.replaceChildren(pending);
    pending.textContent = t("Checking export…", "Vérification de la copie…");
    ok.disabled = extra.disabled = true;
    return async (
      omits = false,
      comments = false,
      tracked = 0,
      error?: string,
      word?: Rehearsal,
    ) => {
      const data = await review;
      if (!pending.isConnected) return;
      if (error || data.error) {
        summary.textContent = errorText(error || data.error!);
        return;
      }
      const included = comments ? data.open - data.lost : 0;
      const lost = omits || included < data.open || tracked < data.suggestions;
      summary.textContent = [
        format.toUpperCase() + " · " + at.slice(0, 10),
        format === "pdf" && data.missingAlt?.length
          ? t("Pictures without descriptions", "Images sans description") +
            " · " +
            data.missingAlt.join(", ")
          : "",
        word?.original
          ? [
              t(
                `Unchanged from the original Word file: ${word.kept}`,
                `Inchangés depuis le fichier Word d’origine : ${word.kept}`,
              ),
              word.shaped
                ? t(
                    `edited or new, in its styles: ${word.shaped}`,
                    `modifiés ou nouveaux, dans ses styles : ${word.shaped}`,
                  )
                : "",
              word.made
                ? t(
                    `with a simpler look: ${word.made}`,
                    `avec une apparence plus simple : ${word.made}`,
                  )
                : "",
            ]
              .filter(Boolean)
              .join(", ")
          : word?.original === false
            ? t(
                "Written with DocGit’s own layout",
                "Écrit avec la mise en page de DocGit",
              )
            : "",
        comments
          ? t(
              `Open comments included: ${included}`,
              `Commentaires ouverts inclus : ${included}`,
            )
          : t("No comments", "Sans commentaires"),
        comments && data.lost
          ? t(
              `Comments with no place: ${data.lost}`,
              `Commentaires sans emplacement : ${data.lost}`,
            )
          : "",
        data.suggestions
          ? t(
              `Open suggestions: ${data.suggestions} · Tracked: ${tracked}`,
              `Suggestions ouvertes : ${data.suggestions} · Suivies : ${tracked}`,
            )
          : "",
      ]
        .filter(Boolean)
        .join(" · ");
      ok.textContent = lost
        ? t("Export with omissions", "Exporter avec omissions")
        : original[0];
      extra.textContent = lost
        ? t("Brackets and omissions", "Crochets et omissions")
        : original[1];
      ok.disabled = extra.disabled = false;
    };
  }
  return {
    check,
    name(title: string) {
      if (format === "md" || format === "txt") preference("text", format);
      return version.checked ? title + " " + at.slice(0, 12) : title;
    },
  };
}
