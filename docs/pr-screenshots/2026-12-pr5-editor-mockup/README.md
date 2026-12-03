# PR #5: block editor mockup (before/after)

(ai) BEFORE is `main`, AFTER is `feat/editor-mockup`, captured 2026-12-02 at 1280 px wide. The admin-ui pair and the
editor shot come from `_deployments/screenshots/capture.mjs`. The menu, picker and printout shots come from a
throwaway Playwright script (not committed) that signed in, opened Section 3's menu, moved it up, edited the Term clause,
typed `@`, picked Section 1.1, opened the "AI Output" definition and switched to the printout view. Those shots have no
banner because they show steps in an interaction, not the page as it arrives.

| Image | What it shows |
|---|---|
| admin-ui before/after | New link to the mockup in the intro |
| editor (AFTER only) | The new page on arrival |
| menu (AFTER only) | The block handle's menu |
| picker (AFTER only) | The section picker after typing `@` |
| printout (AFTER only) | The printout view after the moves and edit |

## Second round (2026-12-03), after JJ's feedback

BEFORE is the first commit of this PR, AFTER is the latest. Captured with throwaway Playwright scripts (not committed).
The menu, picker and printout shots above predate the softer term style.

| Image | What it shows |
|---|---|
| term-expanded before/after | Purpose opened: term style, "defined in" link, 1.2 highlighted |
| held-reading (AFTER) | 1.2 keeps a soft highlight while the definition is read |
| link-followed (AFTER) | After clicking "Section 1.2": scrolled to the middle of the screen, pulsed, then held |
| held-after-move (AFTER) | Term moved up; it pulses where it landed and stays softly highlighted |
| escape-armed (AFTER) | Editing with changes after one Esc: Cancel flashing, the hint, and the word delta on the right |
| locked-while-editing (AFTER) | Editing Section 4: no handles anywhere, "Finish editing Section 4 first" after clicking 2.1, Reset disabled |
