# Roadmap

(ai) Kept up to date as work lands. Planning page: https://claude.ai/artifact/1XnfAQC6hGWejpsaUc4Zti

## Done

| Item | What it gives you |
|---|---|
| Domains | Code split by concept under `src/domains/*`; conventions in `AGENTS.md` |
| Block compiler | Standard legal numbering, references by block id, canonical text, SHA-256 |
| One version store | Every version of everything in `versions`, numbered like 0.1.0 → 0.1.1 |
| Fingerprint | Colour strip and OpenSSH randomart, matching `ssh-keygen` |
| MCP endpoint | Claude Code / Codex list and read agreements and post reviews, with a team token |
| Review comparison page | Reviews from several AIs lined up clause by clause |
| Design language | Reusable UI kit (`resources/js/ui`) shown on `/admin/ui` |
| User management | Sign up, sign in (throttled), sign out, password reset, profile, MCP tokens |
| Teams | Personal team on sign-up, more teams, invites by email, switching; teams own agreements and tokens |
| Admin | `/admin/users` (make admin, disable); admin-only design page |
| On GitHub | [jjrohrer/PrimarilyPaper](https://github.com/jjrohrer/PrimarilyPaper), CI green; PR rules in `AGENTS.md`, gate `_deployments/doTests_deep.sh`, PR script `_deployments/githubPr.sh` |
| Screenshot harness | `_deployments/screenshots/capture.mjs` and `combine.mjs` (Playwright): banners, every page, side-by-side pairs |
| Block editor mockup | `/admin/ui/editor`: in-place editing (TipTap) with reference chips, drag and drop, animated moves, keyboard shortcuts, undo, per-section version history with restore, defined terms, printout view |
| AI suggestion clusters | AIs propose reword / move / delete clusters over MCP (`suggest_changes`, `list_suggestions`, `comment_on_cluster`); people accept or reject one or all, and comment; accepting saves a new version and supersedes competing suggestions; `/agreements/{id}/suggestions` |
| First screens and design playbook | Landing page with a live, `shasum`-checkable fingerprint; product name and wordmark on sign-in and the app bar; `docs/design-playbook.md` |

## In progress

| Item | Status |
|---|---|
| (nothing) | Pick the next item from Next |

## Next

| Item | Why |
|---|---|
| Email verification and sign-up / reset rate limits | Open sign-up needs both |
| Lockfile | Each version records the exact versions and hashes it uses; the agreement hash covers it |
| Browser OAuth for MCP | Replace the copy-paste token |

## Later

| Item | Notes |
|---|---|
| Block editor | TipTap with a restricted schema; the mockup's `resources/js/editor/ClauseEditor.tsx` (in-place editing, reference chips, defined terms) is the start |
| Publishing with collapsed versions (concept, parked) | Authors see every working version of every section; publishing collapses all of them into one version bump per actual net change, so readers and subscribers see "one minor change", not 500 edits. Like Jutly's publish, but collapsing. To design later |
| Defined terms as symbols | Errors and warnings: undefined, unused, lowercase use |
| Modifications to standard terms | Structured patches compiled to amendment language, plus a consolidated view |
| Open standards imported unchanged | Common Paper (CC BY 4.0), pinned by version, drafts offered on upstream updates |
| Promote / Current and subscriptions | Specific version, minor only, minor and modest, always current |
| Insert-section and cover-page suggestions | Extends suggestion clusters |

## Big picture

| Goal |
|---|
| Counterparty review and signing, with a hash-chained activity log |
| Printouts and PDFs anyone can verify (fingerprint, QR codes, open-source verifier) |
| Graduated pricing ($0.50 → $0.10 per active agreement, first 3 free) |
| Hosted SaaS for Laravel and AI SaaS builders |
