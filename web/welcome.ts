/**
 * The first screen shows what DocGit does in one short scene: a clause, a branch for each party,
 * the point where they differ, and the wording that was agreed. It plays once and stops there.
 */
const texts = {
  en: {
    name: "Introduction",
    steps: [
      ["Write", "Your text is saved as you type. A commit keeps a version."],
      ["Receive", "Each party’s version stays on a branch of its own."],
      ["Compare", "Every difference is shown, in the words of each party."],
      ["Settle", "You record what was agreed. Nothing before it is lost."],
    ],
    before: "Payment is due within",
    after: "days.",
    article: "Article 4",
    agreed: "Agreed",
    sides: ["Council", "Transport"],
    play: "Play the introduction",
    pause: "Pause the introduction",
  },
  fr: {
    name: "Présentation",
    steps: [
      [
        "Écrire",
        "Votre texte s’enregistre pendant la frappe. Un commit garde une version.",
      ],
      ["Recevoir", "La version de chaque partie reste sur sa propre branche."],
      ["Comparer", "Chaque différence apparaît, avec les mots de chacun."],
      [
        "Régler",
        "Vous notez l’accord obtenu. Rien de ce qui précède n’est perdu.",
      ],
    ],
    before: "Le paiement est dû sous",
    after: "jours.",
    article: "Article 4",
    agreed: "Accord",
    sides: ["Conseil", "Transports"],
    play: "Lire la présentation",
    pause: "Mettre la présentation en pause",
  },
};
const LAST = 3;
const el = <T extends HTMLElement>(id: string) =>
  document.getElementById(id) as T;
const calm = matchMedia("(prefers-reduced-motion: reduce)");

const reduced = () =>
  calm.matches || document.documentElement.hasAttribute("data-still");
let copy = texts.en;
let step = 0;
let playing = false;
let begun = false;

function draw() {
  const tour = el("tour");
  tour.dataset.step = String(step);
  tour.classList.toggle("playing", playing);
  [...el("tourSteps").children].forEach((item, i) => {
    const button = item.firstElementChild!;
    button.setAttribute("aria-current", i === step ? "step" : "false");
    item.classList.toggle("past", i < step);
  });
  const label = playing ? copy.pause : copy.play;
  el("tourPlay").setAttribute("aria-label", label);
  el("tourPlay").title = label;
  // Moving pictures are not offered to people who asked their system for none.
  el("tourPlay").hidden = reduced();
  const text = copy.steps[step][1];
  if (el("tourText").textContent !== text) el("tourText").textContent = text;
}
function go(to: number, play: boolean) {
  step = to;
  playing = play && !reduced();
  draw();
}

/** The bar of the current step fills while the scene plays, and its end starts the next one. */
export function startTour() {
  el("tourSteps").addEventListener("animationend", (event) => {
    if ((event as AnimationEvent).animationName !== "tour-time" || !playing)
      return;
    if (step < LAST) go(step + 1, true);
    else go(LAST, false);
  });
  el("tourPlay").onclick = () => {
    if (playing) go(step, false);
    else go(step === LAST ? 0 : step, true);
  };
  addEventListener("motionchange", () => go(step, false));
  calm.addEventListener("change", () => go(step, false));
}

export function showTour(show: boolean, french: boolean) {
  copy = french ? texts.fr : texts.en;
  const tour = el("tour");
  if (tour.closest("#ask")) show = true;
  tour.hidden = !show;
  tour.setAttribute("aria-label", copy.name);
  if (!show) {
    playing = false;
    return;
  }
  for (const [id, text] of [
    ["tourArticle", copy.article],
    ["tourBefore", copy.before],
    ["tourAfter", copy.after],
    ["tourAgreed", copy.agreed],
    ["tourCouncil", copy.sides[0]],
    ["tourTransport", copy.sides[1]],
  ])
    el(id).textContent = text;
  const list = el("tourSteps");
  if (!list.childElementCount)
    list.append(
      ...copy.steps.map((_, i) => {
        const item = document.createElement("li");
        const button = document.createElement("button");
        button.onclick = () => go(i, false);
        item.append(button);
        return item;
      }),
    );
  copy.steps.forEach(([name], i) => {
    list.children[i].firstElementChild!.textContent = name;
  });
  if (!begun) {
    begun = true;
    // Without motion, the scene shows its end, where everything can be seen.
    go(reduced() ? LAST : 0, true);
  } else draw();
}
