// What the agent's pane and its settings say, in both languages.
import { native } from "../native.js";
import { styleLabel } from "../toolbar.js";
import { service } from "./service.js";
import type { Access } from "./work.js";

const en = {
  title: "Agent",
  ask: "Ask, or say what to change…",
  send: "Send",
  stop: "Stop",
  stopping: "Stopping…",
  fresh: "New conversation",
  history: "Earlier conversations",
  options: "Model",
  ideas: "Ideas",
  close: "Back",
  settings: "Agent settings",
  forgetAll: "Delete all",
  sure: "Delete them all?",
  forget: "Delete this conversation",
  noHistory: "No earlier conversation about this project.",
  goOn: "Continue",
  welcome: "Work on this document with an agent",
  welcomeText:
    "It reads, edits, compares and commits with you. You see each step on the page, and you can undo it.",
  choose: "Your agent",
  ready: "Installed",
  missing: "Not installed",
  start: "Start",
  setUp: "Set up",
  setUpHint: "Run these two commands in a terminal, once:",
  installIt: "Install",
  signIn: "Sign in",
  check: "Check again",
  switchAgent: "Change agent",
  isUsual: "Default",
  staysUsual:
    "This agent will open by itself next time. To change it, click its name above the conversation.",
  lostAgent: (name: string) =>
    `DocGit cannot find ${name}, your default agent, on this computer. Set it up again, or choose another one.`,
  askThere: (name: string) => `Ask this in the window of ${name}:`,
  pick: "Choose the program…",
  usual: "Look for it again",
  copy: "Copy",
  copied: "Copied",
  signInTitle: "Sign in to go on",
  signInText: (name: string) =>
    `${name} needs you to sign in with your own account. DocGit does not see your password.`,
  signInTerminal: "Or run this in a terminal, then try again:",
  retry: "Try again",
  consentTitle: (name: string) => `Before you use ${name}`,
  consent: (name: string, from: string) => [
    `Your messages and what the agent reads in this project are sent to ${from}, through your own account.`,
    "It can read this project’s text, history, comments, points and context documents. It cannot read your private notes, your imported files or your other projects.",
    `DocGit does not know if ${from} keeps this data or trains AI with it. Check their terms and your account settings.`,
    `${name} also has its own tools. DocGit asks you each time it wants to use one.`,
  ],
  service: "Service",
  serviceTitle: "Connect a service",
  serviceWeb:
    "Use an AI service with your own API key. It must work like the OpenAI API and accept calls from web pages.",
  serviceAbout:
    "Use Albert API, or another service that works like the OpenAI API, with your own key. Nothing to install.",
  setUpService: "Set up…",
  serviceNone: "Service with an API key",
  serviceFrom: () =>
    service.url
      ? service.model || "API key"
      : !native
        ? "API of OpenAI"
        : "Or another service, with an API key",
  albertAbout: "French State staff",
  otherService: "Another service",
  otherAbout: "Any compatible address",
  albertWho:
    "Albert API is run by DINUM, the French State’s digital department. You create your key on its site.",
  albertGuide: "Guide of Albert API",
  address: "Address",
  key: "API key",
  keyKept: "Already kept",
  keyOptional: "Not needed by some services",
  keyStays: "Keep the key in this browser",
  keyBrowser:
    "Otherwise, the key is forgotten when you close the tab. Do not keep it on a shared computer.",
  keyPlace: (): string =>
    window.docgitHost?.platform === "mac"
      ? "The key is kept in the Keychain of this Mac, and is sent only to this address."
      : "The key is kept in DocGit’s folder on this computer, not encrypted, and is sent only to this address.",
  forgetKey: "Forget the key",
  connecting: "Connecting…",
  useModel: "Use this model",
  change: "Change…",
  keyReady: "Connected",
  keyMissing: "Not set up",
  serviceText: (name: string, model: string) =>
    `${name} answers with ${model}. Small models make more mistakes.`,
  consentService: (name: string) => [
    `Your messages and what the agent reads in this project are sent to ${name}, with your key. So are the words you correct, rephrase or define with a right-click.`,
    "It can read this project’s text, history, comments, points and context documents. It cannot read your private notes, your imported files or your other projects.",
    `DocGit does not know if ${name} keeps this data or trains AI with it. Check its terms, and that you are allowed to send it this document.`,
  ],
  pause: (seconds: number) =>
    `The service is busy. Trying again in ${seconds} s…`,
  browserMore:
    "The desktop app also works with Albert API, Mistral Vibe, Codex, Antigravity and Claude Code.",
  connect: "Connect",
  disconnect: "Disconnect",
  outsideText: (name: string) =>
    `${name} has its own window. Start it and sign in there, then ask it to work on this project.`,
  outsideMissing: (name: string) =>
    `DocGit did not find ${name} on this computer. To install it:`,
  consentOutside: (name: string, from: string) => [
    `What ${name} reads in this project is sent to ${from}, through your own account.`,
    "It can read this project’s text, history, comments, points and context documents. It cannot read your private notes, your imported files or your other projects.",
    `DocGit does not know if ${from} keeps this data or trains AI with it. Check their terms and your account settings.`,
    `${name} can use the project until you disconnect it, open another project or close the window. It also has its own tools on your computer. DocGit cannot see or control them.`,
  ],
  opening: "Opening the project to it…",
  waitsFor: (name: string) => `Waiting for ${name}…`,
  connected: (name: string) =>
    `${name} is connected. Ask it in its own window. What it does appears here.`,
  disconnected: (name: string) => `${name} can no longer reach this project.`,
  connectTitle: "Connect it once",
  movedTitle: "The address has changed",
  runOnce: "Run this in a terminal. It is needed only once:",
  thenStart: (name: string) =>
    `Then start ${name}, or start it again, and ask it to work on the open document:`,
  keyHint:
    "This command contains the key to your open project. Do not share it.",
  setUpAgain: "It does not find DocGit",
  newKey: "Make a new key",
  agree: "Continue",
  cancel: "Cancel",
  starting: (name: string) => `Starting ${name}…`,
  working: "Working…",
  waiting: "Waiting for your answer",
  thinking: "Thoughts",
  steps: (n: number) => `${n} steps`,
  plan: "Plan",
  allow: "Allow",
  allowAll: "Allow all changes",
  refuse: "Refuse",
  wants: "wants to",
  ownTool: "wants to use its own tool",
  ownToolHint:
    "This tool is not part of DocGit. It may act outside this project.",
  answers: {
    yes: "Allowed",
    no: "Refused",
    late: "The agent stopped waiting. You can still answer.",
    gone: "Not answered",
  },
  states: {
    running: "running",
    done: "done",
    failed: "did not work",
    refused: "refused, read only",
  },
  notes: {
    stopped: "Stopped.",
    late: "Not answered in time.",
    ended: "The agent could not finish its answer.",
    limit: "The agent reached its limit. Ask it to go on.",
  },
  ended: "The conversation is over.",
  errors: {
    missing: "The program was not found.",
    program: "This program could not be started.",
    closed: "The agent has stopped. Start it again.",
    version: "This version of the agent does not work with DocGit. Update it.",
    tools:
      "This version of the agent cannot work on documents in DocGit. Update it.",
    slow: "The agent is not answering. Try again.",
    "sign-in": "The sign-in did not work. Try again.",
    limit: "The message is too long.",
    link: "The agent could not open the project. Try again.",
    elsewhere:
      "The agent is now connected to another window, or DocGit has restarted. It can use one project at a time.",
    offline: "Cannot reach the service. Check the address and your connection.",
    browser:
      "Cannot reach the service from this page. It may be down, or may refuse web pages. Try the desktop app.",
    albertWeb:
      "Albert API does not work from web pages. Use the desktop app, or enter another address here.",
    address:
      "No service was found at this address. It should start with https:// and often ends with /v1.",
    keyless: "Enter your key first.",
    key: "The service does not accept this key.",
    keychain: "The key could not be read from the Keychain. Enter it again.",
    rate: "You have reached the service’s limit for now. Try again later.",
    credit: "Your account with this service has no credit left.",
    long: "This conversation is too long for the model. Start a new one, or choose a larger model.",
    toolless:
      "This model cannot work on documents in DocGit. Choose another one below.",
    model: "The service does not have this model. Choose another one.",
    down: "The service is having a problem. Try again later.",
    refused: "The service did not accept the request.",
    broken: "The answer was cut off. Try again.",
    busy: "Too many requests at once. Wait for the others to finish.",
    storage: "The settings could not be saved on this device.",
  } as Record<string, string>,
  again: "Start again",
  access: "What the agent may do",
  accesses: {
    read: "Read only",
    ask: "Ask before changes",
    edit: "Make changes",
  } as Record<Access, string>,
  accessHints: {
    read: "The agent answers and changes nothing.",
    ask: "You approve or refuse each change first.",
    edit: "Changes are made at once. You can undo them. The agent still asks before deleting a branch or deciding a point.",
  } as Record<Access, string>,
  selection: "Selection",
  dropSelection: "Leave the selection out",
  queued: "Next",
  for: "for",
  experimental: "Experimental. Commit first, and check what it writes.",
  prompts: [
    [
      "Review the text",
      "Review the text. Suggest better wording where something is unclear, contradictory or wrong, and comment where I have to decide.",
      "review",
    ],
    [
      "Improve the selection",
      "Suggest a clearer and shorter wording for the selected passage. Keep its meaning.",
      "write",
    ],
    [
      "What has changed?",
      "Explain what changed since the last commit, and why it matters.",
      "changes",
    ],
    [
      "Compare the branches",
      "Compare the branches. Say in plain words where they differ in substance and what has to be decided.",
      "compare",
    ],
    [
      "Brief me on the last session",
      "What changed since the last session? Check the starting version with me if it is unclear. Use docgit_briefing with exact quotations for changes, requests, decisions and open questions.",
      "changes",
    ],
    [
      "Propose compromises",
      "Read the comparison table. Propose wording for disputed rows with docgit_propose_row and draft set to true. Explain each compromise. Leave the final choices and commit to me.",
      "compare",
    ],
    [
      "Go through the comments",
      "Go through the open comments. For each one, tell me what you would do, then do it if I agree.",
      "comment",
    ],
    [
      "Commit my changes",
      "Look at the uncommitted changes, propose a commit message, and commit them.",
      "commit",
    ],
  ],
  contextPrompts: [
    [
      "Check against the context",
      "Compare the text with the context documents. Say where they disagree or where the text leaves something out. For each point, quote the passage and name the document and its line.",
      "contents",
    ],
  ],
  indexPrompt:
    "Build the index of the context documents: read those that are not in it or whose summary is out of date, and write a summary and keywords for each one.",
  // The settings
  use: "Show the agent beside the text",
  defaultAgent: "Default agent",
  noDefault: "Not chosen yet",
  defaultAccess: "What a new conversation may do",
  installed: "Agents",
  settingsHint:
    "The agent runs on your computer, with your own account. DocGit has no server and sends nothing by itself. What the agent reads goes to its maker, or to the service whose key you use.",
  settingsBrowser:
    "Here, the agent uses a service you have a key for. Your messages and what the agent reads go only to that service.",
};
const fr: typeof en = {
  title: "Agent",
  ask: "Posez une question, ou dites quoi changer…",
  send: "Envoyer",
  stop: "Arrêter",
  stopping: "Arrêt…",
  fresh: "Nouvelle conversation",
  history: "Conversations précédentes",
  options: "Modèle",
  ideas: "Idées",
  close: "Retour",
  settings: "Réglages de l’agent",
  forgetAll: "Tout supprimer",
  sure: "Tout supprimer\u00a0?",
  forget: "Supprimer cette conversation",
  noHistory: "Aucune conversation précédente sur ce projet.",
  goOn: "Reprendre",
  welcome: "Travailler sur ce document avec un agent",
  welcomeText:
    "Il lit, rédige, compare et valide avec vous. Chaque étape se voit sur la page et peut être annulée.",
  choose: "Votre agent",
  ready: "Installé",
  missing: "Non installé",
  start: "Commencer",
  setUp: "Installer",
  setUpHint:
    "Lancez ces deux commandes dans un terminal, une seule fois\u00a0:",
  installIt: "Installer",
  signIn: "Se connecter",
  check: "Vérifier à nouveau",
  switchAgent: "Changer d’agent",
  isUsual: "Par défaut",
  staysUsual:
    "Cet agent s’ouvrira tout seul la prochaine fois. Pour en changer, cliquez sur son nom au-dessus de la conversation.",
  lostAgent: (name) =>
    `DocGit ne trouve pas ${name}, votre agent par défaut, sur cet ordinateur. Réinstallez-le, ou choisissez-en un autre.`,
  askThere: (name) => `Demandez ceci dans la fenêtre de ${name}\u00a0:`,
  pick: "Choisir le programme…",
  usual: "Le rechercher à nouveau",
  copy: "Copier",
  copied: "Copié",
  signInTitle: "Connectez-vous pour continuer",
  signInText: (name) =>
    `${name} demande une connexion avec votre propre compte. DocGit ne voit pas votre mot de passe.`,
  signInTerminal: "Ou lancez ceci dans un terminal, puis réessayez\u00a0:",
  retry: "Réessayer",
  consentTitle: (name) => `Avant d’utiliser ${name}`,
  consent: (name, from) => [
    `Vos messages et ce que lit l’agent dans ce projet sont transmis à ${from}, avec votre propre compte.`,
    "L’agent peut lire le texte, l’historique, les commentaires, les points et les documents du contexte de ce projet. Il ne peut pas lire vos notes privées, vos fichiers importés ni vos autres projets.",
    `DocGit ne sait pas si ${from} garde ces données ou s’en sert pour entraîner une IA. Consultez ses conditions et les réglages de votre compte.`,
    `${name} a aussi ses propres outils. DocGit vous demande votre accord à chaque fois qu’il veut en utiliser un.`,
  ],
  service: "Service",
  serviceTitle: "Connecter un service",
  serviceWeb:
    "Utilisez un service d’IA avec votre propre clé d’API. Il doit fonctionner comme l’API d’OpenAI et accepter les appels des pages web.",
  serviceAbout:
    "Utilisez Albert API, ou un autre service qui fonctionne comme l’API d’OpenAI, avec votre propre clé. Rien à installer.",
  setUpService: "Configurer…",
  serviceNone: "Service avec une clé d’API",
  serviceFrom: () =>
    service.url
      ? service.model || "Clé d’API"
      : !native
        ? "API d’OpenAI"
        : "Ou un autre service, avec une clé d’API",
  albertAbout: "Agents de l’État",
  otherService: "Un autre service",
  otherAbout: "Toute adresse compatible",
  albertWho:
    "Albert API est géré par la DINUM, la direction du numérique de l’État. Vous créez votre clé sur son site.",
  albertGuide: "Guide d’Albert API",
  address: "Adresse",
  key: "Clé d’API",
  keyKept: "Déjà enregistrée",
  keyOptional: "Inutile pour certains services",
  keyStays: "Garder la clé dans ce navigateur",
  keyBrowser:
    "Sinon, la clé est oubliée quand vous fermez l’onglet. Ne la gardez pas sur un ordinateur partagé.",
  keyPlace: () =>
    window.docgitHost?.platform === "mac"
      ? "La clé est gardée dans le trousseau de ce Mac et n’est envoyée qu’à cette adresse."
      : "La clé est gardée dans le dossier de DocGit sur cet ordinateur, sans chiffrement, et n’est envoyée qu’à cette adresse.",
  forgetKey: "Oublier la clé",
  connecting: "Connexion…",
  useModel: "Utiliser ce modèle",
  change: "Changer…",
  keyReady: "Connecté",
  keyMissing: "Non configuré",
  serviceText: (name, model) =>
    `${name} répond avec ${model}. Les petits modèles se trompent plus souvent.`,
  consentService: (name) => [
    `Vos messages et ce que lit l’agent dans ce projet sont transmis à ${name}, avec votre clé. Les mots que vous corrigez, reformulez ou définissez par un clic droit aussi.`,
    "L’agent peut lire le texte, l’historique, les commentaires, les points et les documents du contexte de ce projet. Il ne peut pas lire vos notes privées, vos fichiers importés ni vos autres projets.",
    `DocGit ne sait pas si ${name} garde ces données ou s’en sert pour entraîner une IA. Vérifiez ses conditions, et que vous avez le droit de lui transmettre ce document.`,
  ],
  pause: (seconds) =>
    `Le service est occupé. Nouvel essai dans ${seconds}\u00a0s…`,
  browserMore:
    "L’application de bureau fonctionne aussi avec Albert API, Mistral Vibe, Codex, Antigravity et Claude Code.",
  connect: "Connecter",
  disconnect: "Déconnecter",
  outsideText: (name) =>
    `${name} a sa propre fenêtre. Lancez-le et connectez-vous là-bas, puis demandez-lui de travailler sur ce projet.`,
  outsideMissing: (name) =>
    `DocGit n’a pas trouvé ${name} sur cet ordinateur. Pour l’installer\u00a0:`,
  consentOutside: (name, from) => [
    `Ce que ${name} lit dans ce projet est transmis à ${from}, avec votre propre compte.`,
    "Il peut lire le texte, l’historique, les commentaires, les points et les documents du contexte de ce projet. Il ne peut pas lire vos notes privées, vos fichiers importés ni vos autres projets.",
    `DocGit ne sait pas si ${from} garde ces données ou s’en sert pour entraîner une IA. Consultez ses conditions et les réglages de votre compte.`,
    `${name} peut utiliser le projet jusqu’à ce que vous le déconnectiez, ouvriez un autre projet ou fermiez la fenêtre. Il a aussi ses propres outils sur votre ordinateur. DocGit ne peut ni les voir ni les contrôler.`,
  ],
  opening: "Ouverture du projet…",
  waitsFor: (name) => `En attente de ${name}…`,
  connected: (name) =>
    `${name} est connecté. Écrivez-lui dans sa propre fenêtre. Ce qu’il fait apparaît ici.`,
  disconnected: (name) => `${name} n’a plus accès à ce projet.`,
  connectTitle: "Connectez-le une seule fois",
  movedTitle: "L’adresse a changé",
  runOnce: "Lancez ceci dans un terminal. Une seule fois suffit\u00a0:",
  thenStart: (name) =>
    `Lancez ensuite ${name}, ou relancez-le, et demandez-lui de travailler sur le document ouvert\u00a0:`,
  keyHint:
    "Cette commande contient la clé de votre projet ouvert. Ne la partagez pas.",
  setUpAgain: "Il ne trouve pas DocGit",
  newKey: "Créer une nouvelle clé",
  agree: "Continuer",
  cancel: "Annuler",
  starting: (name) => `Démarrage de ${name}…`,
  working: "Travail en cours…",
  waiting: "En attente de votre réponse",
  thinking: "Réflexion",
  steps: (n) => `${n} étapes`,
  plan: "Plan",
  allow: "Autoriser",
  allowAll: "Autoriser toutes les modifications",
  refuse: "Refuser",
  wants: "veut",
  ownTool: "veut utiliser son propre outil",
  ownToolHint:
    "Cet outil ne vient pas de DocGit. Il peut agir en dehors de ce projet.",
  answers: {
    yes: "Autorisé",
    no: "Refusé",
    late: "L’agent n’attend plus. Vous pouvez encore répondre.",
    gone: "Sans réponse",
  },
  states: {
    running: "en cours",
    done: "fait",
    failed: "sans effet",
    refused: "refusé, lecture seule",
  },
  notes: {
    stopped: "Arrêté.",
    late: "Pas de réponse à temps.",
    ended: "L’agent n’a pas pu terminer sa réponse.",
    limit: "L’agent a atteint sa limite. Demandez-lui de continuer.",
  },
  ended: "La conversation est terminée.",
  errors: {
    missing: "Le programme est introuvable.",
    program: "Ce programme n’a pas pu démarrer.",
    closed: "L’agent s’est arrêté. Relancez-le.",
    version:
      "Cette version de l’agent ne fonctionne pas avec DocGit. Mettez-la à jour.",
    tools:
      "Cette version de l’agent ne peut pas travailler sur les documents de DocGit. Mettez-la à jour.",
    slow: "L’agent ne répond pas. Réessayez.",
    "sign-in": "La connexion n’a pas abouti. Réessayez.",
    limit: "Le message est trop long.",
    link: "L’agent n’a pas pu ouvrir le projet. Réessayez.",
    elsewhere:
      "L’agent est maintenant connecté à une autre fenêtre, ou DocGit a redémarré. Il ne peut utiliser qu’un projet à la fois.",
    offline:
      "Le service est injoignable. Vérifiez l’adresse et votre connexion.",
    browser:
      "Le service est injoignable depuis cette page. Il est peut-être en panne, ou refuse les pages web. Essayez l’application de bureau.",
    albertWeb:
      "Albert API ne fonctionne pas depuis une page web. Utilisez l’application de bureau, ou saisissez une autre adresse ici.",
    address:
      "Aucun service trouvé à cette adresse. Elle doit commencer par https:// et finit souvent par /v1.",
    keyless: "Saisissez d’abord votre clé.",
    key: "Le service refuse cette clé.",
    keychain:
      "La clé n’a pas pu être lue dans le trousseau. Saisissez-la à nouveau.",
    rate: "Vous avez atteint la limite du service pour le moment. Réessayez plus tard.",
    credit: "Votre compte auprès de ce service n’a plus de crédit.",
    long: "Cette conversation est trop longue pour le modèle. Commencez-en une autre, ou choisissez un modèle plus grand.",
    toolless:
      "Ce modèle ne peut pas travailler sur les documents de DocGit. Choisissez-en un autre ci-dessous.",
    model: "Le service n’a pas ce modèle. Choisissez-en un autre.",
    down: "Le service rencontre un problème. Réessayez plus tard.",
    refused: "Le service a refusé la demande.",
    broken: "La réponse a été coupée. Réessayez.",
    busy: "Trop de demandes à la fois. Attendez la fin des autres.",
    storage: "Les réglages n’ont pas pu être enregistrés sur cet appareil.",
  },
  again: "Recommencer",
  access: "Ce que l’agent peut faire",
  accesses: {
    read: "Lecture seule",
    ask: "Demander avant de modifier",
    edit: "Modifier",
  },
  accessHints: {
    read: "L’agent répond et ne change rien.",
    ask: "Vous acceptez ou refusez chaque modification d’abord.",
    edit: "Les modifications sont faites tout de suite. Vous pouvez les annuler. L’agent demande toujours avant de supprimer une branche ou de décider d’un point.",
  },
  selection: "Sélection",
  dropSelection: "Ne pas joindre la sélection",
  queued: "Ensuite",
  for: "pour",
  experimental: "Expérimental. Validez d’abord, et relisez ce qu’il écrit.",
  prompts: [
    [
      "Relire le texte",
      "Relis le texte. Propose une meilleure rédaction là où un passage est obscur, contradictoire ou erroné, et commente ce que je dois trancher.",
      "review",
    ],
    [
      "Améliorer la sélection",
      "Propose une rédaction plus claire et plus courte du passage sélectionné, sans en changer le sens.",
      "write",
    ],
    [
      "Qu’est-ce qui a changé\u00a0?",
      "Explique ce qui a changé depuis le dernier commit, et pourquoi c’est important.",
      "changes",
    ],
    [
      "Comparer les branches",
      "Compare les branches. Dis simplement ce qui les sépare sur le fond et ce qu’il faut décider.",
      "compare",
    ],
    [
      "Résumer la dernière séance",
      "Qu’est-ce qui a changé depuis la dernière séance ? En cas de doute, demande-moi la version de départ. Utilise docgit_briefing avec des citations exactes pour les changements, les demandes, les décisions et les questions en suspens.",
      "changes",
    ],
    [
      "Proposer des compromis",
      "Lis le tableau comparatif. Propose une rédaction pour les lignes en désaccord avec docgit_propose_row et draft à true. Explique chaque compromis. Laisse-moi les choix définitifs et la validation.",
      "compare",
    ],
    [
      "Traiter les commentaires",
      "Parcours les commentaires ouverts. Pour chacun, dis-moi ce que tu ferais, puis fais-le si je suis d’accord.",
      "comment",
    ],
    [
      "Valider mes modifications",
      "Regarde les modifications non validées, propose un message de commit et valide-les.",
      "commit",
    ],
  ],
  contextPrompts: [
    [
      "Vérifier avec le contexte",
      "Compare le texte aux documents du contexte. Dis où ils se contredisent et ce que le texte oublie. Pour chaque point, cite le passage et indique le document et sa ligne.",
      "contents",
    ],
  ],
  indexPrompt:
    "Crée l’index des documents du contexte\u00a0: lis ceux qui n’y sont pas ou dont le résumé n’est plus à jour, et écris un résumé et des mots-clés pour chacun.",
  use: "Afficher l’agent à côté du texte",
  defaultAgent: "Agent par défaut",
  noDefault: "Pas encore choisi",
  defaultAccess: "Ce que peut faire une nouvelle conversation",
  installed: "Agents",
  settingsHint:
    "L’agent fonctionne sur votre ordinateur, avec votre propre compte. DocGit n’a pas de serveur et n’envoie rien de lui-même. Ce que lit l’agent est transmis à son éditeur, ou au service dont vous utilisez la clé.",
  settingsBrowser:
    "Ici, l’agent utilise un service dont vous avez une clé. Vos messages et ce que lit l’agent ne vont qu’à ce service.",
};
/** What is going to happen, for the question on a card: "Vibe wants to …". */
const wishes: Record<string, [string, string]> = {
  docgit_replace_text: ["edit the text", "modifier le texte"],
  docgit_insert: ["add passages", "ajouter des passages"],
  docgit_delete: ["remove passages", "supprimer des passages"],
  docgit_move: ["move a passage", "déplacer un passage"],
  docgit_set_style: ["change the style", "changer le style"],
  docgit_format: ["change the formatting", "changer la mise en forme"],
  docgit_edit_table: ["change a table", "modifier un tableau"],
  docgit_page_setup: ["change the page setup", "changer la mise en page"],
  docgit_suggest: ["suggest wording", "proposer une rédaction"],
  docgit_comment: ["write a comment", "écrire un commentaire"],
  docgit_answer_comment: ["answer a comment", "répondre à un commentaire"],
  docgit_commit: ["commit the changes", "valider les modifications"],
  docgit_create_branch: ["create a branch", "créer une branche"],
  docgit_switch_branch: ["go to another branch", "changer de branche"],
  docgit_rename_branch: ["rename the branch", "renommer la branche"],
  docgit_delete_branch: ["delete a branch", "supprimer une branche"],
  docgit_tag: ["change a tag", "modifier une étiquette"],
  docgit_restore: ["restore a version", "restaurer une version"],
  docgit_arrange_columns: [
    "reorder the comparison columns",
    "réorganiser les colonnes du tableau",
  ],
  docgit_propose_row: [
    "propose final text for a row",
    "proposer le texte final d’une ligne",
  ],
  docgit_merge: ["merge branches", "fusionner des branches"],
  docgit_decide_point: ["decide a point", "décider d’un point"],
  docgit_undo: ["undo or redo", "annuler ou rétablir"],
  docgit_context_index: [
    "write the index of the context",
    "écrire l’index du contexte",
  ],
};
export const words = (french: boolean) => (french ? fr : en);
export const wish = (tool: string, french: boolean) =>
  wishes[tool]?.[Number(french)] ?? tool;

