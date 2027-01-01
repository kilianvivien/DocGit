export function watchBuild(
  isFrench: () => boolean,
  mayLeave: () => Promise<"busy" | "drafts" | undefined>,
) {
  const bar = document.createElement("aside");
  bar.id = "upgrade";
  bar.setAttribute("role", "status");
  const message = document.createElement("span");
  const reload = document.createElement("button");
  const later = document.createElement("button");
  bar.append(message, reload, later);
  const setting = document.querySelector<HTMLInputElement>("#updates")!;
  setting.addEventListener("change", () => {
    if (setting.checked) void check();
    else bar.remove();
  });
  const translateUpdate = () => {
    const french = isFrench();
    message.textContent = french
      ? "Une nouvelle version de DocGit est disponible."
      : "A new version of DocGit is available.";
    reload.textContent = french ? "Recharger" : "Reload";
    later.textContent = french ? "Plus tard" : "Later";
  };
  let busy = false;
  let dismissed = "";
  let current = "";
  later.onclick = () => {
    dismissed = current;
    bar.remove();
  };
  reload.onclick = async () => {
    const reason = document.querySelector("dialog[open]")
      ? "busy"
      : await mayLeave();
    if (reason === "busy") {
      message.textContent = isFrench()
        ? "Terminez et enregistrez votre travail avant de recharger."
        : "Finish and save your work before reloading.";
      return;
    }
    if (
      reason === "drafts" &&
      !confirm(
        isFrench()
          ? "Les brouillons de discussion ou de négociation seront perdus. Recharger quand même ?"
          : "Discussion or negotiation drafts will be lost. Reload anyway?",
      )
    )
      return;
    location.reload();
  };
  async function check() {
    if (document.hidden || busy || bar.isConnected || !setting.checked) return;
    busy = true;
    try {
      const response = await fetch("version.txt", {
        cache: "no-store",
        credentials: "omit",
      });
      if (!response.ok) return;
      current = (await response.text()).trim();
      if (
        !/^[a-f0-9]{64}$/.test(current) ||
        !setting.checked ||
        current === "__DOCGIT_BUILD__" ||
        current === dismissed
      )
        return;
      translateUpdate();
      document.body.append(bar);
    } catch {
      /* Offline editing continues. */
    } finally {
      busy = false;
    }
  }
  document.addEventListener("visibilitychange", check);
  setInterval(check, 300000);
  void check();
  return translateUpdate;
}
