# DocGit on your computer

[Français](#docgit-sur-votre-ordinateur) · [Build and test](#building)

**Preview. Use only fictional or public texts.** [Download the alpha](https://github.com/kilianvivien/DocGit/releases). The first alpha was tried on a real Mac, the latest one not yet. The Windows app has never been used.

## Install

**Mac.** Apple silicon, macOS 15 or later. The toolbar and sidebar use Liquid Glass from macOS 26. DocGit is not notarized by Apple, so the first start takes one more step.

1. Unzip the file and move DocGit to **Applications**.
2. Open DocGit. macOS says that it cannot check the app. Choose **Done**.
3. Open **System Settings > Privacy & Security**. Scroll down to the message about DocGit and choose **Open Anyway**.
4. Confirm with your password. The next starts are normal.

Do this only with a file whose checksum matches the published one. [Apple’s explanation](https://support.apple.com/en-us/102445).

**Linux.** Install the `.deb` file on Ubuntu 24.04 or Debian 13.

**Windows.** Run the installer, or unzip the other file and start `docgit.exe`. The app is not signed, so SmartScreen warns about it. Windows 11 has the WebView2 component it needs.

## What is different from the web

- **A project is a file** that you name and place yourself. Samples go to the application’s own folder. **Delete project** moves the file to the Trash. **Remove from the list** leaves it where it is.
- **Word, Markdown and text files open without a project.** They change only when you save. The first time, DocGit says what the new file leaves out, and keeps the file as it was beside it. **Keep its history in a project** turns the file into a project.
- **Each project is open in one window.** Opening it again brings that window forward.
- **An agent beside the text**, experimental. Mistral Vibe, Codex or Antigravity works in the open project with your own account, from the **Agent** tab. What it reads goes to its maker. [Agent mode](AGENT_MODE.md) says what it can do.
- **Watch a folder.** Choose it from the menu of a project. DocGit offers to import the Word, Writer and Markdown files that arrive while it runs.
- **The room screen** fills the second display. If that display is unplugged, the room disappears and never moves to your own screen. It returns with the same text. On a Mac, choose **Extend** and not **Mirror** in the display settings.
- **Synced folders.** Close a project before opening it on another computer. If another version replaces the file while it is open, DocGit saves yours in a file beside it and tells you. To bring the two together, open one and choose **Join another copy…** in the project menu, then pick the other file. Its branches appear beside yours, with their uncommitted text. Nothing is merged, and the other file is only read.

## Limits

Two branches of one project cannot be shown side by side yet. Returned files, exports and other limits are [the same as on the web](WEB_PROTOTYPE.md#supported-files-and-limits).

## DocGit sur votre ordinateur

**Aperçu. Utilisez uniquement des textes fictifs ou publics.** [Télécharger la version alpha](https://github.com/kilianvivien/DocGit/releases). La première alpha a été essayée sur un vrai Mac, pas encore la dernière. L’application Windows n’a jamais été utilisée.

### Installer

**Mac.** Puce Apple, macOS 15 ou plus récent. La barre d’outils et le volet latéral utilisent Liquid Glass à partir de macOS 26. DocGit n’est pas notarié par Apple, d’où une étape de plus au premier lancement.

1. Décompressez le fichier et placez DocGit dans **Applications**.
2. Ouvrez DocGit. macOS indique qu’il ne peut pas vérifier l’application. Choisissez **Terminé**.
3. Ouvrez **Réglages Système > Confidentialité et sécurité**. Descendez jusqu’au message sur DocGit et choisissez **Ouvrir quand même**.
4. Confirmez avec votre mot de passe. Les lancements suivants sont normaux.

Faites-le uniquement si la somme de contrôle du fichier est celle qui a été publiée. [Explication d’Apple](https://support.apple.com/fr-fr/102445).

**Linux.** Installez le fichier `.deb` sur Ubuntu 24.04 ou Debian 13.

**Windows.** Lancez l’installateur, ou décompressez l’autre fichier et lancez `docgit.exe`. L’application n’est pas signée : SmartScreen affiche un avertissement. Windows 11 contient le composant WebView2 nécessaire.

### Ce qui change par rapport au web

- **Un projet est un fichier** que vous nommez et placez vous-même. Les exemples vont dans le dossier de l’application. **Supprimer le projet** met le fichier à la corbeille. **Retirer de la liste** le laisse à sa place.
- **Les fichiers Word, Markdown et texte s’ouvrent sans projet.** Ils ne changent que lorsque vous enregistrez. La première fois, DocGit indique ce que le nouveau fichier omet et garde le fichier d’origine à côté. **Garder l’historique dans un projet** le transforme en projet.
- **Chaque projet est ouvert dans une seule fenêtre.** L’ouvrir de nouveau ramène cette fenêtre au premier plan.
- **Un agent à côté du texte**, expérimental. Mistral Vibe, Codex ou Antigravity travaille dans le projet ouvert avec votre propre compte, depuis l’onglet **Agent**. Ce qu’il lit est transmis à son éditeur. [Le mode agent](AGENT_MODE.md) dit ce qu’il peut faire (en anglais).
- **Surveiller un dossier.** Choisissez-le dans le menu d’un projet. DocGit propose d’importer les fichiers Word, Writer et Markdown qui arrivent pendant qu’il fonctionne.
- **L’écran de la salle** occupe le second écran. Si cet écran est débranché, la projection disparaît et ne passe jamais sur le vôtre. Elle revient avec le même texte. Sur Mac, choisissez d’étendre le bureau et non de le recopier dans les réglages des moniteurs.
- **Dossiers synchronisés.** Fermez un projet avant de l’ouvrir sur un autre ordinateur. Si une autre version remplace le fichier pendant qu’il est ouvert, DocGit enregistre la vôtre dans un fichier voisin et vous le dit. Pour réunir les deux, ouvrez l’un et choisissez **Réunir avec une autre copie…** dans le menu du projet, puis l’autre fichier. Ses branches apparaissent à côté des vôtres, avec leur texte non validé. Rien n’est fusionné et l’autre fichier est seulement lu.

### Limites

Deux branches d’un même projet ne peuvent pas encore être affichées côte à côte. Les autres limites sont [les mêmes que sur le web](WEB_PROTOTYPE.md#docgit-sur-le-web).

## Building

Each script makes its packages and checksums under `target/`. The [Desktop workflow](../.github/workflows/desktop.yml) runs all three on every push and keeps the results.

| System | Needs, besides Node and Rust | Command | Result |
|---|---|---|---|
| Mac | Xcode 26 | `sh mac/build.sh` | `target/mac/DocGit.app` and a zip |
| Linux | `libwebkit2gtk-4.1-dev`, `libxdo-dev` | `sh desktop/packaging/linux.sh` | `target/linux/*.deb` |
| Windows | Visual Studio build tools. Inno Setup 6 for the installer | `desktop\packaging\windows.ps1` after `npm run build` | `target\windows\*.zip`, `*.exe` |

### On your Mac

From the folder of the repository, this checks that Xcode, Rust and Node are there, and names what is missing:

```bash
sh mac/build.sh check
```

This builds the app and puts it in Applications. An older copy goes to the trash. Your projects are not touched.

```bash
sh mac/build.sh install
```

Use `open` in place of `install` to try the app without installing it. The first build takes the longest, because it fetches the packages and compiles everything. Xcode 26 gives the glass of macOS 26. An older one builds the older look. The app is signed for this Mac only: on another one, macOS asks for confirmation before the first start.

On Windows, `npm run build` needs a POSIX shell such as the one that comes with Git.

`sh mac/build.sh test` also starts the app with a sample, checks windows, menus, room and saving, measures memory, and puts pictures in `target/mac/checks`. `DOCGIT_FOLDER` gives the Linux and Windows app another folder for its data.

[Desktop updates](UPDATES.md) says how a version reaches the apps in use.

To publish, add the notes as `docs/releases/<version>.md`, with the commit on the first line. The [Release workflow](../.github/workflows/release.yml) takes the files built on `main` for that commit, checks them and creates a pre-release.

### To try on a real Mac

- [ ] First launch from the zip, on a Mac that never had DocGit, in both languages
- [ ] The pane on the right: its toolbar button, ⌥⌘I, dragging its edge, and the left sidebar folding in a small window
- [ ] The agent: installed programs are found when DocGit is started from the Finder, one is chosen by hand, the sign-in opens the browser, and nothing is left running after the window closes and after quitting
- [ ] **Agent** in the View menu, and ⌥⌘A: it opens the agent with the caret in the message, has a tick while it is open, closes it, and is grey when agents are off in the settings
- [ ] An [update](UPDATES.md) from one version to the next, one that fails to start, and one refused because a window could not save
- [ ] **About** in the settings, and its sheet of licences
- [ ] The settings, category by category, and the counts on the tabs of the pane
- [ ] Undo with ⌘Z and from the menu, across typing, a deleted comment, the page setup and a commit
- [ ] Moving the window by the empty part of the toolbar, with and without tabs, and the double click there
- [ ] Glass in light and dark, with Reduce Transparency, Increase Contrast and Reduce Motion
- [ ] Typing with accents, spelling and dictation. VoiceOver and full keyboard access
- [ ] Tabs, full screen, and windows restored after quitting and after a restart
- [ ] Room on a projector. Unplug it and plug it back in during a session
- [ ] A project in iCloud Drive, changed from a second Mac, then **Join another copy…** with the file beside it
- [ ] A notification from a watched folder, with DocGit in the background
- [ ] A project downloaded from the web prototype
- [ ] Budgets on the reference Mac
- [ ] The [comparison for D6](decisions/0002-mac-shell.md#how-to-settle-it)

On Linux and Windows: a screen reader, a real projector, several scalings of the display, and on Linux Wayland. On Windows also everything above that is not about the Mac.
