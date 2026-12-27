import Foundation

/// The words of the menus, the toolbar and the alerts. A language that misses one does not compile.
struct Words {
    var about, settings, services, hide, hideOthers, showAll, quit: String
    var file, newWindow, newTab, newProject, openProject, openFile, save, saveAs, keepHistory: String
    var pageSetup, exportPdf, printPages, asText, asPages, asPairs: String
    var importDocument, watchFolder, exportWord, copyProject, deleteProject, close: String
    var edit, undo, redo, cut, copy, paste, selectAll, find: String
    var raised, lowered, plain, alignLeft, alignCenter, alignRight, justify, newPage: String
    var zoomIn, zoomOut, zoomReset: String
    var format, bold, italic, underline, strike, link, note, trackedText, style: String
    var paragraph, heading1, heading2, heading3, article, bullet, number, quote: String
    var table, newTable, row, column, headerRow, dropRow, dropColumn, dropTable: String
    var branch, newBranch, renameBranch, deleteBranch, commit, undoStep, redoStep: String
    var session, changes, columns, record, closeRoom: String
    var view, write, tracks, compare, pane, agent, sidebar, formatting, fullScreen, nativeColumns: String
    var window, minimize, zoom, bringAll, help, guide, examples: String
    var room, views, arrived, arrivedText, closeAnyway, closeText, cancel: String
    var cannotStart, cannotStartText, starting, noPoints, tryTyping, trialNote: String
    var blankRoom, showTray, hideTray, openProjects, agentAsks, agentHere, agentWaits: String

    static var french = false
    static var now: Words { french ? fr : en }

    static let en = Words(
        about: "About DocGit", settings: "Settings…", services: "Services", hide: "Hide DocGit",
        hideOthers: "Hide Others", showAll: "Show All", quit: "Quit DocGit",
        file: "File", newWindow: "New Window", newTab: "New Tab", newProject: "New Project…",
        openProject: "Open Project…", openFile: "Open a File Without a Project…", save: "Save",
        saveAs: "Save As…", keepHistory: "Keep History in a Project…",
        pageSetup: "Page Setup…", exportPdf: "Export to PDF…", printPages: "Print…", asText: "Continuous Text", asPages: "Pages",
        asPairs: "Two Pages",
        importDocument: "Import Documents…", watchFolder: "Watch a Folder…",
        exportWord: "Export to Word…", copyProject: "Save a Copy of the Project…",
        deleteProject: "Delete Project…", close: "Close",
        edit: "Edit", undo: "Undo", redo: "Redo", cut: "Cut", copy: "Copy", paste: "Paste",
        selectAll: "Select All", find: "Find…",
        raised: "Superscript", lowered: "Subscript", plain: "Clear Formatting",
        alignLeft: "Align Left", alignCenter: "Center", alignRight: "Align Right",
        justify: "Justify", newPage: "Start on a New Page",
        zoomIn: "Zoom In", zoomOut: "Zoom Out", zoomReset: "Actual Size",
        format: "Format", bold: "Bold", italic: "Italic", underline: "Underline",
        strike: "Strikethrough", link: "Link…", note: "Footnote",
        trackedText: "Show Changes in the Text", style: "Style",
        paragraph: "Text", heading1: "Heading 1", heading2: "Heading 2", heading3: "Heading 3",
        article: "Numbered Article", bullet: "Bulleted List", number: "Numbered List",
        quote: "Quote",
        table: "Table", newTable: "Insert Table", row: "Add Row", column: "Add Column",
        headerRow: "Header Row", dropRow: "Delete Row", dropColumn: "Delete Column",
        dropTable: "Delete Table",
        branch: "Branch", newBranch: "New Branch…", renameBranch: "Rename Branch…",
        deleteBranch: "Delete Branch", commit: "Commit…", undoStep: "Undo Last Project Action",
        redoStep: "Redo Project Action",
        session: "Session", changes: "Changes", columns: "Table",
        record: "Session Record", closeRoom: "Close the Room Screen",
        view: "View", write: "Write", tracks: "Tracks", compare: "Compare",
        pane: "Points and Lens", agent: "Agent", sidebar: "Sidebar",
        formatting: "Formatting Bar", fullScreen: "Enter Full Screen",
        nativeColumns: "Columns in SwiftUI (Trial)",
        window: "Window", minimize: "Minimize", zoom: "Zoom", bringAll: "Bring All to Front",
        help: "Help", guide: "Guide", examples: "Samples",
        room: "Room", views: "Views", arrived: "New document",
        arrivedText: "A document arrived in a watched folder.",
        closeAnyway: "Close Anyway", closeText: 
            "The last text you typed could not be saved. Closing the window loses it.",
        cancel: "Cancel",
        cannotStart: "DocGit cannot use its folder.",
        cannotStartText: "Check the free space and the access rights, then start DocGit again.",
        starting: "Starting version", noPoints: "No points on this branch.",
        tryTyping: "Try typing here. Nothing is saved.",
        trialNote: "Trial of a native screen, for comparison with Points, Columns.",
        blankRoom: "Empty the Room Screen", showTray: "Show in Menu Bar",
        hideTray: "Hide from Menu Bar", openProjects: "Open",
        agentAsks: "The Agent Waits for Your Answer", agentHere: "Claude Code Is Connected",
        agentWaits: "Waiting for Claude Code")

