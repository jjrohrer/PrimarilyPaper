# Future product direction (parked)

Ideas from a product discussion with JJ on 2026-12-24. **Nothing here is approved to build.** It records where the
product could go so we can come back to it. Today's need (upload an old contract into an engagement and start a new
version) is being built now and is not covered here.

## Offerings under consideration

Two ways of cutting it; JJ hasn't chosen.

**By scope (JJ's first cut)**

1. **Core: single agreements.** Draft on standard terms or freeform, negotiate, sign, verify. Going from one
   agreement to the next is manual ("start from this agreement").
2. **Small business: engagements with many clients.** Each client, employee or contractor is an engagement holding
   its projects and history; master agreement → work orders → change orders; a dashboard across clients.
3. **Estate.** Wills, trusts and powers of attorney with their lineage, the final package, roles and findings.

**By audience (later idea)**

| Offering | Who | What |
|---|---|---|
| Personal | Individuals | Their own agreements over a lifetime (employment, NDAs, leases, wills, POAs), estate planning, handoff to an executor |
| Business | Indie builders → small businesses | The core, growing into engagements, work orders and change orders |
| Estate settlement | Executors and their professionals | Someone else's papers: lineage, findings, the final package |

Open: tiers of one product or separately named apps; names; pricing (subscription for business, per estate for
families, per seat for professionals).

## The model

- **Engagement** (or "matter"): per client, employee, contractor, estate. Optional at the start: a project without
  one gets a default that's named after the other party once known.
- **Project:** one negotiation that ends in one signing (may hold a bundle signed together, e.g. CSA + DPA + SLA).
- **Documents:** uploaded originals (kept byte for byte, fingerprinted on upload, labeled "Original, uploaded"),
  conversions ("Converted from original", flagged until checked side by side), drafts, signed versions.
- **Links between documents:** governed by (work order → master), amends (change order → work order; codicil → will),
  supersedes (renewal → old master; 2019 will → 2015 will), revokes (POA revocation), refers to (letters → documents).

## Work orders and change orders

- A work order is governed by a master agreement and holds only scope, fees and dates.
- A change order amends one signed paper; the original is never edited. "As amended" reading view, like today's
  "With our Changes" view of the Standard Terms.
- Numbering kept by the app (Work Order 1, 2; Change Order 1, 2 under each), never reused.
- A signed change order records the fingerprint of the exact paper it amends, so the chain is verifiable.
- Precedence text filled in from the links.

## Estates

- **Lineage** per kind of document (will, trust, financial POA, healthcare directive); superseded and revoked papers
  stay visible, greyed, with what replaced them.
- **Final package:** only what's in force with its amendments; export one PDF with an index (date, fingerprint, scan
  or original).
- **Where the paper original is** (e.g. safe deposit box). Courts usually want a will's wet-ink original.
- **Letters from counsel:** correspondence, not instruments. They link to the documents they discuss and yield
  **next steps** (a checklist with status, owner, due date, each linked to the sentence it came from).
- **People and roles** (grantor, trustee, successor trustee, beneficiary, spouse, executor, agent), each cited to the
  clause that creates it, with conditions ("if surviving") and history through the lineage.
- **Findings:** a question and an outcome ("may the trustee open an account?") with the clauses that grant it, the
  clauses that limit it, the triggering evidence and counsel's review. Citations pin clause fingerprints and flag the
  finding if a cited clause is later superseded. People write findings; the app keeps the trail honest and never
  decides legal effect.
- Export a finding as a one-page summary that **supports** (doesn't replace) a certification of trust.
- Sharing by role: read-only for family, co-trustee, bank, lawyer, planner.

JJ worked through an estate recently with a real bank, lawyer and financial planner: first-hand discovery, not urgent.
Worth capturing what each asked for, how they checked documents, and what got sent back.

## Recommendations so far (not decisions)

- Build like a suite, sell like one product: shared platform pieces (imported originals, links, citations,
  fingerprints, Verify, MCP), one home page aimed at indie builders until it clearly works.
- Engagements and import serve the current audience and make later offerings cheap.
- Validate estate and personal before building: a few talks with estate attorneys, professional fiduciaries and
  financial planners. A planner or attorney offering the vault to clients may be a better channel than consumers.
- Keep estates off the home page for now.
