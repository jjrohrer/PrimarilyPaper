# Accessibility audit

- **Audited:** 2026-12-09, Laravel Cloud preview, branch `preview1` at `f6e7de8` (after the design migration).
- **Standard:** WCAG 2.2 AA. Items marked *advisory* go beyond AA and are suggestions only.
- **By:** the accessibility audit session (Claude), for the building session. Reply by ID (A11Y-n).
- **Out of scope, as agreed:** dark mode, placeholder legal text, explainer illustrations, email delivery.

## How it was tested

- **Accounts:** two disposable accounts (A and B) were registered on the preview. With them I drove the whole flow end to end:
  - template → editor → publish;
  - A requests a review; B proposes a change; A sees it under Suggestions;
  - A sends for signature; B signs;
  - inbox, teams, profile, verify and printouts on both sides.
- **Automated scan:** axe-core 4 with the `wcag2a/2aa/21a/21aa/22aa` and best-practice rules. It covered 36 pages across signed-out, A and B, and recorded every Tab stop.
- **Keyboard only:**
  - Tab order and focus visibility on every page.
  - Then by hand: menus, dialogs, slide-over, explainer, Add change, Propose a change, form errors and signing.
- **Reflow and zoom:** 320 CSS px wide, which is what 400% zoom of a 1280px window gives, so it covers 200% too.
- **Colour:**
  - The token contrast ratios were computed directly.
  - Pages were re-rendered with simulated deuteranopia and full colour blindness (achromatopsia).
- **Screen reader:**
  - I read the Chromium accessibility tree (names, roles, states) on every page.
  - **VoiceOver itself was not run.** It needs "Allow VoiceOver to be controlled with AppleScript" (VoiceOver Utility → General) and macOS automation permission. I did not change system settings. JJ can turn that on if a real VoiceOver pass is wanted.

Severity:
- **High:** blocks or seriously misleads a keyboard, screen-reader or low-vision user on a main flow.
- **Medium:** an AA failure with a workaround.
- **Low:** a minor AA failure or best practice.

## Summary

| ID | Severity | WCAG | Finding | Re-check (0af57fb) |
|---|---|---|---|---|
| A11Y-1 | High | 2.4.2 | Every page has the same title, "PrincipallyPaper" | ✅ Fixed |
| A11Y-2 | High | 2.4.3 | Focus drops to the page body after many in-page actions | ✅ Fixed |
| A11Y-3 | High | 1.4.3 | `ink-faint` (2.3:1) is used for text, including "Propose a change" | ✅ Fixed |
| A11Y-4 | Medium | 1.4.3 | `ink-3` is 4.48:1 on `surface-muted` and 4.06:1 on the segmented-control track | ✅ Fixed |
| A11Y-5 | Medium | 1.4.11 | Form-control borders (`line`) are 1.42:1 against the page | ✅ Fixed |
| A11Y-6 | Medium | 2.4.7 | Missing or near-invisible focus on FileDrop and on the Change text box | ✅ Fixed |
| A11Y-7 | Medium | 1.3.1, 2.5.3 | Field hints and errors sit inside `<label>`, so they become part of the field's name | ✅ Fixed |
| A11Y-8 | Medium | 1.3.1, 2.4.1 | No `<main>` landmark or skip link; the page title sits in a "banner" | ✅ Fixed |
| A11Y-9 | Medium | 1.4.10 | Pages scroll sideways at 320px (app bar, long hashes, team table) | ✅ Fixed (with A11Y-23, 92c770c) |
| A11Y-10 | Medium | 1.3.1 | Agreement sections are paragraphs, not headings; some heading levels are wrong | ✅ Fixed |
| A11Y-11 | Medium | 4.1.2, 2.1.1 | The account menu says "menu" but doesn't behave like one; Esc loses focus | ✅ Fixed |
| A11Y-12 | Medium | 2.2.1, 4.1.3 | Toasts vanish after 4–8s and may not be announced | ✅ Fixed |
| A11Y-13 | Medium | 3.3.1, 4.1.3 | After a server-side form error, focus stays on the body and nothing is announced | ✅ Fixed |
| A11Y-14 | Medium | 1.4.1 | Added words in a diff are marked by colour only | ✅ Fixed |
| A11Y-15 | Medium | 4.1.2 | Modal dialogs have no accessible name | ✅ Fixed |
| A11Y-16 | Low | 2.4.6 | Many identical button names ("Propose a change" ×21, "Use this template" ×8, …) | ✅ Fixed |
| A11Y-17 | Low | 4.1.2 | The editable Change text box: `aria-label` on a role-less div, with a button nested inside | ✅ Fixed |
| A11Y-18 | Low | 4.1.2 | Inbox items are buttons that navigate | ✅ Fixed |
| A11Y-19 | Low | 1.3.1 | Empty table header cells (action columns) | ✅ Fixed |
| A11Y-20 | Low | 2.1.1 | The scrollable `<pre>` on Profile can't be reached by keyboard | ✅ Fixed |
| A11Y-21 | Low | 2.5.8 | Small ✕ targets (modal close, toast dismiss, remove buttons) | ✅ Fixed |
| A11Y-22 | Low (advisory) | 3.2.5 (AAA) | External links open a new tab without saying so | ✅ Fixed |
| A11Y-23 | Medium | 1.4.10 | New at re-check: three things still scroll sideways at 320px | ✅ Fixed (92c770c) |
| A11Y-24 | Low | 1.3.1 | New at re-check: printout pages jump from h1 to h3; their back/download links sit outside `<main>` | ✅ Fixed (92c770c) |
| A11Y-25 | Low | best practice | New at re-check: several copy boxes on one page share the region name "Text to copy" | ✅ Fixed (92c770c) |
| A11Y-26 | Medium | 2.4.11 Focus Not Obscured | New after the redesign: the signer page's fixed "Read 0% / Go to signing" bar fully hides keyboard focus on the consent checkbox (1280px) and "Decline to sign" (320px) | ✅ Fixed (3ec31eb) |
| A11Y-27 | Low | 2.5.8 Target Size (Minimum) | Found at the A11Y-26 re-check: on the signed-out home page at phone width, the footer links wrap into rows only 4px apart, so their targets are under 24px apart | ✅ Fixed (78b3aa8) |
| A11Y-28 | Medium | 2.4.3 Focus Order, 3.2.1 On Focus | VoiceOver pass: about 0.5s after you leave a change's text editor, focus jumps back to its "Edit the text of Change N" button, even if you clicked or tabbed into another field | ✅ Fixed (880f1e5) |
| A11Y-29 | Medium | 2.4.3 Focus Order, 4.1.3 Status Messages | VoiceOver pass: in the inbox, Archive and "Move to inbox" drop focus to the top of the page and announce nothing | ✅ Fixed (ed5a601) |
| A11Y-30 | Low | best practice | VoiceOver pass: opening "Read the terms" focuses a 7,500-character container, so VoiceOver reads the whole agreement at once | ✅ Fixed (880f1e5) |
| A11Y-31 | Low | best practice | VoiceOver pass: some spoken text runs together or reads a symbol: "Change 1 · replacesThis MNDA…" and "More ▾" | ✅ Fixed (880f1e5) |
| A11Y-32 | High | 1.4.10 Reflow | Inbox rows break at phone widths (320–375px) and at 400% zoom: the title wraps one word per line, and the date overlaps the title and "Mark unread" | ✅ Fixed (2caaee6) |
| A11Y-33 | Medium | 1.4.10 Reflow, UI bug | The agreements table's More menu is clipped by the table's `overflow-x-auto`: only 2 of its 4 items show | ✅ Fixed (e250817) |
| A11Y-34 | Medium | 1.4.10 Reflow, UI bug | The fingerprint badge's details panel runs off the left edge of the screen: signer page at every width, printout on phones, suggestions page at 400% | ✅ Fixed (2caaee6) |
| A11Y-35 | Low | UI bug | Copy boxes: long text runs underneath the "Copy" button at widths up to 768px and at 200% zoom or text size (AI reviews, Profile) | ✅ Fixed (2caaee6) |
| A11Y-36 | Medium | 2.4.3 Focus Order | Buttons that swap in an inline form drop focus to `body`: "Change email" and its Cancel; "Decline to sign" and its Back | ✅ Fixed (2caaee6) |
| A11Y-37 | Medium | 4.1.3 Status Messages | Verify: the result of checking a PDF ("Verified with warnings…", "Not found", "…can't be checked") is not announced, and focus stays on the file picker | ✅ Fixed (5afbfe9); see A11Y-44 |
| A11Y-38 | Medium | 1.3.1, 1.3.2, 2.4.2 (PDF) | The PDFs are untagged (no structure tree, no headings), don't show their title, and their extracted text has broken spacing ("Acme A11y,Inc.", "Globex T estingLLC") | ✅ Fixed (50e4055) |
| A11Y-39 | Low | 2.4.1, 2.4.5, best practice | The 404 and 403 pages are bare "404 Not Found" text: no heading, no header and no link back | ✅ Fixed (5afbfe9) |
| A11Y-40 | Medium | 2.2.1 Timing Adjustable | Sessions end after 120 minutes idle with no warning. The next save sends you to the login page, loses what you typed and says nothing about why | ✅ Fixed (0710395); see A11Y-45 |
| A11Y-41 | Low | best practice (2.1.1 effort) | Review page: one "Propose a change to …" button per clause (129 on a Cloud Service Agreement, 21 on an NDA), so a keyboard user presses Tab 173 times to reach "Your answer", with no shortcut to it | ✅ Fixed (e250817) |
| A11Y-42 | Low | best practice | VoiceOver reads every clause heading in pieces: "heading level 4 1.3 level 3 level 3 User Accounts level 3 . level 3 4 items" | ✅ Fixed (e250817) |
| A11Y-43 | Medium | 2.4.3 Focus Order, 2.1.1 Keyboard | Fingerprint badge: Tab from the badge moves to "Verify a copy" inside its panel, the panel closes on blur, and focus drops to `body`. The link can't be reached by keyboard. Every page with a badge | ✅ Fixed (e250817) |
| A11Y-44 | Medium | UI bug, 4.1.3 Status Messages | Verify: while its checks run, the result shows, and is announced, as "Not found" and then "Verified with warnings" before the real verdict, "Verified". On a slow connection a screen reader speaks all three | ✅ Fixed (af81b1b) |
| A11Y-45 | Medium | 2.4.3 Focus Order | Session warning: "Stay signed in" or Escape closes the dialog and drops focus to `body`, not back to the field you were typing in. Also "about 1 minutes" | ✅ Fixed (af81b1b) |
| A11Y-46 | Medium | 4.1.3 Status Messages | Editor: after 60facfa, "Not saved: you're offline…" and the later "Saved · Visible to your team…" once back online are not spoken. The save-status live region is swapped for a new element when the state changes | ✅ Fixed (a75f0f9) |
| A11Y-47 | Low | best practice (3.3.4 spirit) | Review page, "Tell them you won't proceed?" dialog: VoiceOver hears the title and the reason box, but not the warning that the review closes and unsent proposals are dropped | ✅ Fixed (cff94eb) |
| A11Y-48 | Medium | 4.1.3 Status Messages, 2.1.2 condition | Editor, Tab to indent (ED-7): after an indent or outdent the clause reopens with the caret at the end. VoiceOver re-reads it and never speaks "Indented…" or "Outdented…", and a second Tab or a Shift+Tab then leaves the clause instead of indenting or outdenting | ✅ Fixed (9d4fa5f) |
| A11Y-49 | Medium | 2.4.3 Focus Order | Editor: closing a clause (Esc with no changes, or ⌘Enter) leaves focus on `body`. VoiceOver says only the page title, and the user's place is lost | ✅ Fixed (9d4fa5f) |
| A11Y-50 | Low | 2.4.6 Headings and Labels | Editor: each section's version-history button is named "history", so a list of them is all "history" | ✅ Fixed (9d4fa5f) |
| A11Y-51 | Medium | 2.4.3 Focus Order, 4.1.3 Status Messages | Signer page: after Sign (or Decline), focus drops to `body` and "You signed as …" isn't announced | ✅ Fixed (7a22f31) |
| A11Y-52 | Medium | 1.4.10 Reflow | Home page: the h1 word "Human-understandable." is 331px wide, so the page scrolls sideways at 320px | ✅ Fixed (35cd77e) |
| A11Y-53 | Low | 2.4.2, 1.3.1 | `/admin/ui`: the AuthCard sample sets the tab title to "Sign in" and adds a second `<main>` | ✅ Fixed (7a22f31) |
| A11Y-54 | Low | best practice | `/admin/users` at phone width: Access and the row buttons start off screen with no cue; emails cut mid-word | ✅ Fixed (7a22f31) |