    static let fr = Words(
        about: "À propos de DocGit", settings: "Réglages…", services: "Services",
        hide: "Masquer DocGit", hideOthers: "Masquer les autres", showAll: "Tout afficher",
        quit: "Quitter DocGit",
        file: "Fichier", newWindow: "Nouvelle fenêtre", newTab: "Nouvel onglet",
        newProject: "Nouveau projet…", openProject: "Ouvrir un projet…",
        openFile: "Ouvrir un fichier sans projet…", save: "Enregistrer",
        saveAs: "Enregistrer sous…", keepHistory: "Garder l’historique dans un projet…",
        pageSetup: "Mise en page…", exportPdf: "Exporter en PDF…", printPages: "Imprimer…", asText: "Texte continu",
        asPages: "Pages", asPairs: "Deux pages",
        importDocument: "Importer des documents…", watchFolder: "Surveiller un dossier…",
        exportWord: "Exporter vers Word…", copyProject: "Enregistrer une copie du projet…",
        deleteProject: "Supprimer le projet…", close: "Fermer",
        edit: "Édition", undo: "Annuler", redo: "Rétablir", cut: "Couper", copy: "Copier",
        paste: "Coller", selectAll: "Tout sélectionner", find: "Rechercher…",
        raised: "Exposant", lowered: "Indice", plain: "Effacer la mise en forme",
        alignLeft: "Aligner à gauche", alignCenter: "Centrer", alignRight: "Aligner à droite",
        justify: "Justifier", newPage: "Commencer sur une nouvelle page",
        zoomIn: "Agrandir", zoomOut: "Réduire", zoomReset: "Taille réelle",
        format: "Format", bold: "Gras", italic: "Italique", underline: "Souligné",
        strike: "Barré", link: "Lien…", note: "Note de bas de page",
        trackedText: "Afficher les modifications dans le texte", style: "Style",
        paragraph: "Texte", heading1: "Titre 1", heading2: "Titre 2", heading3: "Titre 3",
        article: "Article numéroté", bullet: "Liste à puces", number: "Liste numérotée",
        quote: "Citation",
        table: "Tableau", newTable: "Insérer un tableau", row: "Ajouter une ligne",
        column: "Ajouter une colonne", headerRow: "Ligne d’en-tête",
        dropRow: "Supprimer la ligne", dropColumn: "Supprimer la colonne",
        dropTable: "Supprimer le tableau",
        branch: "Branche", newBranch: "Nouvelle branche…", renameBranch: "Renommer la branche…",
        deleteBranch: "Supprimer la branche", commit: "Valider…",
        undoStep: "Annuler la dernière action du projet",
        redoStep: "Rétablir l’action du projet",
        session: "Session", changes: "Modifications", columns: "Tableau",
        record: "Relevé de session", closeRoom: "Fermer l’écran de la salle",
        view: "Présentation", write: "Rédiger", tracks: "Pistes", compare: "Comparer",
        pane: "Points et loupe", agent: "Agent", sidebar: "Volet latéral",
        formatting: "Barre de mise en forme", fullScreen: "Activer le mode plein écran",
        nativeColumns: "Colonnes en SwiftUI (essai)",
        window: "Fenêtre", minimize: "Placer dans le Dock", zoom: "Réduire/agrandir",
        bringAll: "Tout ramener au premier plan",
        help: "Aide", guide: "Guide", examples: "Exemples",
        room: "Salle", views: "Vues", arrived: "Nouveau document",
        arrivedText: "Un document est arrivé dans un dossier surveillé.",
        closeAnyway: "Fermer quand même",
        closeText: 
            "Le dernier texte saisi n’a pas pu être enregistré. Fermer la fenêtre le supprime.",
        cancel: "Annuler",
        cannotStart: "DocGit ne peut pas utiliser son dossier.",
        cannotStartText: "Vérifiez l’espace libre et les droits d’accès, puis relancez DocGit.",
        starting: "Version de départ", noPoints: "Aucun point sur cette branche.",
        tryTyping: "Essayez d’écrire ici. Rien n’est enregistré.",
        trialNote: "Essai d’un écran natif, à comparer avec Points, Colonnes.",
        blankRoom: "Vider l’écran de la salle", showTray: "Afficher dans la barre des menus",
        hideTray: "Retirer de la barre des menus", openProjects: "Ouverts",
        agentAsks: "L’agent attend votre réponse", agentHere: "Claude Code est connecté",
        agentWaits: "En attente de Claude Code")
}
