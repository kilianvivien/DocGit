# 0001. Interface direction

**Status:** decided by the owner, 25 December 2026. Answers D1 in the [PRD](../PRD.md#13-decisions-needed-from-the-owner).
**Mockup:** [final proposal](../mockups/final.html). The [four studies](../mockups/index.html) it comes from stay in the repository for reference.

## Decision

1. **Build on Folio.** A document window with a sidebar of projects, branches and sources.
2. **Hiding the sidebar gives the writing screen of Lens:** only the page, with a few floating controls. It is the same window in another state, not a separate mode.
3. **Folio’s columns are the reference** for the column view.
4. **Flow is dropped. Tracks is the railway map** that the studies used for history: one line per branch, commits as stations, merges as interchanges. It is a main view.
5. **The lens stays, with a calmer interface.**
6. **DocGit is not only for negotiations.** It also serves complex documents that bring together several proposals. The interface must work for both.

## How the mockup applies it

These are design choices made to carry out the decision. They are proposals, open to correction.

| Choice | Reason |
|---|---|
| The lens is a tool on the writing page, not a fifth view | One less item in the view switcher. It is used for a moment, then closed |
| The lens covers a whole article at a time and has no colored glow or moving glass | The earlier lens cut lines in half and drew the eye to its own edge |
| Tracks replaces the separate history list | Both would show the same commits |
| Details of the selected station sit under the map: its buttons, its facts and the words that changed | The map keeps the full width |
| A dotted line shows the version a received file started from. It leaves from that exact station, even an old one | A file based on an outdated text is visible at once |
| A received text that nobody has taken in yet is marked on the map | Importing and taking in are separate acts |
| With Flow gone, the lens is the visual way to compare texts | Tracks shows how versions relate, not how their words differ |
| In columns, a point is settled inside its row | The floating bar in Folio covered the text being compared |
| Each source has a letter as well as a color | Shapes run out after three or four sources, and color alone is not accessible |
| Several additions at the same place can all be kept, in a chosen order | In an assembled document, contributions often complete each other. In a negotiation they usually compete |

## Not carried forward

Flow (A), the timeline of the whole text and the word-under-word reading (C), its permanent dark editing suite, and the number line (D). The number line can come back as an addition if people ask how far apart two figures are.

## Still to test

The mockup shows five sources on a short text. A 100-page text with 200 open points, a narrow window and 200% zoom are tested in [phase 00](../archive/PLAN_TO_0.2.md#phase-00-prove-the-remaining-risks). A failure there can reopen points 3 and 4.

## Correction

The first version of this record took “tracks” to mean the text timeline of study C. The owner corrected this on 25 December 2026: they meant the railway map. The mockup, the PRD and the plan now follow that.
