# Roadmap

(ai) Kept up to date as work lands. Planning page: https://claude.ai/artifact/1XnfAQC6hGWejpsaUc4Zti

## Done

- [x] **Domains** (`src/domains/*`, conventions in `AGENTS.md`).
- [x] **Block compiler**: standard legal numbering, references by block id, canonical text, SHA-256.
- [x] **One version store** (`versions`), numbers like 0.1.0 → 0.1.1.
- [x] **Fingerprint**: colour strip and OpenSSH randomart, verified against `ssh-keygen`.
- [x] **MCP endpoint** with a bearer token (`laravel mcp:token <email>`): list, read, read a section, post a review.
- [x] **Review comparison page**: reviews from several AIs lined up clause by clause.
- [x] **Design language page** (`/admin/ui`) and reusable UI kit (`resources/js/ui`).
- [x] **User management**: sign up (open), sign in with throttling, sign out, password reset (mail goes to the log in development), profile (name, email, password), MCP tokens created and revoked on the profile page.
- [x] **Teams**: personal team on sign-up, more teams, invite by email (joins now or on sign-up), switch team, remove members. Agreements and MCP tokens belong to a team.
- [x] **Admin**: `/admin/users` (make admin, disable); `/admin/ui` is admin-only. Every web page now needs a signed-in team member.

## In progress (paused for user management)

- [ ] **Suggestion clusters from AIs**: one AI pass becomes a cluster (summary plus reword, move or delete suggestions anchored to block ids). People accept or reject one suggestion or the whole cluster, and comment on a cluster; AIs read and answer comments over MCP. Accepting makes the next draft version and supersedes competing suggestions.
  - Done: edit engine (`documents::edits`: apply, `{{2.1}}` references), word diff (`documents::diff`), domain types and models in `src/domains/suggestions` (not wired in yet; its migration is parked as `parked_migration.rs`).
  - To do: ops (propose, accept, reject, comment), MCP tools (`suggest_changes`, `list_suggestions`, `comment_on_cluster`), review page, tests. Must now be team-scoped.

## Next

- [ ] Put the project under git.
- [ ] Lightweight UI mockups of the block editor (drag handle and menu, `@`/`{{` references, defined-term chips, consolidated view).
- [ ] Email verification, and rate limits on sign-up and password reset.
- [ ] Lockfile: each version records the exact versions and hashes it depends on; the agreement hash covers the lockfile.
- [ ] Browser-based OAuth login for MCP, replacing the copy-paste token.

## Later

- [ ] Block editor (TipTap, restricted schema).
- [ ] Defined terms as symbols, with compiler errors and warnings (undefined, unused, lowercase use).
- [ ] Modifications to standard terms as structured patches, compiled to amendment language, with a consolidated view.
- [ ] Open standards imported unchanged (Common Paper CC BY 4.0), pinned by version, with offered drafts on upstream updates.
- [ ] Promote / Current, subscriptions (Specific version, Minor only, Minor and modest, Always current).
- [ ] Counterparty review and signing; hash-bound acceptance; hash-chained activity log.
- [ ] Printout and PDF with fingerprint and QR codes; open-source verifier.
- [ ] Pricing: graduated per active agreement ($0.50 → $0.10), first 3 active free.
- [ ] Insert-new-section suggestions; suggestions to the cover page.
