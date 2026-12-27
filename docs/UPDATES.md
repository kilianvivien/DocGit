# Desktop updates

The desktop apps can check for a new version, download it and install it. The public key of the owner is in the app since 27 December 2026, so **versions from 0.1.0 on can update**. Alpha 1 and alpha 2 cannot. On 27 December 2026 a Mac went from a temporary 0.0.9 to the published 0.1.0 through the app, twice.

The [Mac release handover](MAC_RELEASE_HANDOVER.md) goes through the first release step by step.

## What the app does

1. It asks GitHub for the list of releases, only if the person turned on **Check for updates of the desktop app** or chose **Check now**. The check is off at first. The request carries nothing about the person or the documents. GitHub sees the address of the computer, as any site does.
2. It takes the newest release that has a signed description, `DocGit-update.json`, and is newer than itself. An unsigned release is not offered. A bad signature is refused and reported.
3. It shows the version, its date, its size and its news. **Download** fetches the package and compares its size and SHA-256 with the signed description.
4. **Restart and update** saves the work, closes the windows as usual and ends the app. If a window cannot save and the person keeps it open, nothing is installed.
5. A helper, which is the same program started with `--update`, waits for the end of the app and puts the new version in its place. If the new version does not show its page within 60 seconds, the helper puts the version before back, starts it, and the settings say what happened.

| System | What is replaced | If it does not start |
|---|---|---|
| Mac | `DocGit.app`, where it is. Its folder must be writable, and an app that was never moved out of Downloads may not be able to | The app before comes back |
| Windows | `docgit.exe`, installed or unzipped | The program before comes back |
| Linux | The Debian package, with `pkexec dpkg --install`. The system asks for the password | **Nothing comes back by itself.** The package before is on GitHub |

Where the app cannot replace itself, it offers GitHub instead. The code is in [`desktop/src/update.rs`](../desktop/src/update.rs) and [`web/updates.ts`](../web/updates.ts). The network is that of the system’s `curl`, with its proxy and certificates. The signature is Ed25519.

## Set up the key, once

The key stays on the owner’s computer. **Whoever has it can put any program on the computers of the people who use DocGit.** Without it, the apps in use can never be updated again, so keep a second copy offline, with its passphrase elsewhere.

```bash
npm run update:key -- ~/docgit-update-key.pem
```

The command asks for a passphrase and prints the public half. Add that line to `KEYS` in `desktop/src/update.rs`. This turns updates on in every app built from then on. Several keys can stand there, so a new one can be introduced in one release and the old one removed in a later one.

## With each release

1. Raise `VERSION` in `desktop/src/update.rs` before the build. A test fails when it is behind the published notes.
2. Publish the release as [before](DESKTOP.md#building). Its notes need a list after `**New since …**` and one after `**Nouveautés …**`. The apps show these lists.
3. Download the four packages and `SHA256SUMS.txt` into an empty folder, and try them.
4. Sign them. The command checks the sums, the version and the key first.

```bash
npm run update:sign -- ~/docgit-update-key.pem ~/Downloads/release v0.1.0-alpha.3
```

For a release without every system, the command ends with those it has, such as `mac,linux`. The folder holds their packages and `SHA256SUMS.txt`. The apps of the other systems then have nothing to install.

5. Add `DocGit-update.json` and `DocGit-update.json.sig` to the release. From that moment the apps offer it. To withdraw it, remove both files.

A Linux release that needs a new package of the system must say so in its notes: `dpkg` does not fetch it.

## What was tried on a Mac

On 27 December 2026, on macOS 27 with Apple silicon, from a temporary build that called itself 0.0.9:

- **Check now** found 0.1.0 on GitHub and showed its French notes. The download, the restart and the replacement worked. The installed app was identical to the published one, and the project and the settings were unchanged.
- With an unfinished comment, the app said that it would be lost and asked before the restart.
- With its connections sent to an address that does not answer, the check said that the version could not be fetched.

## What is not checked

- What the Keychain asks after an update on a Mac. The app is signed ad hoc, so macOS may ask again for permission to read a saved key. The updates tried did not use an agent.
- The return to the version before on a Mac, when the new one does not start.
- The replacement on Windows. The checks replaced a script, and once the real Linux program, outside of a package.
- `pkexec` and the question for the password on Linux.
- A real proxy, and a disk that fills up in the middle.
