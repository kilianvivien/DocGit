# Handover: test the Mac app and release 0.1.0

**[0.1.0](https://github.com/kilianvivien/DocGit/releases/tag/v0.1.0) was published on 27 December 2026, and [an update to it worked](#6-prove-that-updates-work).** Follow the steps again for the next version. The test list says what is still open.

The Mac app is built and tested on your Mac. On 27 December 2026 it compiled there and passed its own checks. The Linux package is built in a cloud session with `sh desktop/packaging/linux.sh`. On 27 December 2026 it was installed on Ubuntu 24.04 in a cloud session and tried on a virtual screen: it starts, opens a sample, saves, commits and restarts. **A cloud session may not create releases**, so download the package from it, and publish both from your Mac. Windows stays on alpha 2, because the GitHub workflows are off and nothing else builds it.

**Both packages need the same public update key inside.** So make the key first (step 3), then build both from one commit. A Linux package built before that can be tried, but must be replaced: it could never update itself.

| Ready in the repository | Only you can do it |
|---|---|
| Version 0.1.0 in the app, the [release notes](releases/v0.1.0.md) in both languages, scripts that sign a release for the Mac and Linux, the update window | Build, test, make the update key, publish |

## 1. Build

### The signature

Releases are signed ad hoc and not notarized, like the other Mac apps of the owner. No certificate is needed, and `build.sh` signs by itself. What protects updates is the update key of [step 3](#3-turn-on-updates).

An ad hoc signature belongs to one build only, so macOS sees each version as another program. It may ask again for an API key kept in the Keychain after an update. The test list below checks this.

### Make the app

Get the latest `main` in a clean folder. The first command checks for Xcode 26, Rust and Node 24, and names what is missing.

```bash
git fetch origin main && git switch main && git merge --ff-only origin/main
```

```bash
sh mac/build.sh check
```

```bash
sh mac/build.sh test
```

`test` builds the app, starts it with a sample, checks windows, menus, the room, the menu bar and saving, and puts pictures in `target/mac/checks`. Close other windows that could cover it.

**If it does not compile**, look first at what was written without a compiler:

| File | What is new |
|---|---|
| [`Model.swift`](../mac/Sources/Model.swift) | Apple’s model. Needs the SDK of macOS 26. With an older one it is left out |
| [`Tray.swift`](../mac/Sources/Tray.swift) | The menu in the menu bar |
| [`App.swift`](../mac/Sources/App.swift), [`Host.swift`](../mac/Sources/Host.swift), [`Menus.swift`](../mac/Sources/Menus.swift), [`ProjectWindow.swift`](../mac/Sources/ProjectWindow.swift), [`Room.swift`](../mac/Sources/Room.swift) | Their connections to both, the update helper, and a room that returns blank |
| [`service.rs`](../desktop/src/service.rs) | The key in the Keychain. The compiler checked its types for the Mac. It was never linked there |

An error such as `Undefined symbols … _SecItem` means that a framework is missing on the `swiftc` line of [`build.sh`](../mac/build.sh). `Security` and `CoreFoundation` were added there without a Mac to try them.

## 2. Test

```bash
sh mac/build.sh install
```

This puts the app in Applications and the older one in the Trash. Projects are not touched. **Use only fictional texts**, and copy any project that matters first.

### Result on 27 December 2026

On macOS 27.3.1 with Apple silicon, in French. The owner tried the menu bar, Apple’s model, the imports and Albert API and found no fault, and worked with a real Mistral Vibe account. **The owner chose to publish without the rest.** Not tried: Claude Code, the room on a projector, a restart of DocGit, the Keychain after a new build, and [the rest](#the-rest).

### What was new and had never run on a Mac

- [ ] **Menu bar.** The icon appears. It lists the open projects, opens a new window, commits, and shows when the agent waits. **Hide from Menu Bar** removes it, and the DocGit menu brings it back. It works with no window open.
- [ ] **Apple’s model.** Right-click a sentence, then **Correct** and **Rephrase**. Right-click a word, then **Define**. Do it in English and in French. Nothing changes before you accept. Turn Apple Intelligence off: the entries go away, and **All commands** says how to turn it on.
- [ ] **Albert API.** In the agent’s pane, choose **Albert API**, then **Set up…**, and paste a key. DeepSeek is chosen at first. Ask it to change a sentence, refuse once, then allow. Stop it in the middle of an answer. Try `gpt-oss-120b` too, which Albert recommends for writing.
- [ ] **Keychain.** In Keychain Access, look for “DocGit agent service”. Restart DocGit: the key still works. **Forget the key** removes the entry.
- [ ] **Keychain after a new build.** Save an API key, change nothing else, build and install again, then use the agent. The signature is ad hoc, so macOS may ask for permission after each new version. This was not tried. If it asks, say so in the notes.
- [ ] **Claude Code.** Choose it in the pane, then **Connect**. Copy the command into a terminal, start `claude` and ask it to change the open document. The question appears in DocGit. Restart both: it connects again without the command.
- [ ] **Imports.** Start a project from a PDF, a `.doc`, a `.pptx` and an `.xlsx`. The warning above the preview fits the file. The original can still be saved.
- [ ] **Room.** Show a text, press ⌥⌘B: the screen is empty. Unplug the projector and plug it in again: it returns empty.

### The rest

- [ ] First start on a Mac that never had DocGit, in both languages, with the zip downloaded from a site, so that macOS shows its warning
- [ ] Undo, tabs, full screen, windows after a restart, light and dark, VoiceOver
- [ ] Open the Word and Writer copies of one real-looking text in Microsoft Word and LibreOffice

The [full list](DESKTOP.md#to-try-on-a-real-mac) has more. For each fault, note the step, the version of macOS and a picture without private text.

**Enough for 0.1.0:** the checks of `mac/build.sh test` pass, everything in the first list was tried, and no fault loses or changes a text. Anything else can be a known limit in the notes.

## 3. Turn on updates

**Done on 27 December 2026.** The owner made the key and its public half is in the app. These were the steps:

1. Make the key. It asks for a passphrase and prints the public half.

```bash
npm run update:key -- ~/docgit-update-key.pem
```

2. Copy the key to a second, offline place, and its passphrase to another. **Whoever has both can put any program on the Macs of your users. Whoever loses them can never update those Macs again.** Never commit the key.
3. Put the printed line in `KEYS`, in [`desktop/src/update.rs`](../desktop/src/update.rs). The public half is not a secret. A cloud session can do this step when you paste the line there. The key itself must stay with you.
4. Build again. In **Settings > Updates**, **Check now** can be chosen. It finds nothing yet.

The automatic check stays off until a person turns it on. This follows the rule that DocGit sends nothing by itself.

## 4. Prepare the release

1. Adapt the [notes](releases/v0.1.0.md) to what you saw. The two lists after **New since…** and **Nouveautés…** are what the update window shows. Take out what did not work.
2. Commit the key line, the corrections and the notes. Push to `main`, and check that the folder is clean:

```bash
git status --short && git rev-parse HEAD origin/main
```

3. Build from exactly this commit, and collect the package:

```bash
sh mac/build.sh release
```

This does the same as `test`, but refuses to go on with changes that are not committed.

```bash
mkdir ~/docgit-0.1.0 && cp target/mac/DocGit-mac-arm64.zip ~/docgit-0.1.0/
```

4. Add the Linux package, **built from the same commit**, to the folder. Then list both:

```bash
(cd ~/docgit-0.1.0 && shasum -a 256 DocGit-mac-arm64.zip docgit_0.1.0_amd64.deb > SHA256SUMS.txt)
```

5. Sign them. The words at the end name the systems of this release. The command refuses a wrong version, an unknown key or a changed package.

```bash
npm run update:sign -- ~/docgit-update-key.pem ~/docgit-0.1.0 v0.1.0 mac,linux
```

The folder now holds five files: the two packages, `SHA256SUMS.txt`, `DocGit-update.json` and `DocGit-update.json.sig`.

## 5. Publish

1. Make a draft. Nobody sees it, and no app is offered it.

```bash
tail -n +2 docs/releases/v0.1.0.md > /tmp/docgit-notes.md && gh release create v0.1.0 ~/docgit-0.1.0/* --draft --target "$(git rev-parse HEAD)" --title "DocGit 0.1.0" --notes-file /tmp/docgit-notes.md
```

2. Open the draft on GitHub, read both languages, download the zip and start it.
3. Publish it as the latest release:

```bash
gh release edit v0.1.0 --draft=false --latest
```

## 6. Prove that updates work

Apps from alpha 2 have no update function, so nobody is offered 0.1.0. The first real use is 0.1.1. Try the whole way with 0.1.0 right after publishing:

1. In a separate copy of the repository, set `VERSION` to `0.0.9` in `desktop/src/update.rs`, without committing it, and run `sh mac/build.sh install`.
2. **Settings > Updates > Check now** offers 0.1.0 with its notes. Download it, then **Restart and update**.
3. DocGit starts as 0.1.0, and **About** says so. The projects are there. Check what the Keychain asks.
4. Do it again with unsaved words in a dialog, and once without a network.

**Done on 27 December 2026.** Points 1 to 4 worked, with an unfinished comment as the unsaved words, and with the connections of the app sent nowhere instead of a network turned off. The Keychain was not checked, because no agent was used after the update. See [what was tried](UPDATES.md#what-was-tried-on-a-mac).

If something is wrong, remove `DocGit-update.json` and its `.sig` from the release. The apps then stop offering it.

For the next version, raise `VERSION` in `update.rs` and `CFBundleShortVersionString` in [`Info.plist`](../mac/Info.plist), add notes under its name in `docs/releases`, and start again from step 4. [Desktop updates](UPDATES.md) explains how it works.

## Decisions that wait for you

1. **DeepSeek as the first model of Albert.** Albert’s [guide](https://guides.ia.numerique.gouv.fr/albert-api/modeles/available-models) advises it for code only, warns that it may censor some answers, and will limit it to partner administrations. It recommends `gpt-oss-120b` for writing.
2. **Windows.** To release it too, turn the workflows on again as the [handover](HANDOVER.md#start-here) says, and sign without naming systems.
