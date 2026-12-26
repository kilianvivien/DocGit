# Working on DocGit

- Read the relevant sections of [the PRD](docs/PRD.md) and [implementation plan](docs/IMPLEMENTATION_PLAN.md). Follow the requested scope. Treat proposed technologies as open decisions until validated.
- Keep changes small and focused. Update the docs when behavior or scope changes. Describe planned features as planned in the README.
- Protect original files and saved versions. Flag lossy conversions, ambiguous comment placement and merge conflicts explicitly.
- Keep document processing local by default. Never put private documents or their contents in fixtures, logs or diagnostics.
- Ship user-facing changes in English and French together. Preserve keyboard access and keep the writing surface uncluttered.
- Test changed behavior and its failure cases. For shared logic, check desktop and browser outcomes against the same fixtures.
- Start with [the handover](docs/HANDOVER.md). It says what is built, what is not checked and how to run the checks. Check relative links and Markdown formatting for docs changes. Report what ran and what remains unverified.
