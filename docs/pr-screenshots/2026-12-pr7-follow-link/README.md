# PR #7: following a section link moves the selection (before/after)

(ai) Captured 2026-12-03 at 1280 px wide with a throwaway Playwright script (not committed): sign in, press ↓ twice
to select Section 1, click the "Section 3" link in 2.2(b), wait two seconds, screenshot. BEFORE is `main` before this
change, AFTER is this branch.

| Image | What it shows |
|---|---|
| editor-mockup before/after | BEFORE: the selection stays on Section 1 while Section 3 pulses. AFTER: Section 3 is selected (blue bar) under the faint tint |