---

## Findings

### A11Y-1: Every page has the same title (High, 2.4.2 Page Titled)

**Where:** all 36 pages scanned (`/agreements`, the editor, review, signing, inbox, …). `document.title` is always "PrincipallyPaper".

**Who it affects:**
- Screen-reader users hear the title when a page loads, and on an Inertia visit the title change is the main clue that the page changed. Right now every page sounds the same.
- Everyone who has several tabs open sees the same name on each tab.

**Suggested fix:** set `<Head title=…>` in `Page` (and `AuthCard`/the public layout) from the `title` prop already passed, e.g. `Globex – NDA · Signatures – PrincipallyPaper`. The `eyebrow` gives the sub-page name. Also set the Inertia `title` callback in `app.tsx` so the suffix is added in one place.

### A11Y-2: Focus drops to the page body after in-page actions (High, 2.4.3 Focus Order)

When the control you activated disappears or the content changes, focus falls back to `<body>`. A keyboard user then has to Tab from the top of the page. A screen-reader user isn't told what changed.

| Where | Action | Focus after | Should go to |
|---|---|---|---|
| Review page (`/review-requests/…`) | **Propose a change** | body | the "New value for …" field that opens |
| Review page | **Add proposal** | body | the new item under "Your proposals", or back to that section's Propose button |
| Editor, Changes | **Add change** (submit) | body | the new Change's text box (`Change 1: text`) |
| `/templates`, editor | **How it works** (open) | body | the explainer `<section>` (it already has `tabIndex=-1`) |
| Account menu (`Page.tsx`) | **Esc** | body | the account button |
| Login, register, … | submit with a server error | body | see A11Y-13 |

This is most serious on the counterparty review page. A reviewer can't make a proposal without losing their place in a long agreement.

**Suggested fix:**
- After each of these state changes, call `.focus()` on the target. Use `useEffect` keyed on the new item, or a ref.
- For the account menu, copy what `MoreMenu` already does (`button.current?.focus()` on Escape).

### A11Y-3: `ink-faint` used for text (High, 1.4.3 Contrast)

