# PR #8: the real block editor (before/after)

(ai) BEFORE is `feat/mockup-follow-link` (PR #7), AFTER is `feat/real-editor`, captured 2026-12-03 at 1280 px wide.
Before/after pairs come from `_deployments/screenshots/capture.mjs`. The three AFTER-only shots come from a
throwaway Playwright script (not committed) that edited the sample agreement in the local database: one edit, a move
and an undo, opening a section's history, restoring its oldest version, and a second browser saving first.

| Image | What it shows |
|---|---|
| agreements before/after | New "Edit" link on each agreement |
| versions before/after | "Edit the agreement" link in the intro |
| editor-mockup before/after | Unchanged: the mockup is now the same component as the real editor |
| saved (AFTER) | `/agreements/{id}/edit` after an edit: "Saved · draft 1.1.1" top right |
| history (AFTER) | Section 3's history from the version store: who, when, summary, word diffs, published versions, Restore |
| refused (AFTER) | Another browser saved first: "Not saved: the agreement changed elsewhere. Showing the latest" |
