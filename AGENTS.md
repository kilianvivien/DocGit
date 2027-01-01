# Working on DocGit

## Start from the latest main

- Before reading the handover or planning changes, inspect `git status -sb` and fetch the current main branch with `git fetch origin main:refs/remotes/origin/main`. Do this at the start of every task, even when the workspace is already populated.
- Verify with `git merge-base --is-ancestor origin/main HEAD`. If behind, fast-forward a clean branch with `git merge --ff-only origin/main`. If histories diverge or local edits would be affected, preserve all work and integrate safely or use a separate worktree based on the fetched main. Never discard changes or force-push.
- Before planning, also fetch and list **every** remote branch, latest first: `git fetch origin '+refs/heads/*:refs/remotes/origin/*'`, then `git branch -r --sort=-committerdate`. If a branch already carries the requested work, such as `feature/0.3.0` for 0.3.0, read its handover, start from it and push to it. If the session was given another branch name, say so and ask before building. Never build something again that a branch already has.
- If the fetch or integration cannot be completed, report the blocker and pause implementation until main is verified or the user explicitly authorizes a different base.
- Read the current handover and plan after syncing. Fetch again before pushing, integrate any new changes, check for conflicts and rerun affected tests.

## Implementation

- Read the relevant sections of [the PRD](docs/PRD.md) and [implementation plan](docs/IMPLEMENTATION_PLAN.md). Follow the requested scope. Treat proposed technologies as open decisions until validated.
- Keep changes small and focused. Update the docs when behavior or scope changes. Describe planned features as planned in the README.
- Protect original files and saved versions. Flag lossy conversions, ambiguous comment placement and merge conflicts explicitly.
- Keep document processing local by default. Never put private documents or their contents in fixtures, logs or diagnostics.
- Ship user-facing changes in English and French together. Preserve keyboard access and keep the writing surface uncluttered.
- Test changed behavior and its failure cases. For shared logic, check desktop and browser outcomes against the same fixtures.
- After syncing, start with [the handover](docs/HANDOVER.md). It says what is built, what is not checked and how to run the checks. Check relative links and Markdown formatting for docs changes. Report what ran and what remains unverified.
