# PR #15: inbox and invitation emails (before/after)

(ai) Captured 2026-12-03 at 1280 px wide on https://example-app.test (Herd). BEFORE is `main`, taken with this branch's
changes set aside.

- **agreements / team before/after:** the bell in the top bar (no badge when nothing is unread).
  The team page AFTER is the team Test User is in; "Open its agreements" shows only on a team that isn't current.
- **admin-mail before/after:** the two new emails added to the preview page.
- **inbox / inbox-opened (AFTER):** a throwaway account "Sam Rivera" signed up (confirmed through Herd Mail), made a
  team and invited Test User; Test User's inbox shows the note, and opening it goes to that team's page with the
  badge cleared. Sam and the team were deleted afterwards.

| Image | What it shows |
|---|---|
| agreements before/after | The bell next to your name |
| team before/after | The bell; the team page |
| admin-mail before/after | "Added to a team" and "Invited to a team" emails |
| inbox (AFTER) | One unread note with a green dot, badge "1", Mark all read |
| inbox-opened (AFTER) | Where the note leads: the team, with "Open its agreements"; badge cleared |
