# PR #14: MCP browser sign-in (before/after)

(ai) Captured 2026-12-03 at 1280 px wide on https://example-app.test (Herd).

- **profile before/after:** BEFORE is `main` (taken with this branch's changes set aside); AFTER shows the new
  "AI access (MCP)" section and the connection made by the end-to-end check ("Claude Code", Browser sign-in).
- **approve (AFTER):** the approval page as a client opened it during the end-to-end check (a script playing
  Claude Code: 401 → metadata → registration → this page → Approve → code → tokens → `list_agreements`).

| Image | What it shows |
|---|---|
| profile before/after | One command to connect; tokens by hand underneath; a "How" column; Disconnect; readable dates |
| approve (AFTER) | "Connect Claude Code": what it can and can't do, which team, Approve / Deny, where the browser goes next |
