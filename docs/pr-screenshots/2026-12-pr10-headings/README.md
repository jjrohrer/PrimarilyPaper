# PR #10: clause headings (before/after)

(ai) BEFORE is `feat/add-clauses` (PR #9), AFTER is `feat/headings`, captured 2026-12-03 at 1280 px wide.
Before/after pairs come from `_deployments/screenshots/capture.mjs`. The two AFTER-only shots come from a throwaway
Playwright script on the real editor (`/agreements/{id}/edit`), whose changes it then undid.

| Image | What it shows |
|---|---|
| agreement-edit before/after | Unchanged at rest (headings look the same until clicked) |
| editor-mockup before/after | The help banner mentions headings |
| heading-added (AFTER) | "No training" added to Section 2.1 from the bar's "Add heading"; Section 3 retitled "Duration" |
| heading-typing (AFTER) | A new Section 4 with the heading "Notices" being typed, before saving |
