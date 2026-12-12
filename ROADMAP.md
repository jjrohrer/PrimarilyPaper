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
| User management | Sign up, sign in, sign out, password reset, profile, MCP tokens |
| Ask an AI, from the page | AI reviews and Suggestions pages show the connect command and a ready-made request naming the agreement, with Copy |
| Rename and archive agreements | Rename (name and title line, saved as a draft); Archive hides from the list and MCP, nothing deleted; Restore from Archived |
| Start from a template | `/templates`: seven Common Paper standard agreements (CC BY 4.0: Mutual NDA, AI Addendum, Cloud Service, SLA, Pilot, Design Partner, Professional Services) converted to block trees with live cross-references; preview, name, start; or start blank. New accounts see it straight away |
| Settings: view, then Edit | Profile, password, tokens, new team and invite show data first; forms open in a Modal |
| Account menu and team banner | Name opens Profile / Switch team / Sign out; Switch team page; team banner with more than one team; Editor/Printout segmented control |
| Inbox and invitation emails | A bell with unread count and an inbox page; joining a team (added, or by signing up after an invitation) leaves a note; invitations send branded emails (also previewed at `/admin/ui/mail`) |
| MCP browser sign-in | `claude mcp add --transport http principallypaper <app>/api/mcp`, then approve in the browser and pick a team (OAuth 2.1 + PKCE, dynamic registration); hour-long tokens that renew; disconnect on the profile |
| Email verification and rate limits | New accounts confirm their email before using the app (and after changing it); limits on sign-in, sign-up, reset and verification emails, and 120 MCP calls a minute per user; amber "please wait" notes; branded emails previewed at `/admin/ui/mail` |
| Teams | Personal team on sign-up, more teams, invites by email, switching; teams own agreements and tokens |
| Admin | `/admin/users` (make admin, disable); admin-only design page |
| On GitHub | [jjrohrer/PrimarilyPaper](https://github.com/jjrohrer/PrimarilyPaper), CI green; PR rules in `AGENTS.md`, gate `_deployments/doTests_deep.sh`, PR script `_deployments/githubPr.sh` |
| Screenshot harness | `_deployments/screenshots/capture.mjs` and `combine.mjs` (Playwright): banners, every page, side-by-side pairs |
| AI edits with an author | Accepting AI suggestions saves a draft by the person who accepted, with a summary and the AI that proposed it (`proposed_by`); section history shows an AI badge; earlier accepted drafts backfilled |
| Clause headings | Edit, add and remove headings in place; click a heading to edit it; the server refuses blank headings or ones ending in a full stop |
| Adding clauses | Enter adds or splits a clause (Notion-style); new clauses save once they have text; empty ones vanish without a version; "Add clause below", "Add sub-clause", "Add a clause" |
| Real block editor (first slice) | `/agreements/{id}/edit`: the mockup's editor saving every change as a draft (author and summary recorded); per-section history and restore from the version store; refuses stale saves; undo/redo |
| Publishing with collapsed versions | `/agreements/{id}/versions`: drafts collapse into one published version (1.0, 1.1, 2.0) described by its net change per section; no-net-change drafts publish nothing |
| Block editor mockup | `/admin/ui/editor`: in-place editing (TipTap) with reference links, drag and drop, animated moves, keyboard shortcuts, undo, per-section version history with restore, defined terms, printout view |
| AI suggestion clusters | AIs propose reword / move / delete clusters over MCP (`suggest_changes`, `list_suggestions`, `comment_on_cluster`); people accept or reject one or all, and comment; accepting saves a new version and supersedes competing suggestions; `/agreements/{id}/suggestions` |
| Cover Page fields | Common Paper templates start with their Cover Page fields (parties, dates, Governing Law…); fill them in per agreement; they print as "Name: value" |
| UX pass | Copy buttons wherever something is meant to be pasted; pointer cursor on everything clickable; notices float and fade instead of pushing the page; team shown as a chip in the top bar; previews open in a slide-over (✕, Close, Esc) and flash what you came from |
| Inbox: unread and archive | Mark an item unread; archive and restore; Inbox / Archived views |
| Standard terms locked, deals made with Changes | Template agreements show three parts: Cover Page, Standard Terms (locked, read in a slide-over) and Changes (replaces / adds to / removes a section, by id). The server refuses any save, restore or AI suggestion that alters the standard; AIs propose `add_change` instead. Changes print after a precedence line |
| References in Changes, and reading with Changes | A Change's text can refer to sections (`{{4.4}}` when adding; click to edit and `{{` / `@` picks from a list); the terms slide-over reads "With our Changes" (replaced and removed sections struck, each Change in place) or "As published" |
| Signatures (first slice) | `/agreements/{id}/signatures`: send the newest **published** version (pinned by id and SHA-256) to signers suggested from the Cover Page's parties; each gets an emailed link (no account), reads the exact text with its fingerprint, types their name and consents; IP and browser recorded; decline with a reason; withdraw; notes in the sender's inbox; when everyone has signed, everyone is emailed the signed text as a `.txt` whose `shasum -a 256` matches |
| Signing inside the app | A signer with an account (matched by their verified email) gets an inbox note and a "Waiting for your signature" card, and signs at `/signatures/{id}` with the same page and record as the emailed link; "Sign now" on the Signatures page; agreement list shows Out for signature / ✓ Signed / Declined |
| Signature block and signature record | Signed copy page (`/agreements/{id}/signatures/{request}`): the exact text, then a signature block (party, typed signature on a line, name, when), outside the hashed text; downloads of the signed text (`shasum` = the hash) and a plain-text signature record (who, for whom, when, email, IP); both attached to the completion email and downloadable from a signer's page |
| Check a PDF on the verify page | A "Check a PDF" drop zone on `/verify` and `/verify/{hash}` does what `check_pdf.py` does, in the browser (nothing uploaded): it finds the text attached inside the PDF, hashes it, and says whether it matches the fingerprint written into the PDF and, on a fingerprint's page, whether it's word for word that version. A changed copy says so; a PDF printed from a browser is told it has no attached text. New `FileDrop` component in the UI kit and on `/admin/ui` |
| Seal chain and signed fingerprint | Each signer has a key (`sha256` of their email) and a seal: `sha256(previous, key, time)` in the order people signed, starting from the text fingerprint. The last seal is the signed fingerprint: this text, signed by these people, in this order. The PDF prints each seal under its signature and the chain on About this copy, with the `printf … \| shasum -a 256` step to redo it; the verify page lists the signed fingerprint; `check_pdf.py` and the browser check redo the chain from the attached signature record. Not a cryptographic signature: the verify page is what makes it authoritative |
| Signed copies: agreement, signature page, About this copy | The PDF's agreement pages are just the agreement; every footer has title, version and page, and the full text fingerprint on its own line. A signed copy adds a standalone signature page (it names only the agreement and version) and every copy ends with "About this copy": what was signed (text fingerprint, colours and glyph), who signed it (signers as a list, the signature record and its record fingerprint) and how to check both. The signature record is attached beside the text and stated as `record-sha256:`; `check_pdf.py` and the verify page's PDF check recognise both files and confirm the record names the text |
| PDFs made on the server, and a checker | "Download PDF" on every printout (published version, signed copy for the team, a signer's link and their page in the app): the text, fingerprint chips, QR code, signatures and checking steps, with the hash and page number on every page, set in the site's own fonts (Instrument Sans, Instrument Serif italic for typed signatures; OFL, bundled in `resources/fonts`). The exact `.txt` is attached inside the PDF and the fingerprint is in its metadata (`sha256:…`, `verify:…`). `check_pdf.py` (public at `/verify/check_pdf.py`, standard-library Python, MIT) takes the attachment out, hashes it and says whether it matches; it catches a one-letter change |
| Waiting for your review | The Agreements list shows "Waiting for your review" (title, version, who asked) above your agreements, from any team, with "Read and respond" opening the review in the app; it disappears once you answer or the request is withdrawn |
| In-app notes for people with accounts | Someone asked to review who has an account (by verified email) gets "Please review …" in their inbox and reviews at `/review-requests/{id}`, without the emailed link; decision updates and withdrawals reach them there too. Signing or declining marks that person's "Please sign" note read, and answering marks "Please review" read. When everyone has signed, each signer with an account gets "Everyone signed …" leading to their signed copy |
| Review reminders and withdrawal | Beside each review invitation: "Send a reminder" (once a day at most, only until they answer) and "Withdraw" (with an optional note; asks first). Anyone who hasn't answered 3 days after their last email is reminded automatically (hourly scheduler, 2 reminders at most). A reminder carries a fresh link; after withdrawal their link shows only that it was withdrawn, they're emailed, and answers, reminders and updates are refused. Proposals already sent stay on Suggestions |
| Signed copies print too | Once everyone has signed, "Printout and PDF" on the signed copy (team), the signer's link and their page in the app prints the text, the signature block (outside the hashed text), the signing-log record and its hash, with the same QR code and checking steps |
| Printouts and PDFs anyone can verify | "Printout and PDF" on each published version: the text with its fingerprint, a QR code to the public `/verify/{hash}` page, how to check it, and a footer with the hash on every printed page (Print → Save as PDF). "Download the text" gives the exact `.txt` that `shasum -a 256` turns into the hash. `/verify` names the published version a hash belongs to and whether it was signed (never its text), and checks a dropped or pasted copy in the browser |
| Telling the other side what you decided | Each invitation lists your decision on each of their proposals; "Send them an update" emails what was accepted, not accepted and still open, with a note and a fresh link (the old one stops working). If a newer version is published, the link moves to it for a fresh review. Their page shows your decisions too |
| Counterparty review | `/agreements/{id}/review-invitations`: invite the other side (emailed link, no account) to read the published version and propose changes with reasons, or say it's ready to sign. On standard terms they propose Changes (replace, add to, remove). Proposals land on Suggestions as their own cluster to accept or reject; the sender gets an inbox note; the invitations list shows opened / answered / ready to sign |
| Defined terms over MCP | `get_agreement` returns `defined_terms` and `term_issues`; `suggest_changes` takes `rename_term`, which people accept or reject on the Suggestions page ("Renames … in N places" with the definition's diff) |
| Rename a defined term everywhere | "Defined here" lists each term with its uses; Rename rewrites the definition, headings and every use (plurals and possessives kept, lowercase words left) as one draft. Refused if the new name is taken, and on locked standard terms |
| Defined-term checks | Under the editor, refreshed on every save: terms defined but never used, multi-word terms in lowercase, and Title Case phrases used but never defined (names of laws, places and credits left out). Click to go to the section. On standard terms only the Cover Page and Changes are checked |
| Live numbering from the server | The editor shows the server compiler's numbers (the ones hashed and signed) for every saved draft; its own guess fills in only while a change is on its way |
| Roll back from the Versions page | "Roll back to 1.0" on each published version saves its text as a new draft (nothing lost; publish to make it official); "Current text" marks the version the agreement reads as |
| Older template agreements locked | Agreements started from a template before the lock are locked too (a migration), as long as their standard terms are untouched; any edited before the lock are logged and left editable |
| Brand name | PrincipallyPaper everywhere people see it (JJ, 2026-12-12): `APP_NAME` drives the wordmark, page titles and email sender. Only the repository and the preview host keep the old name PrimarilyPaper |
| Signing log | Each completed request's signature record is kept exactly as sent, numbered per agreement, and names the previous record's SHA-256; its own SHA-256 is in the completion email. The Signatures page checks the chain ("✓ Every record checks out") and marks where it breaks |
| Signing reminders | "Send a reminder" beside each unsigned signer, once a day at most; anyone unsigned 3 days after their last email is reminded automatically (hourly scheduler, up to 3 reminders). A reminder carries a fresh link that replaces the old one, since only link hashes are stored |
| Explainers | Five pictures of "standard terms + Cover Page + Changes" in one carousel (remembers the last one, folds away) on templates, an empty agreement list and the agreement page; also `/admin/ui/explainers` |
| First screens and design playbook | Landing page with a live, `shasum`-checkable fingerprint; product name and wordmark on sign-in and the app bar; `docs/design-playbook.md` |

## In progress

| Item | Status |
|---|---|
| (nothing) | Pick the next item from Next |

## Next

| Item | Why |
|---|---|
| Simplify the GitHub rules for a solo developer | Approvals and stale approvals cost clicks on every merge |

## Later

| Item | Notes |
|---|---|
| Lockfile (after open standards) | Each published version records the exact versions and hashes of the standards it uses; nothing to lock until standards are imported |
| Open standards imported unchanged | Common Paper (CC BY 4.0), pinned by version, drafts offered on upstream updates |
| Promote / Current and subscriptions | Specific version, minor only, minor and modest, always current |
| Insert-section and cover-page suggestions | Extends suggestion clusters |

## Big picture

| Goal |
|---|
| Counterparty review and signing, with a hash-chained activity log |
| Printouts and PDFs anyone can verify: next, a PDF made on the server with the fingerprint embedded, and a standalone open-source checker |
| Graduated pricing ($0.50 → $0.10 per active agreement, first 3 free) |
| Hosted SaaS for Laravel and AI SaaS builders |
