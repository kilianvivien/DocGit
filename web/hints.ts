/** The few words of the guide that stand on the page itself. */
import { native } from "./native.js";

const en = {
  warning: "Web prototype · Use only fictional or public texts.",
  samples: "Try a sample",
  river: "River Marel agreement",
  riverTask: "Compare two mandates and settle the reporting deadline.",
  plan: "Regional climate plan",
  planTask: "Combine three departments’ proposals in the order you choose.",
  reset: "Reset sample",
  fresh:
    "A fresh sample will open. Your current version will stay in My projects.",
  help: "Guide",
  intro: "Commit saves a named version. Tracks shows them all.",
  sampleTip:
    "Open Compare → Table: each version has a column, and the last one is the final text.",
  dismiss: "Got it",
  backup: "Download backup",
};
const fr: typeof en = {
  warning: "Prototype web · Utilisez uniquement des textes fictifs ou publics.",
  samples: "Essayer un exemple",
  river: "Accord sur la rivière Marel",
  riverTask: "Comparez deux mandats et fixez le délai de publication.",
  plan: "Plan climat régional",
  planTask:
    "Réunissez les propositions de trois services dans l’ordre de votre choix.",
  reset: "Réinitialiser l’exemple",
  fresh:
    "Un nouvel exemple s’ouvrira. Votre version actuelle restera dans Mes projets.",
  help: "Guide",
  intro: "Valider enregistre une version nommée. Pistes les montre toutes.",
  sampleTip:
    "Ouvrez Comparer → Tableau : chaque version a sa colonne, et la dernière est le texte final.",
  dismiss: "Compris",
  backup: "Télécharger une copie",
};
if (native) {
  Object.assign(en, {
    warning: "Preview · Use only fictional or public texts.",
    backup: "Save a copy",
  });
  Object.assign(fr, {
    warning: "Aperçu · Utilisez uniquement des textes fictifs ou publics.",
    backup: "Enregistrer une copie",
  });
}
export const hints = (french: boolean) => (french ? fr : en);
