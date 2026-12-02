# PR screenshots

(ai) Before/after images for pull requests that change what people see, one folder per PR:
`docs/pr-screenshots/<YYYY-MM>-pr<number>-<effort>/`, holding one image per screen named
`pr<number>_<effort>_<page-slug>_before-after.jpg` and a `README.md` that lists them and explains how they were made.

- BEFORE on the left with a red (`#dc2626`) banner, AFTER on the right with a green (`#15803d`) banner. Stack them
  only when side by side doesn't fit. Banner text: `BEFORE — <effort> — <YYYY-MM-DD> — <page>`.
- Capture each page in its default (on-arrival) state, with the seeded sample data (`cargo run -- db:seed`).
- BEFORE comes from the base branch, AFTER from the PR branch, with the same pages, data and file names.
- Embed every image in the PR description under a heading naming the screen. The repo is public, so
  `https://github.com/jjrohrer/PrimarilyPaper/blob/<commit>/docs/pr-screenshots/<folder>/<file>?raw=true` renders for
  anyone. Never just link out to another page instead.
- Make them with the harness (the dev server running, `cargo run -- db:seed` data):
  1. On the base branch: `SCREENSHOT_PHASE=BEFORE SCREENSHOT_EFFORT="<effort>" node _deployments/screenshots/capture.mjs [page-slug ...]`
  2. On the PR branch: the same command with `SCREENSHOT_PHASE=AFTER`.
  3. `node _deployments/screenshots/combine.mjs pr<number>_<effort>` writes the side-by-side JPEGs to `storage/screenshots/pairs/`.
  The raw shots stay in `storage/screenshots` (gitignored); copy only the pairs into the PR's folder here.
- Delete a PR's folder if the PR is recreated or its images are replaced.