/** The words that the tools use for what they do, for the person who reads a card. */
const acts: Record<string, [string, string]> = {
  reply: ["Reply", "Répondre"],
  resolve: ["Resolve", "Résoudre"],
  reopen: ["Reopen", "Rouvrir"],
  accept: ["Accept", "Accepter"],
  decline: ["Decline", "Refuser"],
  delete: ["Delete", "Supprimer"],
  merge: ["Merge", "Fusionner"],
  take: [
    "Every difference becomes a point",
    "Chaque différence devient un point",
  ],
  propose: ["Propose", "Proposer"],
  agree: ["Agree", "Accepter"],
  approve: ["Approve", "Approuver"],
  park: ["Park", "Mettre de côté"],
  undo: ["Undo", "Annuler"],
  redo: ["Redo", "Rétablir"],
  paper: ["Paper", "Papier"],
  landscape: ["Landscape", "Paysage"],
  margins: ["Margins", "Marges"],
  header: ["Header", "En-tête"],
  footer: ["Footer", "Pied de page"],
  cover: ["Cover page", "Page de garde"],
  font: ["Font", "Police"],
  text: ["Text size, in half points", "Corps du texte, en demi-points"],
  add_row: ["Add a row", "Ajouter une ligne"],
  add_column: ["Add a column", "Ajouter une colonne"],
  delete_row: ["Remove the row", "Supprimer la ligne"],
  delete_column: ["Remove the column", "Supprimer la colonne"],
  delete_table: ["Remove the table", "Supprimer le tableau"],
};
export const acting = (word: string, french: boolean) =>
  acts[word]?.[Number(french)] ?? styleLabel(word, french);
