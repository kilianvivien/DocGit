// Fictional trial material. Build through the same review and commit API as a
// participant, so originals, identities, decisions and undo all work normally.
export type Example = "river" | "plan";
export function example(kind: Example, fr: boolean) {
  const t = (en: string, french: string) => (fr ? french : en);
  if (kind === "river") {
    const draft = (days: number, sites: number, review: number) =>
      [
        t("# Water quality", "# Qualité de l’eau"),
        t(
          "The partners will monitor the River Marel together.",
          "Les partenaires surveillent ensemble la rivière Marel.",
        ),
        t(
          "Samples will be taken at " + sites + " stations.",
          "Les prélèvements auront lieu dans " + sites + " stations.",
        ),
        t("# Reporting", "# Rapports"),
        t(
          "The secretariat will publish the results within " + days + " days.",
          "Le secrétariat publie les résultats sous " + days + " jours.",
        ),
        t(
          "All measurements will be available to the public.",
          "Toutes les mesures seront accessibles au public.",
        ),
        t("# Review", "# Réexamen"),
        t(
          "The partners will review this agreement every " + review + " years.",
          "Les partenaires réexamineront cet accord tous les " +
            review +
            " ans.",
        ),
      ].join("\n\n");
    return {
      title: t("River Marel agreement", "Accord sur la rivière Marel"),
      base: draft(30, 12, 4),
      sources: [
        { name: t("Council", "Conseil"), body: draft(45, 16, 4) },
        { name: t("Assembly", "Assemblée"), body: draft(60, 16, 2) },
      ],
    };
  }
  return {
    title: t("Regional climate plan", "Plan climat régional"),
    base: [
      t("# Energy", "# Énergie"),
      t(
        "The region will support local solar power.",
        "La région soutiendra la production locale d’énergie solaire.",
      ),
      t("# Neighbourhoods", "# Quartiers"),
      t(
        "Every district will publish an annual progress report.",
        "Chaque quartier publiera un bilan annuel.",
      ),
    ].join("\n\n"),
    sources: [
      {
        name: t("Housing", "Logement"),
        body: t(
          "Equip 800 homes with rooftop panels.",
          "Équiper 800 logements de panneaux en toiture.",
        ),
      },
      {
        name: t("Transport", "Mobilité"),
        body: t(
          "Install solar canopies at six bus depots.",
          "Installer des ombrières solaires dans six dépôts de bus.",
        ),
      },
      {
        name: t("Nature", "Nature"),
        body: t(
          "Plant 300 trees in schoolyards.",
          "Planter 300 arbres dans les cours d’école.",
        ),
      },
    ],
  };
}

type Answer = Record<string, any>;
export async function buildSample(
  kind: Example,
  fr: boolean,
  titles: string[],
  call: (request: object, bytes?: ArrayBuffer) => Answer | Promise<Answer>,
): Promise<Answer> {
  const { base, title: original, sources } = example(kind, fr);
  const taken = new Set(titles);
  let title = original;
  for (let i = 2; taken.has(title); i++) title = original + " (" + i + ")";
  const t = (en: string, french: string) => (fr ? french : en);
  let time = 1767600000;
  const run = async (action: string, data: object = {}, body?: string) => {
    const answer: Answer = await call(
      {
        do: action,
        who: t("Secretariat", "Secrétariat"),
        time: (time += 60),
        seed: crypto.randomUUID(),
        branch: "main",
        ...data,
      },
      body === undefined ? undefined : new TextEncoder().encode(body).buffer,
    );
    if (answer.error) throw new Error(answer.error);
    return answer;
  };
  const draft = t("Proposal", "Proposition");
  const start = await run(
    "create",
    { title, file: draft + ".md", message: draft },
    base,
  );
  const from = start.history[0].id;
  await run("tag", { name: draft, commit: from });
  for (const [i, s] of sources.entries()) {
    await run("receive", { file: s.name + ".md" }, s.body);
    const input = { source: s.name, onto: s.name, from };
    if (kind === "river") {
      const review = await run("review", { from, answers: [] });
      if (review.open) throw new Error("placement");
      await run("import", {
        ...input,
        message: t("Mandate", "Mandat") + " · " + s.name,
      });
    } else {
      await run("outline", { from });
      await run("contribute", {
        ...input,
        receivedMessage: t("Original chapter", "Chapitre reçu"),
        message:
          t("Place contribution", "Placer la contribution") + " · " + s.name,
        placements: [i === 2 ? 4 : 2],
      });
    }
  }
  const record = async (data: object, message: string) => {
    const preview = await run("negotiate", {
      head: (await run("points")).head,
      ...data,
    });
    await run("finish", { token: preview.token, message });
    return preview.points;
  };
  const points = await record(
    { mode: "take", sources: sources.map((s) => s.name) },
    t("Review positions", "Examiner les positions"),
  );
  if (kind === "river") {
    const key = points.find((p: Answer) => p.base.text.includes("12"))?.key;
    if (!key) throw new Error("placement");
    await record(
      { mode: "proposed", key, selected: [sources[0].name] },
      t("Propose 16 stations", "Proposer 16 stations"),
    );
    await record(
      {
        mode: "agreed",
        key,
        reason: t(
          "Both delegations confirmed the station count.",
          "Les deux délégations ont confirmé le nombre de stations.",
        ),
      },
      t("Agree on 16 stations", "Accord sur 16 stations"),
    );
    await record(
      { mode: "close-session" },
      t("Session 1 · Two points open", "Séance 1 · Deux points ouverts"),
    );
  }
  return run("state");
}
