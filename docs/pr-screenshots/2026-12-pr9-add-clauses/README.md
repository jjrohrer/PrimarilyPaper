# PR #9: adding and splitting clauses (before/after)

(ai) BEFORE is `feat/real-editor` (PR #8), AFTER is `feat/add-clauses`, captured 2026-12-03 at 1280 px wide.
Before/after pairs come from `_deployments/screenshots/capture.mjs` (which now also captures `agreement-edit`). The
local sample agreement was restored to its BEFORE text (1.1.10) first, so the pairs differ only by the change. The
two AFTER-only shots come from a throwaway Playwright script on the mockup (nothing saved).

| Image | What it shows |
|---|---|
| agreement-edit before/after | "Add a clause" under the agreement |
| editor-mockup before/after | The help banner mentions Enter / ⌘Enter; "Add a clause" |
| add-typing (AFTER) | Enter at the end of Section 4 opened an empty Section 5, being typed into |
| add-split (AFTER) | Enter after "Notices go to" split Section 5 in two |