`ink-faint` (#a3aab7) is 2.34:1 on `surface` and 2.10:1 on `surface-muted`. AA needs 4.5:1 for text, and 3:1 for icons and other non-text controls.

- **"Propose a change"** on the review page: ×21, 11–12px, measured at 2.35:1. This is the counterparty's main action, and it's the hardest thing on the page to see.
- `ToolButton` tones `faint` and `danger`, used for the ✕ "Remove the … field" and "Remove Change n" buttons.
- `SignatureLine` "SIGNATURE" captions (`/signatures/…`, signature request page).
- sha256 lines (`signing/Index.tsx:485`, `documents/Versions.tsx:251`).
- "Click to edit · Type {{ …" hint in Changes (`editor/Changes.tsx:291`), the `(⌘Z)` hint, the ClauseEditor floating bar, and MenuItem shortcuts.
- Placeholders "Not filled in yet" (`placeholder:text-ink-faint`). Placeholder contrast is generally treated as in scope for 1.4.3.

**Suggested fix:**
- Keep `ink-faint` for decoration only (rules, the dashed signature line, disabled states).
- Use `ink-3` for small text, and the `quiet` ToolButton tone for "Propose a change" and the ✕ buttons.
- If a third, quieter step is wanted, `#767d8c` is about 4.1:1. That's fine for icons (≥3:1) but still not enough for text.
- A design-rules test could fail any `text-ink-faint` outside `placeholder:` and `line-through`.

### A11Y-4: `ink-3` just misses 4.5:1 on muted backgrounds (Medium, 1.4.3)

`ink-3` #687080 gives 4.98:1 on `surface` (passes), but:
- **4.48:1** on `surface-muted`: footer "© 2026 PrincipallyPaper · Prototype", Terms, Privacy and Contact links (landing and legal pages, 12px), and "Last updated …" on legal pages.
- **4.25:1** on the segmented-control track (`bg-line-soft/70`): the unselected option, e.g. "Printout" on the editor and "Archived" on the inbox.

**Suggested fix:** darken the `ink-3` token to **#636b7b**. That gives 4.82:1 on `surface-muted` and 4.57:1 on the track, and it still reads as distinct from `ink-2`. It's a one-token change that fixes every instance.

### A11Y-5: Form-control borders are 1.42:1 (Medium, 1.4.11 Non-text Contrast)

`line` #d5d9e0 is the only thing that shows where a text field, textarea, select or RadioCard is. The secondary button ring uses it too. Its contrast is 1.42:1 on white and 1.34:1 on `paper`, and 1.4.11 needs 3:1 for the visual boundary of a control.

Low-vision users see the Cover Page and signing forms as floating labels with no boxes.

**Suggested fix:**
- Add a `line-strong` token (e.g. **#868d9c**, 3.33:1 on surface and 3.16:1 on paper).
- Use it for the borders of input, textarea and select, the Checkbox/Radio outline, and the FileDrop dashed border.
- Keep `line` for card borders and dividers. Those are decorative and exempt.

### A11Y-6: Missing or near-invisible focus indicators (Medium, 2.4.7 Focus Visible)

- **FileDrop** (`/verify`, Verify a copy): the real `<input type=file>` is `sr-only`. When it has focus nothing visible changes, so a keyboard user can't tell they're on the drop area. Add `has-focus-visible:ring-2 has-focus-visible:ring-accent` (or `focus-within:`) to the label.
- **Change text box** (editor): `focus:ring-2 focus:ring-line` gives a ring at 1.42:1, which is barely visible. Use `focus-visible:outline-2 focus-visible:outline-accent` like `Button`.
- Fields (TextField/TextArea/Select) turn the border `accent` on focus, which is fine. Their extra 2px `ring-accent-line` is only 1.55:1. Not a failure, but `ring-accent` would match buttons.
- The explainer carousel and SlideOver body use `outline-none` while focused programmatically. That's acceptable for containers; just make sure no control inside inherits it.

### A11Y-7: Hints and errors become part of the field's name (Medium, 1.3.1 / 2.5.3 Label in Name)

`TextField` and `TextArea` wrap the hint `<span>` and the error `<span>` inside the `<label>`. So:
- The accessible name becomes e.g. "Party 1 **The full legal name of the person or company, e.g. "Lumen Labs, Inc." or "Sam Ortiz".**"
- The same text is then read again as the description.
- When an error shows, it becomes part of the field's *name*, so a screen-reader user hears it twice.
- Voice-control users ("click Party 1") still work, but the name no longer matches the visible label.

The Changes "What it says instead" textarea and every Cover Page field show this.

The date picker beside Effective Date is named only "Pick a date", which doesn't say which field it sets.

**Suggested fix:**
- In both components, use `<label htmlFor={id}>` around only the label text. Put the hint and error after the label, as siblings, keeping their `id`s for `aria-describedby`.
- Name the date input "Effective Date: pick a date", or give it `aria-describedby` pointing at the field label.

### A11Y-8: No `<main>` landmark or skip link; the page title sits in a "banner" (Medium, 1.3.1 / 2.4.1 Bypass Blocks)

- No signed-in page, auth page or verify page has `<main>` (axe `landmark-one-main` on 36 pages). Only the landing and legal pages have one.
- `Page.tsx` renders the title block as a top-level `<header>`, which screen readers expose as the site **banner**. Meanwhile the app bar `<nav>` sits outside it.
- There is no "Skip to content" link. The app bar has only 5 stops, so this matters less than it would on a bigger site, but landmarks are the usual way to satisfy 2.4.1.

**Suggested fix** in `Page.tsx`:
- `<header>` wraps the `<nav>`.
- The content wrapper becomes `<main id="main">`, and the title block goes inside it as a `<div>` (or a `<header>` inside `<main>`, which is no longer a banner).
- Add `<a href="#main" class="sr-only focus:not-sr-only …">Skip to content</a>` as the first element.
- Apply the same to `AuthCard` and the public pages.

### A11Y-9: Pages scroll sideways at 320px (Medium, 1.4.10 Reflow)

- **App bar on every signed-in page:** the page is 358px wide at a 320px viewport. The account-name button and chevron push past the edge, even with Teams moved into the menu. Let the name shrink to the chevron alone below `sm` (keep the name as `sr-only`), or let the bar wrap.
- **Printouts** (`…/printout`, all three kinds): 401px. The sha256 `<span>` doesn't break. Add `break-all`, as `Versions.tsx` already does.
- **Team page:** 400px. The whole page scrolls instead of just the members table. Tables may scroll in 2D under the 1.4.10 exception, but only inside their own container: wrap `Table` in `overflow-x-auto`.
- **Review page, signature request page:** 394px, again an unbroken hash `<span>`.
- **Reviews page, Profile:** 369px. On Reviews it's a `<p class="scroll-mt-6 leading-relaxed">` holding an unbroken token. On Profile it's an icon path inside the token table.

### A11Y-10: Agreement sections aren't headings; some heading levels are wrong (Medium, 1.3.1)

- **Sections:** on the review, signing and printout pages, each section ("1. Introduction.") is a bold run at the start of a `<p>`. A screen-reader user can't jump section by section, which matters most on the 116-section Cloud Service Agreement. Make each section title a heading (h3 under the agreement's h2), or at least give each section a `<section aria-labelledby>`. It can still look like inline bold.
- **Heading levels and names:**
  - Versions: each published version is an `h2` *inside* the list under the "Published" `h2`. Make them `h3`.
  - Editor: "New change" is an `h2` inside "3 Changes" (`h2`). Make it `h3`.
  - Editor: the "Defined terms" `h2` includes its badge, so it's announced as "Defined terms No issues found". That's acceptable, but nicer as a heading plus a status line.
  - Suggestions: the group heading "A11y Tester B via counterparty review · written for version 1.0 1 open" folds the badge into the name in the same way.
- **Section numbers in names:** the numbered circles in the editor ("1 Cover Page") are read as part of the heading. That's fine. On review pages, though, "1.Introduction.This Mutual…" is read with no space after the number or the title. Add a real space or a visually hidden separator.

### A11Y-11: The account menu says "menu" but doesn't behave like one (Medium, 4.1.2 / 2.1.1)

`Page.tsx` `AccountMenu` declares `aria-haspopup="menu"`, and its items have `role="menu"`/`role="menuitem"`. But:
- opening it leaves focus on the button;
- the arrow keys do nothing;
- **Esc closes it and focus falls to the body** (see A11Y-2).

Screen readers announce a menu and tell the user to use the arrow keys, and that doesn't work. `MoreMenu` does all of this correctly.

**Suggested fix:** build the account menu on `MoreMenu`'s behaviour: focus the first item on open, Arrow/Home/End to move, Tab and Esc close it and return focus to the button. The alternative is to drop the menu roles and treat it as a plain disclosure (`aria-expanded` only).

### A11Y-12: Toasts vanish and may not be announced (Medium, 2.2.1 Timing Adjustable / 4.1.3 Status Messages)

- **Timing:** `Toast.tsx` removes confirmations after 4s and warnings after 8s. Hovering pauses it; **keyboard focus does not**, and the message can't be got back. Some warnings carry needed information ("Too many attempts…"). Suggested:
  - pause on `focus-within` as well as hover;
  - don't auto-dismiss `warning` toasts;
  - or give at least 20s plus a way to dismiss.
- **Announcement:** the live region (`role=status|alert`) is created at the same moment as its text. Several screen readers (VoiceOver especially) don't announce a live region that appears already filled. Suggested: render an empty, always-present `<div role="status" aria-live="polite">` in `Page`, and put the text into it.
- **Dismiss ✕:** it is shown at `opacity-60` on the tone background. Check that it meets 3:1, or drop the opacity.
- **Covering focus:** the toast is fixed at the bottom right. On the signer page, a focused control sat under it while it showed. That's a 2.4.11 Focus Not Obscured risk, small because the toast is short-lived.

### A11Y-13: After a server-side form error, nothing moves or is announced (Medium, 3.3.1 / 4.1.3)

Login with a wrong password, and register with a taken email and short password, were both tested:
- The errors are linked to their fields correctly (`aria-invalid` plus `aria-describedby`).
- **But focus ends on `<body>` and nothing is announced.** A screen-reader user only learns of the error by tabbing back through the form.

**Suggested fix:**
- On `onError` from the Inertia form, focus the first field with `aria-invalid="true"`. One helper used by every form would cover this.
- For forms with several errors, add a short error summary with `role="alert"` at the top.

Client-side `required` checks use the browser's native bubble and move focus correctly, so those are fine.

### A11Y-14: Added words in a diff are marked by colour only (Medium, 1.4.1 Use of Color)

In `WordDiff` (Suggestions, review decisions), removed words are struck through, which works without colour. Added words get `underline decoration-success-line`. That underline is #a7f3d0 on #ecfdf5, so it's effectively invisible, and under simulated colour blindness, "New Castle" and "Delaware" looked like plain text.

**Suggested fix:**
- Use `decoration-success-ink` (or `decoration-2`) for the underline.
- Add hidden text, because VoiceOver and NVDA don't announce `<ins>`/`<del>` by default: `<span class="sr-only">added: </span>` and `<span class="sr-only">removed: </span>`, or an `aria-label` on each run.

### A11Y-15: Modal dialogs have no accessible name (Medium, 4.1.2)

`ui/Modal.tsx`'s `<dialog>` has neither `aria-label` nor `aria-labelledby`. The accessibility tree shows a bare "dialog" (e.g. "Start from Mutual Non-Disclosure Agreement"). `SlideOver` already passes `aria-label={title}`.

**Suggested fix:** give the `h2` an id from `useId()` and add `aria-labelledby` to the dialog.

Initial focus on the first field and focus return on close both work.

### A11Y-16: Many identical button names (Low, 2.4.6 Headings and Labels)

Out of context (a screen reader's list of buttons, or voice control) these can't be told apart:
- "Propose a change" ×21 on the review page;
- "Use this template" / "Preview" ×8 on `/templates`;
- "Remove" per signer group on Signatures. The group is also named "Signer 1 Remove", because the button sits inside the `<legend>`;
- "Archive" per inbox item;
- "Withdraw" for review invitations and signature requests;
- "Accept" / "Accept and edit" / "Reject…" per suggestion.

**Suggested fix:**
- Add hidden context, e.g. `Propose a change<span class="sr-only"> to Section 3, Exceptions</span>`, "Use this template: Pilot Agreement", "Archive: Please sign Globex – NDA".
- Move the signer Remove button out of the `<legend>`.

### A11Y-17: The editable Change text box (Low, 4.1.2)

In the editor, each Change's text is a `<div tabindex="0" aria-label="Change 1: text. Press Enter to edit.">`:
- `aria-label` on a role-less `div` is ignored by several screen readers, so they read only the raw text, and the "Press Enter to edit" instruction is lost.
- It contains a focusable "Section 3" `<button>`. That's an interactive control nested inside another.

**Suggested fix:**
- Give the box `role="button"` (Enter already opens it), or put an "Edit" button beside the text.
- Make section references inside it non-focusable until editing starts.

### A11Y-18: Inbox items are buttons that navigate (Low, 4.1.2)

Each inbox row is a `<button>` that marks the item read and goes to the agreement. Screen readers announce "button", and you can't open the item in a new tab or copy its link.

The accessible name is also the whole row, including the date ("Please sign Globex – NDA (unread) A11y Tester A asks you … Dec 9, 2026, 5:07 PM").

**Suggested fix:**
- Make the row an `<a>` (Inertia `Link`) and mark it read on the server when the target loads, or by `onClick`.
- Name it from the title only, and link the body text with `aria-describedby`.

### A11Y-19: Empty table header cells (Low, 1.3.1)

The action column `<th>` is empty on `/agreements`, `/profile` (tokens) and the team page. Put `<span class="sr-only">Actions</span>` in it, once, in `ui/Table.tsx`.

### A11Y-20: The scrollable `<pre>` on Profile can't be reached by keyboard (Low, 2.1.1)

The `claude mcp add …` command box (`CopyBox`) is `overflow-x-auto` but not focusable, so a keyboard user can't scroll it. The Copy button gets the text, which softens this. Either add `tabIndex={0}` plus `role="region"` and `aria-label="Command"`, or let it wrap (`whitespace-pre-wrap break-all`).

### A11Y-21: Small ✕ targets (Low, 2.5.8 Target Size Minimum)

These are under 24×24 CSS px:
- Modal close (`px-1` ✕);
- Toast dismiss (`px-1`);
- ToolButton ✕ "Remove the … field" (17×24);
- the inbox bell (20×20).

Most have enough space around them to pass the 2.5.8 spacing exception. A shared `min-h-6 min-w-6` (24px) on `ToolButton` and the two ✕ buttons would settle it. `Button` already does this with `min-h-9` / `pointer-coarse:min-h-11`.

### A11Y-22: External links open a new tab without saying so (Low, advisory: 3.2.5 is AAA)

These use `target=_blank` with nothing visible or hidden to say so:
- Cooley GO links on `/templates`;
- the "Common Paper Mutual Non-Disclosure Agreement" source link on the review and sign pages.

Add `<span class="sr-only"> (opens in a new tab)</span>`, or a small ↗ with that label.

---

## Re-check, 2026-12-09, commit `0af57fb`

I used the same accounts and the same scan and keyboard scripts as the first pass, on 36 pages plus hand-tested flows.

**Scan totals:**
- **0** contrast failures (was 55 instances on 14 pages);
- **0** missing-`main` / content-outside-landmarks pages, apart from the printout links in A11Y-24;
- **0** empty table headers;
- **0** unreachable scroll areas.

**Verified by hand:**
- **A11Y-1:** every page now has its own title, e.g. "Globex – NDA · Signatures – PrincipallyPaper".
- **A11Y-2:**
  - Review page: Propose a change → focus moves to the first field. Add proposal → focus returns to "Propose a change to Section 3", and the polite live region says "Proposal for Section 3 added to Your proposals." Cancel also returns focus.
  - Editor: Add change → focus moves to "Edit the text of Change 2". Enter → the clause editor opens; Esc → focus returns to the Edit button.
  - How it works → the explainer section gets focus. Hide → focus returns to "How it works".
- **A11Y-6:** FileDrop shows a 2px accent ring around the drop zone. The date field shows the accent border and ring. (The scan flagged the date input as having no outline, but that was a false positive: the ring is drawn with a box-shadow.)
- **A11Y-7:** field labels hold only the label text ("Party 1"); the hint is linked by `aria-describedby`. The date input is named "Effective Date: pick a date".
- **A11Y-8:** Tab once → "Skip to content". Enter → focus moves to `<main>`.
- **A11Y-10:** review and sign pages expose "1. Introduction." etc. as level-3 headings under the agreement's h2.
- **A11Y-11:** the account button has `aria-expanded` and `aria-controls`, Tab enters the links, and Esc returns focus to the button.
- **A11Y-12:** empty `role=status` / `role=alert` regions are present from page load, and warnings aren't on a timer.
- **A11Y-13:** after a failed login, focus is on the Email field.
- **A11Y-14:** `<ins>` reads "[added: New Castle]" and has a 2px #065f46 underline. `<del>` reads "[removed: …]".
- **A11Y-15:** the modal is named "Start from Mutual Non-Disclosure Agreement", and focus returns to the opener on Esc.
- **A11Y-16:** for example "Propose a change to Section 3", "Use this template: Mutual Non-Disclosure Agreement", "Archive: A11y Tester B signed Globex – NDA".
- **A11Y-18:** inbox rows are links, named by their title.
- **A11Y-19:** table headers read "Actions" and all have `scope=col`.
- **A11Y-22:** external links read "… ↗ (opens in a new tab)".

**Not an issue:** axe reports `label-content-name-mismatch` on inbox links. They are named by their title, which is the first part of their visible text, so 2.5.3 is met and no change is needed.

### A11Y-23: three things still scroll sideways at 320px (Medium, 1.4.10)

The app bar and the hashes are fixed. Three causes remain:

1. **The Common Paper attribution line.** It reads "Based on the Common Paper … (https://github.com/CommonPaper/Mutual-NDA) …", and the bare URL doesn't wrap. The `<span>` is 353px wide.
   - Pages affected: review page (394px), signer page in the agreement view (394px), printouts (377px) and the Reviews page (369px).
   - Fix: add `break-words` (`overflow-wrap: anywhere`) to the agreement text container, or make the URL a link with a short label.
2. **Team page (387px).** The `sr-only` "Actions" span in the table header is `position:absolute`. Its containing block lies outside the table's `overflow-x-auto` box, so it pushes the page wider.
   - Fix: add `relative` to the scroll wrapper in `ui/Table.tsx`.
3. **Profile (369px).** In the details list, the long email address and its copy button sit in a `flex-wrap` span inside a `<dd>`. The email doesn't break, so the row is 196px inside a 114px column.
   - Fix: add `break-all` (or `min-w-0` plus `break-words`) on the email text.

### A11Y-24: printout pages jump from h1 to h3; links sit outside `<main>` (Low, 1.3.1)

- On `/…/printout`, the section headings are `aria-level=3`, but there is no h2 above them. The agreement title isn't a heading there, unlike on the review page. Either make the agreement title an h2 on printouts, or start sections at level 2 there.
- The "← Back", "Download the text (.txt)" and "Print" controls sit above `<main>`, outside any landmark. Wrap them in a `<nav aria-label="Printout">` or move them into `<main>`.

### A11Y-25: copy boxes on one page share the region name "Text to copy" (Low, best practice)

- The Reviews page has more than one scrolling `CopyBox`. Each one is a `role=region` named "Text to copy", so a screen reader's landmark list shows identical entries.
- Fix: pass a label from the caller (e.g. "Command to add the MCP server", "Prompt for the review").

---

## Second re-check, 2026-12-09, commit `92c770c`

The same scan ran on 41 pages and found no sideways scrolling at 320px anywhere. That includes the review, signer, printout, Reviews, team and Profile pages, so A11Y-9 and A11Y-23 are closed. The scan also found:
- no `heading-order` problems: printout sections now sit under the h1 (A11Y-24);
- no content outside landmarks;
- no duplicate region names (A11Y-25).

The only scan result left is the inbox `label-content-name-mismatch`, which was already judged not to be an issue.

**All 25 findings are closed.** VoiceOver itself has still not been run (see "How it was tested").

## Third re-check, after the redesign, 2026-12-10, commit `08af619`

This re-check covered the whole redesign. The scan ran on 41 pages as three users (signed out, account A and account B). It used axe with the WCAG 2.2 AA and best-practice rules, keyboard Tab walks at 1280px, a reflow check at 320px, and a WCAG 2.5.8 target-spacing check at both widths. It also re-ran the earlier keyboard scripts, a non-text-contrast check on control borders, and colour-blindness emulation (deuteranopia and achromatopsia).

**The first 25 findings still hold.**
- Every page has a title, one `<main>` and one h1.
- No text contrast failures. Control borders (`line-strong`) measure 3.33:1.
- Nothing scrolls sideways at 320px.
- No targets are too small or too close together.
- The skip link is the first Tab stop and moves focus to `main`.
- The account menu is a disclosure: Tab goes into it, and Escape returns focus to its button.
- The More menu supports the arrow keys and Escape.
- Focus is visible on the date field, select, radio, file drop and modal.
- The polite and assertive live regions are on the page from load.
- Changes still show as strikethrough and underline, so they don't depend on colour.
- The inbox `label-content-name-mismatch` is still the only scan result, already judged acceptable.

**One new finding:**

### A11Y-26 — Medium — The signer page's reading-progress bar hides keyboard focus (WCAG 2.4.11 Focus Not Obscured, Minimum)

The signer page (`/signatures/{id}`) has a fixed bar at the bottom of the screen: "Read 0% · Go to signing ↓" (`fixed inset-x-0 bottom-0 z-30`). When a keyboard user Tabs into the signing box, the browser scrolls the focused control only just into view, so it ends up under the bar:
- At 1280×900, the "I agree to sign electronically…" checkbox (869–885px) is completely behind the bar (863–900px).
- At 320×640, "Decline to sign" (620–640px) is completely hidden, and "Review and propose changes" is partly covered.

The bar hides itself once you scroll to the very end, so mouse users are fine. `html` has `scroll-padding-bottom: auto`.

Possible fixes, any one of which works:
- While the bar is showing, give `html` a `scroll-padding-bottom` at least as tall as the bar, about 3rem.
- Hide the bar as soon as the `#sign-here` box starts to come into view.
- Give the signing box's controls a `scroll-margin-bottom`.

VoiceOver itself has still not been run.

## A11Y-26 re-check, 2026-12-10, commits `3ec31eb` and `b542e25`

**A11Y-26 is fixed.** I Tabbed through the signer page as both the sender and the signer, at 1280×900, 768×1024 and 320×640, and measured 80ms after each Tab. Across 77 focus stops, nothing focused was covered by the reading bar, and nothing was off screen.

Other checks after b542e25:
- Signed out, `/verify` at 320px has no axe results and no sideways scrolling.
- The new header has a nav labelled "Main", with the brand, "Sign in" and "Create an account". It wraps cleanly, and its Tab order is right: skip link, brand, Sign in, Create an account.
- The kit Select now uses `appearance: none`. It keeps its `line-strong` border, shows an accent border when focused, and leaves 32px of right padding for its chevron.
- A change's Edit TextButton is 26×20 with a 2px accent focus outline. Its spacing passes.
- The editor has no axe results.

### A11Y-27 — Low — The home page's footer links are too close together at phone width (WCAG 2.5.8 Target Size, Minimum)

The signed-out home page has a footer nav labelled "Site", containing Terms, Privacy, Contact, Verify a copy and Source code. It uses `flex flex-wrap gap-x-3 gap-y-1`.

Below about 640px the footer wraps onto two rows. The links are 16px tall and the rows are only 4px apart, so a link in one row is 20px from the one below it. The minimum is 24px, so axe reports `target-size` for Terms and Source code at 320 and 375px.

This came in before the redesign (dcd52de). It was missed earlier because the crawl ran axe only at 1280px.

Either fix works:
- Change `gap-y-1` to `gap-y-2`.
- Give the links `py-1`.

Minor note, not a failure: the home page's top bar has no skip link and its `<nav>` has no label, unlike the shared public header on `/verify`. Using the same header on the home page would make them consistent.

**A11Y-27 re-check, commit `78b3aa8`:** fixed. At 320, 375, 640 and 1280px, axe finds no `target-size` problem on the home page. The wrapped footer rows are now 8px apart.

The home page's top nav is now labelled "Main". The home page still has no skip link, and that's accepted. Its top bar holds only four links before `main`, and the landmarks already give a way to skip past them (WCAG 2.4.1).

**All 27 findings are closed.** The VoiceOver pass follows below.

## VoiceOver pass, 2026-12-10, commit `115033c`

VoiceOver ran on macOS with Google Chrome, using a fresh profile for each test account. A script moved focus through each page with the keyboard and read back what VoiceOver said after each step, using VoiceOver's AppleScript "last phrase". Pages and flows covered:
- the agreements page header and menus;
- login errors;
- the "Use this template" dialog;
- archiving and restoring in the inbox;
- the editor: change text, Cover Page autosave, and the "Read the terms" panel;
- the signer page, including submitting with empty fields;
- the suggestions diff;
- proposing a change on the review page;
- `/verify` signed out.

**What VoiceOver reads correctly:**
- The skip link, then the brand in the "Main navigation" landmark. The inbox link reads "Inbox, 3 unread".
- The account button says "collapsed" or "expanded", Tab goes into it, and Escape returns focus to it with "collapsed".
- The More button reads "menu pop up collapsed". Items read "Suggestions, menu item 1 of 4", and arrow keys and Escape work.
- A login error is read with the Email field: "These credentials do not match our records … invalid data".
- The template dialog reads "Start from Mutual Non-Disclosure Agreement, dialog", then its first field.
- The editor's status is spoken: "Saving…", then "Saved · Visible to your team until published". The clause editor's "Press Esc again to cancel" hint is spoken too.
- On the signer page, submitting empty fields speaks "Please fill out this field" and moves focus to the field.
- The diff reads "[removed: San Francisco]".
- Propose a change moves focus to "New value for Party 1, edit text".
- On `/verify`, the file drops read "Choose the PDF you were sent … No file chosen, button". "Verify offline" reads as a collapsed disclosure.

Note, not a finding: Chrome reports the unticked signer consent checkbox as "required, invalid data" before anyone has tried to sign. That's how Chrome exposes a native `required` checkbox; the text box isn't affected. It goes away if the checkbox is checked on submit instead of carrying `required`, but this is optional.

### A11Y-28 — Medium — Leaving a change's text editor pulls focus back to its Edit button (WCAG 2.4.3, 3.2.1)

On `/agreements/{id}/edit`:
1. Open a change with "Edit the text of Change 1" and type.
2. Leave the editor by clicking or tabbing into another field, such as Party 1 or Party 2.

About 0.5–0.8s later, focus returns to `#edit-change-…`, the "Edit the text of Change 1" button. It happens even if nothing was typed. The same happens after Save, which is fine there.

With VoiceOver, the "!" I typed into Party 1 went to the button instead, and the next Tab landed on Change 2's select. Mouse users are hit too: you click into a field, start typing, and your keystrokes go elsewhere.

Fix: return focus to the Edit button only when the editor closes by Escape, Enter or Save, and not when it closes because it lost focus. Or check `document.activeElement` first, and restore focus only if it is still inside the editor or on `body`.

### A11Y-29 — Medium — Inbox: Archive and "Move to inbox" lose focus and announce nothing (WCAG 2.4.3, 4.1.3)

After Archive or "Move to inbox", the item leaves the list and focus drops to `body`. VoiceOver only says "Inbox – PrincipallyPaper, web content". Nothing is written to the live regions, and no toast appears.

A screen-reader user doesn't learn that the action worked and has to find their place again from the top of the page.

Fix:
- Move focus to the next item's link, or to the previous one if it was the last. If the list is now empty, move it to the list's heading or empty state.
- Announce "Archived" or "Moved to inbox" through the polite live region, for example with the existing toast.

### A11Y-30 — Low — "Read the terms" reads the whole agreement as soon as it opens

The panel's `<dialog>` is named "Common Paper Mutual Non-Disclosure Agreement". On open, focus goes to a `div` with `tabindex=-1` that wraps about 7,500 characters, and VoiceOver reads all of it as one block. A listener can't skim headings until it finishes or they interrupt it.

Fix: focus the panel's heading ("Read the terms") or its close button instead of the content wrapper. Also consider naming the dialog after its visible title.

### A11Y-31 — Low — Spoken text runs together, or reads a symbol

- In the "Read the terms" panel, a change's label is `<span class="mr-1 … uppercase">Change 1 · replaces</span><span>This MNDA…`. The gap comes from a margin, not a space, so speech runs the label into the text: "…REPLACESThis MNDA". Fix: put a real space or colon in the label text, for example "Change 1 · replaces: ".
- The More button's name is "More ▾", so the triangle is part of the name, and some voices read it out as "down-pointing triangle". Fix: wrap the ▾ in `aria-hidden="true"`; the button already reports "menu pop up".

## VoiceOver re-check of A11Y-28 to 31, 2026-12-10, commit `880f1e5`

- **A11Y-28: fixed.** After opening a change's editor, clicking into Party 1 leaves focus there; VoiceOver reads Party 1, and the next Tab goes to "Remove the Party 1 field". Escape and Save still return focus to the Edit button.
- **A11Y-30: fixed.** On open, VoiceOver says "Common Paper Mutual Non-Disclosure Agreement, dialog … heading level 2" and stops. Tab then goes to "Close (Esc)", then the named region. Escape returns focus to "Read the terms".
- **A11Y-31: fixed.** The label now reads "Change 1 · replaces: This MNDA…", and the button reads "More, menu pop up, collapsed".
- **A11Y-29: partly fixed.**
  - What works: focus now moves correctly to the next item, the previous item if it was last, or `#main` when the list is empty. The first Archive is spoken as "Archived." and the first restore as "Moved to inbox.".
  - What's still wrong: doing the same action again says nothing. The `role=status` region already holds "Archived.", so the second flash writes identical text, the DOM doesn't change, and nothing is announced. I confirmed this with a MutationObserver: one write over two archives. The old message also stays in the region until a different one replaces it.
  - Fix: empty the region before writing each new message, for example set it to "" and write the message on the next tick. Or clear it when the toast is dismissed, or key the content on a per-flash id so React re-renders the text node.

## VoiceOver re-check of A11Y-29, 2026-12-10, commit `ed7d300`

**The DOM side works now.** A MutationObserver over two archives in a row recorded "Archived." → "" → "Archived.", and two restores in a row recorded the same pattern with "Moved to inbox.". The region is also empty after the note fades.

**VoiceOver still says nothing the second time.** With VoiceOver on and Chrome, only the first "Archived." on a page was spoken. The second archive, a quick one, wasn't spoken; nor was a third after the note had faded.

I wrote into the live region directly to find out why:
- **VoiceOver doesn't speak a live message identical to the last one it spoke.** It stayed silent after clearing then writing "Archived." 100ms later, and after a 1,000ms gap too.
- A different message is spoken straight away: "Moved to inbox." then "Archived.".
- Adding a trailing non-breaking space ("Archived.\u00A0") is enough to get the repeat spoken.
- Naming the item gets each one spoken: "Archived: A11y Tester B signed Globex – NDA." then "Archived: Sign your copy of Globex – NDA.".

Fix: put the item's title in the flash, for example `Archived: {title}.` and `Moved to inbox: {title}.`. Each message is then different and also tells the user what happened. If the wording has to stay the same, alternate a trailing U+00A0 on every other message. Keep the clear-then-write from ed7d300.

## VoiceOver re-check of A11Y-29, 2026-12-10, commit `ed5a601`

**A11Y-29 is fixed.** I ran VoiceOver with Chrome: two archives in a row, then two restores in a row.

Every action was spoken after the focus move:
- "Archived: A11y Tester B signed Globex – NDA."
- "Archived: A11y Tester B proposed 1 change to Globex – NDA."
- "Moved to inbox: A11y Tester B signed Globex – NDA."
- "Moved to inbox: A11y Tester B proposed 1 change to Globex – NDA."

Focus went to the next item, or to `#main` when the list emptied.

Two notes with the same title, archived back to back, would still produce a silent repeat. That's accepted: it's rare, focus still moves, and the item leaves the list.

**All 31 findings are closed, including the VoiceOver pass.**

## Flows, zoom, text size and pop-up pass, 2026-12-10, commit `9798ab7`

### What was tested

**Zoom and text size.** Every known page (38 page views, signed out and as A and B) was run in six modes:
- Chrome at 200% zoom (640×450 CSS pixels at 2×);
- Chrome at 400% zoom (320×256);
- Chrome with text-only 200% (root font size doubled);
- WCAG 1.4.12 text spacing;
- WebKit, Safari's engine, at 200%;
- WebKit with text-only 200%.

Each page was checked for sideways scrolling, clipped text, overlapping text, controls pushed off screen, and fixed bars taking more than a third of the screen. All text scales with the browser's font size; none is fixed in pixels.

**Pop-ups**, opened at normal size, 200%, 400%, text 200% and Safari 200%:
- the More menu and the account menu;
- the three fingerprint badges;
- the editor's `@` section-reference list;
- every dialog: template, profile Edit, Change password, Create a token, New team, Invite member;
- the "Read the terms" panel.

**Flows.** Each was run with axe, and focus, live regions and errors checked at each step:
- create an agreement from a template, then publish it from Versions;
- send for signature, first with an empty signer and then with a bad email;
- "Change email";
- B declines with a reason, and A sees the decline in the agreement and the inbox;
- profile edit, wrong current password, token dialog;
- new team with an empty name, then invite a member;
- forgot password, and reset with an invalid token;
- Verify with a signed PDF and with an invalid file;
- 404 and 403 pages;
- an expired session.

**PDFs.** The signer, version and review PDFs were inspected with pikepdf and pypdf.

### What works
- Apart from A11Y-32 and A11Y-35, no page has sideways scrolling, clipped text or overlaps in any of the six modes, including Safari's engine and 400% zoom.
- At 400% zoom every dialog fits the screen, scrolls inside, and its last button can be reached.
- Native validation and server errors are attached to their fields and receive focus: sign form, send for signature, team name, wrong current password, invalid reset token.
- These are all announced: "Published version 1.0.", "Sent for signature…", "Profile saved.", "You declined to sign…", "…will join when they sign up.", and the forgot-password confirmation.
- Axe found nothing on any step of any flow.
- The account menu, the editor's `@` reference list, and dialogs at every size are fully visible.

### A11Y-32 — High — Inbox rows break at phone widths (WCAG 1.4.10)

In `pages/domains/inbox/Index.tsx`, each `<li>` is one flex row with three parts:
- the link (`flex-1 min-w-0`);
- inside the link, a `<time>` that can't shrink (`shrink-0`, about 120px);
- the actions span ("Mark unread" and "Archive", also `shrink-0`, about 170px).

At 375px (a typical iPhone) and at 320px, that leaves about 20–100px for the title. The title then wraps one word per line, and the date sits on top of the first lines of the title and of "Mark unread". It also happens at 400% zoom on desktop. At 414px and wider it's fine.

Fix: below `sm`, stack the row. Put the date on its own line under the title (`block sm:shrink-0`), and the actions on a line of their own (for example `flex-wrap` on the `<li>`, with the actions `basis-full sm:basis-auto`).

### A11Y-33 — Medium — The More menu is clipped inside the agreements table

`ui/Table.tsx` wraps tables in `relative overflow-x-auto`. Because overflow-x is `auto`, overflow-y is too, so the MoreMenu's absolutely positioned list can't extend past the table's bottom edge. With two rows in the table, only "Suggestions" and "AI reviews" show; the other items are hidden inside a scroll box you can't see. At 400% zoom the menu is also off the left edge.

Fix, in order of preference:
- render the menu in the top layer (a popover or a portal with fixed positioning), so no scroll box can clip it;
- or open the menu upward or to the left when it's close to an edge;
- or drop `overflow-x-auto` on tables that fit.

### A11Y-34 — Medium — The fingerprint badge's panel runs off the left edge

`ui/VerifiedBadge.tsx` positions its panel `absolute right-0 w-80`, which suits a badge at the right of a header. On the signer page the badge sits at the left of the Signatures card, so the panel spans −46 to 274px at 1280px and −126 to 194px at 375px. The left part of the text is cut off at every width.

The same thing happens:
- on the printout's second badge at 375px (−118 to 202);
- on the suggestions-page badge at 400% zoom.

On the signer page, the reading bar also covers the bottom of the panel at 200% zoom and text size.

Fix: align the panel to whichever side has room (`left-0` when the badge is in the left half), or clamp it to the viewport. Also consider raising its z-index above the reading bar.

### A11Y-35 — Low — Copy boxes: long text runs under the Copy button

`ui/CopyBox.tsx` puts `pr-24` on a `<pre class="overflow-x-auto">`, with the button absolutely positioned on top. In a scroll container, right padding only appears at the end of the scrolled content, so the visible text still runs under the button. Example: `claude mcp add --transport http primarilypaper https://…` on AI reviews and on Profile at 320–768px, and at 200% zoom or text size.

Fix: lay the box out as a flex row, with the `<pre>` as a `min-w-0 flex-1` scroller and the button beside it rather than over it.

### A11Y-36 — Medium — Inline swaps lose focus (WCAG 2.4.3)

These buttons replace themselves with a small form, or bring the original buttons back, and focus falls to `body`:
- "Change email" on `/agreements/{id}/signatures`, which shows the new-email field plus "Send to this address" and "Cancel";
- its "Cancel";
- "Decline to sign" on the signer page, which shows "Reason for declining" plus "Back" and "Decline to sign";
- its "Back".

A keyboard or screen-reader user is sent back to the top of the page and has to find the form.

Fix: when a form opens, move focus to its first field ("New email for …", "Reason for declining"). When it closes with Cancel or Back, return focus to the button that opened it.

### A11Y-37 — Medium — Verify results are not announced (WCAG 4.1.3)

On `/verify`, choosing a file shows the result under the drop zone: "Not found", then "Verified with warnings — An unaltered file we issued…". An invalid file shows "“bogus.pdf” has no attached text, so it can't be checked…". None of it is in a live region, and focus stays on the file input, so a screen-reader user hears nothing.

Fix: give the result container `role="status"` (it's already on the page, empty), or move focus to the result's heading once it's ready. The same applies to the text check and fingerprint lookup panels if they show results the same way.

### A11Y-38 — Medium — The PDFs aren't accessible documents

These come from krilla in `src/domains/verification/pdf.rs`:
- the signer PDF (`/signatures/{id}/pdf`);
- the version PDF (`/agreements/{id}/versions/{v}/pdf`);
- the review PDF (`/review-requests/{id}/pdf`).

What I found:
- **Untagged.** There's no `/StructTreeRoot` and no `/MarkInfo`, so there are no headings, paragraphs, lists or reading order for a screen reader or reflow view. That fails WCAG 1.3.1 and 1.3.2 for documents, and there's no PDF/UA identifier.
- **The title isn't shown.** `/Title` is set ("Globex – NDA, version 1.0"), but `/ViewerPreferences /DisplayDocTitle` isn't, so viewers show the filename (WCAG 2.4.2; PDF technique PDF18).
- **Broken spacing.** Each word is drawn separately with no real space characters (`draw` → `surface.draw_text` per run), so extracted or spoken text loses or invents spaces: "Party 1: Acme A11y,Inc.", "Globex T estingLLC". Copy-paste, search and screen readers get these wrong words.
- What works: `/Lang` is `en`, the fonts have ToUnicode maps, and about 11,000 characters can be extracted with no replacement characters.

Fix: krilla 0.8 supports tagging and PDF/UA-1:
- turn on tagging in the serialize settings;
- build a tag tree (H1 for the title, H2/H3 for the sections, P for paragraphs, L/LI for the fingerprint list, Figure with alt text for the randomart);
- choose the PDF/UA-1 validator, which also requires DisplayDocTitle.

For the spacing, draw each line as one text run that includes its spaces, or tag the spans with ActualText. This is the largest piece of work in this pass.

### A11Y-39 — Low — The error pages are bare

`/no-such-page` (404), a missing agreement (404) and `/admin/users` as a non-admin (403) render only "404 Not Found" or "403 Forbidden". There's no h1, no site header and no link back; axe reports `page-has-heading-one`. The titles are fine ("404 Not Found – PrincipallyPaper").

Fix: render the errors inside the normal page shell, with an h1, a sentence saying what happened, and links to Agreements (signed in) or the home page.

### A11Y-40 — Medium — The session ends without warning, and input is lost (WCAG 2.2.1)

`SESSION_LIFETIME=120`: after 2 hours idle, the next action redirects to `/login`. I tested by opening profile Edit, ending the session and pressing Save. The dialog's input was lost, and the login page gave no explanation. My own test sessions expired the same way during this pass.

WCAG 2.2.1 requires a warning before a timeout, plus a way to extend it, unless the limit is over 20 hours. This hits hardest when someone is filling in a long Cover Page or a review.

Fix, any of:
- warn about 2 minutes before expiry with a "Stay signed in" button that refreshes the session;
- or raise the idle lifetime to 20 hours or more;
- in addition, after login, send the user back to the page they were on with "Your session expired. Sign in to continue.", and keep editor drafts (the editor already autosaves).

### Notes, not findings
- Team page: each pending invite's button is named only "Cancel", and it acts at once with no confirmation. A name like "Cancel invite for {email}" would be clearer.
- After Publish and Send, focus goes to `body` on the reloaded page, and the status message is announced. That's acceptable.
- `/verify/diagnose` returns JSON; it isn't a page.

Test data: I created "Zoomtest – NDA" (published 1.0, sent to B, declined by B) and left it in place. I invited and then cancelled `nobody-a11y@example.test`. The test profile name change was reverted.

## Re-check of A11Y-32 to 36, and three new findings, 2026-12-12, commit `2caaee6`

### Re-check

The same scripts as the 2026-12-10 pass were run again on the preview.

- **A11Y-32 is fixed.** Inbox rows at 320, 375, 414, 768 and 1280px: no overlaps. At 320px the title has the row's full width (254px).
- **A11Y-33 is partly fixed.** The menu is now placed against the window, so the table no longer clips it. All 4 items are visible and clickable at 1280px, at Chrome 200% and at Safari 200%. At 400% zoom (320×256) it is still off screen:
  - it is right-aligned to the button and runs off the left edge (−88 to 72px), so none of the 4 items can be seen;
  - it also runs below the window (154 to 338px in a 256px window). Scrolling closes it, so the hidden items can't be scrolled into view.

  Fix: keep the panel at least 8px inside the window on both axes, so it is left-aligned when right-aligning doesn't fit. When neither below nor above fits, cap its height to the space there is and let it scroll (`max-height` with `overflow-y: auto`).
- **A11Y-34 is fixed.** The panel now stays 16px inside the window: 16 to 336px at both 1280 and 375px, on the signer page and the printout.

  One remainder, not a separate finding: at 200% zoom the panel opens just above the signer page's reading bar, and the bar covers its last line, "Verify a copy". Scrolling the page moves it clear. A11Y-43 below matters more for that link.
- **A11Y-35 is fixed.** The Copy button now sits beside the text, not over it, at 320 and 768px. The checker still flags the boxes because the scrolled-away text measures under the button; the screenshots show no overlap.
- **A11Y-36 is fixed.** I sent a new agreement to B so there was a pending signature to test.
  - "Change email" moves focus to "New email for A11y Tester B", and Cancel returns it to "Change email".
  - "Decline to sign" moves focus to "Reason for declining (optional)", and Back returns it to "Decline to sign".

### A11Y-41: the review page has 129 "Propose a change" buttons

The usability-testing session reported this, and I confirmed it on a Cloud Service Agreement sent to B.

The page has 176 tab stops, and 129 of them are "Propose a change to …" buttons, one after each clause. "Your answer" (who signs, a note, the reply) is at the end: a keyboard user presses Tab 173 times to get there.

This is not a WCAG AA failure:
- each button has a specific name ("Propose a change to Section 1.2", "…to Cover Page: Effective Date"), and its visible text starts with that name;
- 2.4.1 Bypass Blocks is met: there is a skip link, and 69 headings (levels 3 and 4) for screen-reader users to jump by;
- the clauses are the page's content, not a block repeated on every page.

With VoiceOver reading in order, each clause is followed by its button ("…described in the Order Form." → "Propose a change to Section 1.2 button" → next heading). That's clear, and it's what the page is for.

The cost falls on sighted keyboard users, who have no heading navigation. Fix: add a "Go to your answer" link near the top of the page, after the title or beside the skip link. Optionally, repeat it at the end of each top-level section.

### A11Y-42: VoiceOver reads clause headings in pieces

On the review page, with VoiceOver and Chrome, moving onto a clause heading says:

> heading level 4 1.3 level 3 level 3 User Accounts level 3 . level 3 4 items

The accessibility tree has the right name ("1.3 User Accounts.", level 4). The heading in `ui/ClauseText.tsx` is a `span role="heading"` inside a `<p>`, built from four pieces: the number span, a space, the title and the full stop. VoiceOver reads each piece as an item.

It affects every page that renders clauses: the signer page, printout, review, template preview and compare.

Fix: give the heading one text node, for example `{[section.label, section.heading].filter(Boolean).join(' ')}.` with `tabular-nums` on the heading itself. If VoiceOver still splits it, move the heading out of the `<p>`: a `<div>` wrapper, with the heading styled `inline`. I'll re-check it with VoiceOver.

### A11Y-43: Tab past a fingerprint badge drops focus to the page

In `ui/VerifiedBadge.tsx`, focusing the badge opens its panel, and blurring it closes the panel (`onBlur={() => setOpen(false)}`, added in 5313774).

The next tab stop is the panel's own "Verify a copy" link. So pressing Tab:
1. moves focus to the link;
2. the badge's blur hides the panel, link included;
3. focus falls to `body`.

Seen on the signer page at 1280 and at 200%, and on the printout. A keyboard user can't reach "Verify a copy" this way, and loses their place on every page with a badge. The panel is also `role="tooltip"`, which should not hold a link.

Fix: make the badge a disclosure rather than a tooltip:
- the button toggles a panel (`aria-expanded`, `aria-controls`), and the panel has no `role="tooltip"`;
- the panel closes on Escape, on a click outside, or when focus leaves the badge and panel together. Check `relatedTarget` in a `focusout` handler on the wrapper, not `onBlur` on the button.

Hover can still open it. Or keep a text-only tooltip and move "Verify a copy" out beside the badge.

### Not re-checked yet

A11Y-37 to 40 have no fix yet.

Test data: I created "Focustest – NDA" and "Bypasstest – CSA", published both with blank fields, and sent both to B. They are left pending so focus and review checks can be repeated.

## Re-check of A11Y-33, 41, 42 and 43, 2026-12-12, commit `e250817`

All four are fixed.

- **A11Y-33 (More menu).** At 400% zoom (320×256) the menu sits at 8 to 168px across and 154 to 248px down, inside the window. It scrolls inside itself, and the arrow keys reach all 4 items in Chrome and WebKit, Safari's engine. It also opens fully at 1280px and at 200% in both engines.

  A note, not a finding: in WebKit, opening the menu within a few milliseconds of scrolling the page means the late scroll event closes it again. My script hit this by pressing Enter straight after scrolling the button into view. With a 0.5s pause, as a person would take, it stays open every time.
- **A11Y-43 (fingerprint badge).** Checked on the signer page at 1280px and 200%, and on the printout at 375px and 400%:
  - focus alone no longer opens it, and Tab moves straight on to the next control;
  - Enter opens it (`aria-expanded="true"`, with no tooltip role), and Tab then lands on "Verify a copy", which is visible;
  - Tab again closes it and moves on;
  - Escape from the link closes it and returns focus to the badge.

  axe finds no problems on the signer page.
- **A11Y-42 (clause headings).** VoiceOver with Chrome now says "heading level 4 1.3 User Accounts." and "heading level 4 1.4 Feedback and Usage Data.": one phrase per heading, with no stray "level 3" or "4 items".
- **A11Y-41 ("Go to your answer").** The link is tab stop 8 on the CSA review page, so it comes before the 129 "Propose a change" buttons. Enter moves focus to the "Your answer" card, which is visible, and the next Tab goes to its first field. axe finds no problems on the review page.

A11Y-37 to 40 are still open.

## Re-check of A11Y-37, 39 and 40, 2026-12-12, commits `5afbfe9` and `0710395`

### A11Y-39 is fixed

The error pages now use the normal page frame:
- the site header and skip link;
- "Error 404" above an h1, "Page not found";
- a line of explanation;
- a way back: "Go to the home page" when signed out, or the Agreements link when signed in;
- the page title "Page not found · Error 404 – PrincipallyPaper".

Checked signed out and as A on `/no-such-page-xyz`, as A on a missing agreement, and as B on one of A's agreements. B gets a 404, not a 403, so it doesn't reveal that the agreement exists. axe finds no problems on any of them.

### A11Y-37 is fixed

The "Check a PDF" result sits in a `role="status"` region that is on the page, empty, before any file is chosen. With VoiceOver and Chrome on a normal connection:
- a signed PDF is read as "Verified Verified: this is the exact file issued for version 1.0. …";
- a PDF with no attached text is read as "“bogus.pdf” has no attached text, so it can't be checked this way. …".

Focus stays on the file picker. axe finds no problems.

### A11Y-44: Verify shows and speaks wrong verdicts before the real one

The PDF check runs three steps: reading the file, then `/verify/diagnose`, then `/verify/pdf/{sha}`. The status region shows each step's answer as it arrives:

| Time after choosing the file | Shown in the status region |
|---|---|
| 47–66ms | "Not found. This isn't a version of any agreement we can find." |
| 171–188ms | "Verified with warnings. The words are genuine…" |
| 256–277ms | "Verified: this is the exact file issued…" |

On a normal connection VoiceOver reads only the last one. With a 2-second delay on each request, standing in for a slow connection, VoiceOver spoke all three: "Not found… What to do next • Ask the person who sent it…", then "Verified with warnings…", then "Verified…".

A sighted user on that connection sees a red "Not found" for about 2 seconds. That's wrong, and alarming on a page whose whole job is to say whether a contract is genuine.

Fix: while the checks run, show and announce one line, "Checking “{file}”…". Fill in the verdict only when every check has finished, or failed, so the region changes once.

### A11Y-40 is fixed

The idle limit stays at 120 minutes, but the user is now warned in time and can extend it, which is what 2.2.1 asks for. Checked on the preview with Playwright's fake clock, on the CSA editor with focus in the "Provider" field:
- at 117 minutes there's no dialog;
- at 118.5 minutes the dialog "You'll be signed out soon" opens. It has a name and a heading, "…signed out in about 2 minutes", and a "Stay signed in" button. axe finds no problems.
- "Stay signed in" sends `GET /session` (200) and closes the dialog. The next warning comes 118 minutes later.
- Escape also renews it (`GET /session`, 200).
- With no answer, at 120 minutes the dialog becomes "You've been signed out… Changes that were saved automatically are kept." with "Sign in again".
- With the session cookie removed, "Sign in again" goes to `/login`, and signing in returns to the editor.

That the server really extends the session wasn't checked: that would mean waiting two real hours.

### A11Y-45: closing the session warning loses focus

After "Stay signed in" or Escape, focus is on `body`. The user was typing in "Provider" when the warning appeared, and has to find their place again. That's the same pattern as A11Y-2, A11Y-29 and A11Y-36.

Smaller points:
- with less than 90 seconds left the text says "about 1 minutes";
- focus lands on the dialog's ✕ rather than on "Stay signed in", which is the one thing the user needs to do.

Fix:
- remember `document.activeElement` when the warning opens, and focus it again when it closes, whether by the button or by Escape;
- put initial focus on "Stay signed in";
- write "about 1 minute" in the singular.

### Not re-checked yet

A11Y-38 (the PDFs) has no fix yet.

## Editor save changes, screen-reader check, 2026-12-12, commit `cac3aad`

The build session asked for this check after the editor review's save fixes (ED-1 to 5). Checked with VoiceOver and Chrome on Change 1 of "Globex – NDA". The text was restored afterwards.

**Works:**
- Saving an open clause while offline announces "Not saved: you're offline or the server didn't answer. Keep this tab open; it saves when the connection is back."
- Back online, it announces "Saved · Visible to your team until published", and the change reaches the server.
- Focus returns to "Edit the text of Change 1".

**Not accessibility findings, but bugs. Reported to the build session against the editor review:**
- **ED-3/4, the held keys, don't work in Chrome.** Keys typed right after opening a clause still go missing: the first key, sometimes the first two. Out of 6 tries each, with "QZ" typed at 25ms a key:
  - opening with Enter lost keys 5 times;
  - opening with Space, 6 times;
  - opening with a click, 6 times.

  WebKit kept every key. It also happened in real Chrome with VoiceOver running: " vo" became "vo". A keyboard user who opens a clause and starts typing straight away loses characters without noticing.
- **ED-5, "Saving…" then "Saved" while typing in an open clause, didn't appear.** The status stayed "Unpublished changes" for over 6 seconds of typing and pausing, and no save request was sent until the clause was closed.

  If it is added, the screen-reader side needs care. A polite region that says "Saving…" and "Saved" at every pause in typing will interrupt the user's own typing echo. Announce only failures, or only the first save of an editing session.

## Re-check of A11Y-44 and 45, 2026-12-12, build `af81b1b`

Both are fixed. The build id was read from `document.documentElement.dataset.build`.

**A11Y-44 (Verify).** The result region now changes once: "Checking “file”…", then the verdict.

| File | Delay on each request | Region over time |
|---|---|---|
| signed PDF | none | "Checking “signer_b.pdf”…" at 28ms, "Verified…" at 408ms |
| signed PDF | 2s | "Checking…" at 22ms, "Verified…" at 4.3s |
| version PDF | 2s | "Checking…" at 26ms, "Verified…" at 4.3s |
| PDF with no attached text | 2s | "Checking…" at 22ms, "…has no attached text…" at 2.1s |

There's no longer any "Not found" or "Verified with warnings" along the way.

**A11Y-45 (session warning).** Checked with a fake clock on the CSA editor, with focus in "Provider":
- the warning opens with focus on "Stay signed in";
- the countdown reads "about 2 minutes", "about 55 seconds", then "about 25 seconds". The singular forms "1 minute" and "1 second" are in the code;
- Enter on "Stay signed in" closes it and returns focus to "Provider";
- a second warning, closed with Escape, also returns focus to "Provider".

**Open now: A11Y-38 (the PDFs).** Everything else is fixed and re-checked.

## Editor re-check, 2026-12-12, build `60facfa`

**ED-3/4 (dropped keys) is fixed.** "QZ" was typed at 25ms a key straight after opening Change 1 with Enter, Space and a click, 6 times each in Chrome and in WebKit. All 36 tries kept both keys.

**ED-5 (status while typing) is fixed, and doesn't interrupt typing.** Typing sends `PUT /working-copy`, and the visible status reads "Saved". With VoiceOver only the typing echo was heard: no "Saving…" or "Saved" at the pauses. Closing the clause with Enter, online, announced "Saved · Visible to your team until published".

### A11Y-46: the offline and reconnect save messages are no longer spoken

Twice with VoiceOver and Chrome, I went offline, typed in Change 1 and pressed Enter:
- the visible "Not saved: you're offline…" line appeared about 1.5s later, but VoiceOver said only "Edit the text of Change 1 button";
- back online, the change was saved, and the region ran "Saving…", then "", then "Saved · Visible to your team until published", but VoiceOver said nothing.

On `cac3aad` both messages were spoken. A screen-reader user now gets no word that their work didn't save.

Cause: `SaveStatus` in `pages/domains/documents/Edit.tsx` returns a different element in each state. Offline, it unmounts the `role="status"` paragraph and mounts a new `aria-live` paragraph that already holds the text. Back online, it mounts a fresh `role="status"` paragraph. Screen readers announce changes inside a live region that was already on the page. They usually ignore a region that is inserted with its text, and often the first change to a new one.

Fix: render one `role="status"` element (`sr-only`) that stays mounted for the life of the page. Only its text changes:
- offline: "Not saved: you're offline…";
- refused: the message;
- committed: "Saved · Visible to your team until published";
- otherwise: empty.

Keep the visible line `aria-hidden`, in both the offline and online states.

## Re-check of A11Y-46, 2026-12-12, build `a75f0f9`

**A11Y-46 is fixed.** Two runs with VoiceOver and Chrome: go offline, type in Change 1, press Enter, then reconnect.
- Offline, VoiceOver said "Not saved: you're offline or the server didn't answer. Keep this tab open; it saves when the connection is back."
- Back online, it said "Saved · Visible to your team until published".

The `role="status"` region now stays on the page and only its text changes. Typing pauses are still not announced. Change 1 was restored afterwards.

**Open now: A11Y-38 (the PDFs).** "Not linked" (ED-8, 182031e) was not checked in this pass.

## Checks of ED-8 "Not linked" and the "We won't proceed" dialog, 2026-12-12, build `b6def19`

### ED-8 "Not linked" (182031e)

I typed "As described in Section 4." into the CSA's "Technical Support" Cover Page field:
- the Defined terms card showed "1 to check";
- the list item reads as one sentence: "Not linked "Section 4" in Cover Page: Technical Support is typed as words…";
- its button, "Go to Cover Page: Technical Support", moves focus into that field;
- axe finds no problems.

The field was cleared afterwards.

**UI bug, not accessibility:** the message ends "Type @ and pick the section to link it", but Cover Page fields hold plain text only. Typing "@" there opens nothing (`CoverPage.tsx`: "references belong in clauses"), so on a Cover Page field the advice can't be followed. Either don't flag Cover Page fields, or say something that applies to them, such as "Cover Page fields can't link to a section; check this number if clauses move."

### "We won't proceed…" on the review page (b6def19)

Tested as B on "Focustest – NDA", where I sent the decline, and on "Bypasstest – CSA", where I only opened the dialog. With the keyboard, axe and VoiceOver:
- the trigger is a button, "We won't proceed…", under "Your answer";
- the dialog is named "Tell them you won't proceed?", and axe finds no problems;
- Escape and "Keep reviewing" both return focus to the trigger;
- sending announces "Sent: A11y Tester A knows you won't proceed.";
- the page then shows an h2, "You won't proceed with this agreement", and the reason, and axe finds no problems;
- the sender's inbox shows "A11y Tester B won't proceed with Focustest – NDA" with the reason, and their review-invitations page shows "Won't proceed" and the reason. axe finds no problems.

Initial focus goes to the reason box, not to "Keep reviewing" as intended: `data-autofocus` isn't taking effect. Either is acceptable. The reason box lets people type straight away; "Keep reviewing" is the safer default for an action that can't be undone.

**A11Y-47 (Low):** when the dialog opens, VoiceOver says "Tell them you won't proceed? dialog with 7 items Reason for A11y Tester A (optional) edit text". It doesn't say what will happen: "A11y Tester A hears at once, and this review closes. Any proposals you haven't sent are dropped."

A screen-reader user can confirm without hearing that their unsent proposals will be lost. Fix: give the dialog `aria-describedby` pointing at that paragraph. If the shared `Modal` has a description prop, use it.

## Re-check of A11Y-47 and follow-ups, 2026-12-12, build `2e19d66`

- **Initial focus is fixed.** The "Tell them you won't proceed?" dialog opens on "Keep reviewing", and "Remove the “Technical Support” field?" opens on Cancel. Escape returns focus to the trigger.
- **ED-8 wording is fixed.** A Cover Page field now gets "…Cover Page fields can't link to a section, so check this number if clauses move." A small copy point: "if clauses move" now appears twice in one message. "…is typed as words, not a link. Cover Page fields can't link to a section, so check this number if clauses move." would read better.
- **A11Y-47 is partly fixed.** Both dialogs' `aria-describedby` now resolve to their warning text: "A11y Tester A hears at once, and this review closes…" and "The terms refer to it by name…". That is the pattern the ARIA Authoring Practices give for dialogs.

  But VoiceOver with Chrome doesn't speak a dialog's description when focus moves to a button inside it. It says "Tell them you won't proceed? dialog with 7 items Keep reviewing button", and then its standard hint. Tabbing to "We won't proceed" says only "We won't proceed button".

  I added `aria-describedby` to that button in the browser as a test. VoiceOver then said "We won't proceed A11y Tester A hears at once, and this review closes. Any proposals you haven't sent are dropped. button": the warning is heard right before the action.

  Fix: when `Modal` has a `description`, point the primary or destructive action's `aria-describedby` at it too. That covers "We won't proceed" and each `ConfirmModal`'s confirm button. Keep the dialog-level reference as well.

## Re-check of A11Y-47, 2026-12-12, build `cff94eb`

**A11Y-47 is fixed.** Checked with VoiceOver and Chrome:
- the "Tell them you won't proceed?" dialog opens on "Keep reviewing". Tabbing to the action says "We won't proceed A11y Tester A hears at once, and this review closes. Any proposals you haven't sent are dropped. button";
- in "Remove the “Technical Support” field?", the confirm button says "Remove field The terms refer to it by name. To empty it instead, delete its text. button". Escape left the field in place.

The ED-8 Cover Page wording now reads "…is typed as words, not a link. Cover Page fields can't link to a section, so check this number if clauses move." The test field was cleared afterwards.

**Open now: A11Y-38 (the PDFs).** ED-7 (Tab indents) will be checked when it lands.

## ED-7 (Tab indents) keyboard and VoiceOver check, 2026-12-12, build `cfaa9c3`

Tested in a new blank agreement, "Indenttest – blank", with three clauses, using VoiceOver and Chrome and a fresh page for each scenario.

**The four conditions agreed for ED-7:**
1. **The way out doesn't cost work: met.** Clause 3 had an unsaved edit, with the caret at the start.
   - Esc announced "Press Esc again to discard changes · Tab keeps them and moves on".
   - Tab then moved focus to "Add heading". After a reload the clause read "Third clause. Kept.".
   - Mid-text, Tab moved focus on as usual.
2. **Visible hint: met.** The open clause's bar reads "Enter adds a clause · Tab at the start indents · Esc, then Tab, to leave".
3. **Each indent announced: not met in practice.** The new `role="status"` region gets "Outdented Section 1.1: now Section 2 (keyboard).", but VoiceOver never spoke it, nor the "Indented…" message on an earlier run. The clause re-mounts and takes focus again, so VoiceOver reads "Clause text edit text Second clause. Insertion at end of text…" and drops the polite message. "Section 1.1 can't indent from here." *was* spoken, because the clause didn't re-mount. See A11Y-48.
4. **Shift+Tab at the top level: met.** It moves focus back as usual.

### A11Y-48: indent and outdent aren't announced, and the caret jumps to the end

After a successful indent or outdent the clause reopens with the caret at the end (offset 14 in "Second clause."). VoiceOver says "Insertion at end of text". Because indenting needs the caret at the start:
- a second Tab doesn't indent again: it moves focus out of the clause;
- Shift+Tab straight after an indent doesn't undo it. In one run it went to the "Publish…" link and left Section 1.1 indented.

Fix:
- keep the caret where it was, at the start, after an indent or outdent. Better still, keep the editor mounted so focus doesn't move at all;
- send the announcement after the editor has its focus back, for example 300–500ms later, so the focus speech doesn't swallow it.

Also add the `aria-description` offered on the clause text box: "Tab at the start indents. Esc, then Tab, to leave." When a clause opens, VoiceOver says "Clause text edit text …" but not the bar's hint, which is spoken only when it changes.

### A11Y-49: closing a clause drops focus to the page

With no changes, Esc closes the clause and focus goes to `body`. VoiceOver says "Indenttest – blank · Editing · not yet published – PrincipallyPaper web content". ⌘Enter does the same.

The next Tab continues from roughly the same spot, at "Options for Section 2". A screen-reader user still loses their place, and so does someone who switches away from the tab and back. This probably predates ED-7.

Fix: on close, focus the clause's "Options for Section N" button, the same way a Change returns focus to its "Edit the text of Change N" button (A11Y-28).

### A11Y-50: the "history" buttons

Each section's version-history button shows "history" as its text, and that text is its accessible name. The `title="Version history"` doesn't change it. A screen reader's list of buttons reads "history, history, history…". Fix: `aria-label={`Version history of ${name}`}`.

Test data: "Indenttest – blank" has 3 clauses, and clause 3 ends "Kept.".

## Re-check of A11Y-48 to 50, 2026-12-12, build `9d4fa5f`

All three are fixed. Checked with VoiceOver and Chrome on "Indenttest – blank", clause 2, starting from the beginning of the clause.

| Key | VoiceOver said | Result |
|---|---|---|
| Tab | "Clause text Tab at the start indents. Esc, then Tab, to leave. edit text Second clause. Insertion at beginning of text. list 1 item level 2", then "Indented Section 2: now Section 1.1 (keyboard)." | 1.1, caret 0 |
| Tab | "Section 1.1 can't indent from here." | still 1.1, caret 0 |
| Shift+Tab | "Outdented Section 1.1: now Section 2 (keyboard)." | 2, caret 0 |
| Esc, no change | "Options for Section 2 button" | focus on that button |
| ⌘Enter on clause 3, no change | "Options for Section 3 button" | focus on that button |

The clause still re-mounts when it is indented or outdented, but the delayed announcement now comes after the re-read and is spoken. The `aria-description` is read when the clause text box gets focus.

**A11Y-50:** the history buttons are named "Version history of Section 1/2/3". A nit: the title's button is "Version history of this block"; "Version history of the title" would be clearer.

**Open now: A11Y-38 (the PDFs).**

## Re-check of A11Y-38 (the PDFs), 2026-12-12, builds `50e4055` and `fbd56d8`

**A11Y-38 is fixed.** I downloaded a fresh signer PDF ("Globex – NDA", 5 pages) and a review PDF ("Bypasstest – CSA", 12 pages). Version PDFs use the same renderer.

**Structure:**
- `/StructTreeRoot` is present and `/MarkInfo /Marked true`.
- `Lang` is `en`, `DisplayDocTitle` is true, and the XMP has the PDF/UA identifier (`pdfuaid`).
- Tags:
  - one H1, the title;
  - H2s for COVER PAGE, STANDARD TERMS, Signatures and "About this copy";
  - H3s for the three About sections;
  - 38 paragraphs (NDA) and 139 (CSA).
- The tag tree runs in page order: no element points to an earlier page than the one before it.
- The bookmarks match the headings: title, the parts, Signatures, and About with its three sections as children.

**Artifacts:** all body text is tagged. The only text marked as an artifact is:
- the page footer, as Pagination: title, "page N of M" and the sha256;
- on the last page, the coloured fingerprint strip and the ASCII randomart, as Layout.

Both repeat the hash, which also appears as tagged text. Rules, boxes and the QR code are artifacts.

**Text and spacing:** macOS PDFKit, which Preview uses for copy and paste, extracts clean text: "Acme A11y, Inc.", "Globex Testing LLC", "Effective Date: The date of the last signature…", "Technical Support: not filled in". pypdf still shows "T esting" and "T echnical", but that's pypdf's own guesswork about the kerning gap after a capital T. PDFKit, the extractor people actually use here, has no such splits.

**Not done here:** an external PDF/UA validator (veraPDF or PAC) and a screen reader that uses PDF tags (NVDA or JAWS with Acrobat). Neither is installed on this Mac, and Preview ignores tags.

**A suggestion, not a finding:** in the PDFs, numbered sections ("1.1 Access and Use.") are paragraphs, while on the web they are headings (A11Y-10). For long agreements, such as the 12-page CSA, tagging section titles as H3 and H4 would let screen-reader users jump section by section.

### fbd56d8

- Shift+Tab at the start of a top-level clause that has an edit saves the edit (it's there after a reload), puts focus on "Options for Section 2" and announces "Edited Section 2.".
- The title's history button is "Version history of the title".

**All 50 findings are now fixed.**

## Remaining areas: PDF validator, signed copy, admin pages, phones, 2026-12-12, build `5cb0850`

JJ asked for the untested areas to be covered, skipping emails.

### PDFs: independent PDF/UA-1 check

veraPDF 1.30.4 (`verapdf -f ua1`) **passes all seven PDFs**, freshly downloaded from the current build:
- version PDFs: CSA, NDA (×2);
- the reviewer's PDF;
- signer PDFs for A and for B;
- the **fully signed copy**. I made one by having A and B both sign "Bypasstest – CSA" (none existed before).

In the signed copy, the Signatures page's names, signing times and seals are tagged text, not artifacts, and read in order.

**Not run:** NVDA or JAWS with Acrobat on Windows. There's no Windows machine here. veraPDF covers the machine-checkable PDF/UA rules; how a Windows reader voices the PDF still needs a person.

### A11Y-51: after Sign or Decline, focus drops to the page and the outcome isn't announced (Medium, 2.4.3 Focus Order, 4.1.3 Status Messages)

**Where:** signer page (`/signatures/{id}`, `Sign.tsx`).

**What happens:** I signed by keyboard as A and as B: Tab to the name field, type, Tab, Space, Tab to Sign, Enter.
- The form is replaced by "You signed as “A11y Tester B” on Dec 12, 2026… All parties have signed…" (`Outcome`) at the top of the page.
- Focus is on `body`.
- The outcome isn't a live region and nothing moves to it, so a screen-reader user hears nothing after pressing Sign. A keyboard user's next Tab starts from the top of the page.
- "Decline to sign" submits to the same page state ("You declined to sign…"), so it has the same problem. I didn't decline a real request to show it.

**Suggested fix:** when the page comes back with an outcome, focus it, as the review page does after Add proposal. For example: give the `Outcome` paragraph `tabIndex={-1}` and an id, and focus it on load when it was reached by this form's submit. Or put it in a `role="status"` region that's already on the page. Focusing it is better, because it also fixes the keyboard position.

### A11Y-52: the home page scrolls sideways on a 320px phone (Medium, 1.4.10 Reflow)

**Where:** signed-out home page (`/`), iPhone SE (320px) in WebKit and Chromium. 400% zoom of a 1280px window gives the same width.

**What happens:**
- The h1's last line, "Human-understandable.", is one word at `text-3xl` and needs 331px. The page is 347px wide in a 320px window, so the whole page scrolls sideways.
- In the screenshot the word is cut off as "Human-understandabl".
- No other page or orientation scrolls sideways (see "Phones" below).

**Suggested fix:**
- a smaller base size for the h1 (`text-2xl sm:text-3xl`), or
- `hyphens-auto` with `lang="en"` (already set), or `[overflow-wrap:anywhere]` on the h1.

The home-page session owns this page.

### A11Y-53: the design-language page is titled "Sign in" and has two `<main>` landmarks (Low, 2.4.2 Page Titled, 1.3.1)

**Where:** `/admin/ui` (`Showcase.tsx`). I tested it on local Herd with a local admin account, because the preview test accounts aren't admins.

**What happens:** the AuthCard sample renders the real `AuthCard`, which:
- sets `<Head title="Sign in">`, so the tab reads "Sign in – …" instead of "Design language";
- renders its own `<main>`, so axe reports `landmark-no-duplicate-main`, `landmark-main-is-top-level` and `landmark-unique`.

**Suggested fix:** let the showcase render AuthCard without `Head` and with a `div` in place of `main`, for example with a `sample` prop.

### A11Y-54: Admin → Users at phone width hides each row's controls off to the right (Low, best practice; data tables are a 1.4.10 exception)

**Where:** `/admin/users` at 320px, or at 200% text on a 1280px window.

**What happens:** the table scrolls sideways inside its card, which is allowed for a data table. But:
- "Access", "Make admin" and "Disable" start out of view, with no visual sign that there's more;
- email addresses are cut mid-word at the card edge.

Keyboard users are fine: Tab scrolls the buttons into view.

**Suggested fix:** do what A11Y-9 did for the team table, and stack each row at narrow widths. Or at least wrap emails with `break-all`.

### Phones (emulated)

No iOS Simulator is installed, so I ran WebKit with iPhone SE and iPhone 15 Pro Max profiles, and Chromium with a Pixel 7 profile (touch, mobile viewport), in **portrait and landscape**.

**Pages (14):**
- **A:** inbox, agreements, templates, editor, versions, signatures, signer page, verify, profile, teams, signed copy.
- **B:** review page.
- **Signed out:** home, login, register.

**Results:**
- **Sideways scroll:** none, apart from A11Y-52.
- **Target size (2.5.8):** no control under 24px that's also closer than 24px to another control. Inline text links are excused.
- **iOS zoom-on-focus:** no field's text is under 16px, so iOS won't zoom in when a field gets focus.
- **Sticky and fixed bars:** none covers more than 25% of a landscape screen, including the signer page's reading bar.

**Not done:** VoiceOver on a real iPhone and TalkBack on Android. Those need a device in hand.

### Admin pages (local Herd, admin account)

I checked 6 pages: users, design language, editor mockup, agreement mockup, explainers mockup, and emails, with axe, Tab order, 320px reflow and 200% text.
- Apart from A11Y-53 and A11Y-54, axe is clean on users, the editor mockup and the agreement mockup.
- The emails page wasn't looked at closely, because emails are skipped.
- The design-language page's colour swatches show hex labels at under 4.5:1 on some swatch colours. These are colour samples, so I'm not counting them as a finding.

### For information: explainer pictures (out of scope as agreed)

The header puts explainer illustrations out of scope. These came up while checking the "How does this work?" carousel on `/templates`, the agreements list and the editor. JJ decides whether any are worth doing:
- **Contrast:**
  - "Like software": `[cover]` in the code sample is 1.6:1, so it's effectively invisible.
  - "Pages to read": the "✓ Identical to the published Common Paper text" pill is white on green at 3.0:1.
  - "Blanks": the field-name labels ("Provider", "Customer"…, `opacity-70`) are 3.6 to 4.25:1.
- **UI bug:** on "Pages to read", the "Changes" tag sits on top of the "Cover" tag, which shows only as "Cove" at every width.
- **Text-only enlargement:** at 200% text on a 1280px window, the "Layers" picture covers the first letters of "Bottom: Standard Terms…" in the column beside it. Page zoom (⌘+) is fine, because the layout stacks.
- **Carousel UI:**
  - The "1 of 5" position dots use `aria-label` on a plain `span`, which screen readers ignore. The selected radio already says which picture is showing, so nothing is lost.
  - "Layers" says "Hover to pull the layers apart". Keyboard focus also works, but the words mention only the mouse.

## Re-check of A11Y-51 to 54 and the PDF headings, 2026-12-12, build `7a22f31`

- **A11Y-51 (7a22f31):** fixed.
  - **Sign:** A signed "Focustest – NDA" with VoiceOver running. After Enter on Sign, focus is on the outcome paragraph. VoiceOver reads "You signed as “A11y Tester A” on Dec 12, 2026, 12:22 PM. You will receive the signed copy by email once all parties have signed." The next Tab goes on to the content after it.
  - **Decline:** B declined the same agreement by keyboard. Opening the decline form focuses the reason field. After "Decline to sign", focus is on "You declined to sign. The sender has been told."
- **A11Y-52 (35cd77e):** fixed. The headline wraps to fit, so the home page has no sideways scroll on iPhone SE, iPhone 15 Pro Max or Pixel 7, in portrait or landscape, in WebKit and Chromium, nor in a 320px desktop window.
- **A11Y-53 (7a22f31):** fixed. `/admin/ui`'s tab title is "Design language · Admin", it has one h1, and the three landmark errors are gone. (The swatch-label contrast is still there, and still not counted.)
- **A11Y-54 (7a22f31):** fixed. At 320px every row of `/admin/users` fits: name, email (wrapped), badges, and "Make admin"/"Disable" stacked on the right. There's no sideways overflow, and 0 of 18 buttons are off screen.
- **PDF section headings (4acbfd8):** veraPDF PDF/UA-1 still passes on all seven PDF kinds, downloaded fresh. Headings now nest:
  - H1 title;
  - H2 Cover Page, Standard Terms and About;
  - H3 numbered sections (for example "1. Service");
  - H4 subsections (for example "1.1 Access and Use").

  Tag order still follows page order. Text extraction still reads "1.1 Access and Use. During the Subscription Period…" as one line. Bookmarks stop at the top-level sections, as intended.

**All 54 findings are now fixed.**

---

## What already works

- `<html lang="en">` is set. Each page has exactly one `h1`.
- **Keyboard:** every control on every page tested can be reached and used by keyboard, and there are no keyboard traps.
- `Button` has a clear `focus-visible` outline.
- **`MoreMenu`** is a correct menu: focus moves into it, Arrow/Home/End work, and Esc and Tab return focus to the button.
- **`SegmentedControl`** is a correct radio group: roving tabindex, arrow keys, `aria-checked`.
- **`SlideOver`** and **`Modal`**:
  - built on `<dialog>`, so Esc works and focus is contained;
  - sensible first focus;
  - focus returns to the opener on close.
- **Fields:** `aria-invalid` and `aria-describedby` are linked, fields are labelled (apart from A11Y-7), and `fieldset`/`legend` is used for radio choices and signer groups.
- **Status isn't shown by colour alone:** badges and signer states always carry words ("Waiting", "Out for signature 1.0", "Fingerprint matches"), and removed diff words are struck through.
- **Main token pairs pass easily:**
  - `ink` and `ink-2`: 7:1 or better on every surface;
  - `accent` links: 6.7:1;
  - `action` buttons: 10.9:1;
  - status `-ink` on `-soft`: 5.9 to 8.8:1.
- The inbox bell has a good label ("Inbox, 2 unread"), and the team chip has hidden "Team:" text.
- The signing page's "Go to signing ↓" link and its read-progress bar have proper names.

## Suggested order

1. **Token fixes, cheap and wide:** A11Y-3, A11Y-4, A11Y-5. That's darkening `ink-3`, adding `line-strong` and removing `ink-faint` from text. A design-rules test could catch them coming back.
2. **Layout fixes in `Page.tsx` and the kit:**
   - A11Y-1 (titles), A11Y-8 (landmarks and skip link), A11Y-9 (app bar);
   - A11Y-15 (Modal name), A11Y-7 (TextField/TextArea labels), A11Y-11 (account menu), A11Y-12 (Toast).
3. **Focus handling:** A11Y-2 and A11Y-13. One `focusFirstError` helper, plus focus targets on the review page and in the editor.
4. **Content structure:** A11Y-10 (section headings), A11Y-14 (diff), A11Y-16 (button names).
5. **The rest:** A11Y-17 to A11Y-22.

Once the fixes land, I'll re-run the same scan and the keyboard checks against the preview and add a "Re-check" column here.
