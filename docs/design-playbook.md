# UI design playbook

(ai) How the app's screens look and behave. The components live in `resources/js/ui` and are shown with sample data
on `/admin/ui`. This page holds the rules behind them. When a rule changes, update this page and the showcase together.

## Principles

1. **The contract is the hero.** Screens are quiet: cool greys, white cards and one primary colour (Jutly navy). Nothing
   decorative competes with the clause text, the hash or a reviewer's comment.
2. **Trust the printout, not us.** Anything a person might need to verify shows its evidence. On screen a hash appears
   as a `HashFingerprint`: a `VerifiedBadge`, which rehashes the text in the viewer's browser every time it is shown
   and compares it with the recorded fingerprint, and the hash, in full in the badge's details. Pages that show a
   fingerprint pass its text (`hashing::fingerprint_of`) so the badge can check it. The color strip and randomart are
   for paper only: the printout and the PDF (JJ, 2026-12-09).
3. **Plain words.** Say what happened and what to do next ("Created Acme and switched to it."), not system words
   ("Entity persisted"). Contract text itself follows Ken Adams, *A Manual of Style for Contract Drafting*.
4. **One main action per screen.** At most one primary `Button` or `LinkButton`; everything else is secondary.
   Destructive actions use the danger variant and say exactly what they destroy.
5. **Build from the kit.** No one-off styles on screens. If a screen needs something new, add it to `resources/js/ui`
   and to the showcase first, then use it.

## Layout

- Signed-in screens use `Page` (app bar, status banner, title, optional eyebrow and aside). Signed-out screens use
  `AuthCard`. The welcome page is the only free-form page.
- Content width is at most `max-w-6xl`; forms and prose at most `max-w-2xl`; auth cards `max-w-sm`.
- Mobile first: everything works at 375px wide. Tables scroll sideways inside `Table` rather than squashing.
- Spacing comes from Tailwind's scale; cards use `p-4`, sections are separated by `gap-4` or a border, not by
  extra wrappers.

## Colour and type

Colours, radii, shadows and the type scale are design tokens, defined once in `resources/design/tokens.json` and
shown with their reasons in the design-system document (https://claude.ai/artifact/VcS5pVqm4Bc18maNmWnsPw, approved by
JJ on 2026-12-09). `npm run tokens` turns the JSON into `resources/css/tokens.css`; Tailwind's own palette is switched
off, so screens can only use token names (`text-ink-2`, `bg-surface`, `border-line`, `text-warning-ink`…).

- Primary actions are `action` (Jutly navy); links, references, defined terms and focus rings are `accent`.
- Four status tones only: `success`, `warning`, `danger`, `info`, each with `-soft`, `-ink` and `-line`.
- Type scale: 12, 14, 16, 18 and 30px (`text-xs`, `-sm`, `-base`, `-lg`, `-3xl`), plus larger headline sizes
  (`text-xl` to `text-6xl`) on the home page only (`Welcome.tsx` and `resources/js/marketing`); the rule test allows
  them nowhere else. The home page also has its own color bands (`home-band-*` in app.css: Jutly's palette in angled linear
  gradients, never radial washes) and puts each headline's key phrase in `accent` blue (JJ approved these exceptions on 2026-12-12). One sans family; monospace only for
  hashes, commands, tokens and code; the serif only for signatures and the printout. No ALL CAPS labels, because ALL
  CAPS is reserved for conspicuous contract provisions.
- Hash swatches use the hash's own colours only; never reuse them for meaning.
- `tests/design_rules_ai.rs` fails the gate if a screen outside `resources/js/ui` uses a raw palette colour, an
  arbitrary colour or size, a hex colour, a raw `<button>`/`<input>`/`<textarea>`/`<select>` (hidden inputs are fine),
  an off-scale radius or text size, if a kit component is missing from `/admin/ui`, if `tokens.css` is out of step,
  or if an email uses a colour that isn't a token.

## Contract text on screen

- **Clauses** render through `ClauseText`, so numbering (1, 1.1, (a), (i)) and references come from the compiler, never
  typed by hand.
- **References** to other sections render as `SectionRef` links (semibold, blue, solid underline), never as chips or
  buttons. They show the current number and follow the block when it moves. While editing they look the same and
  move as one unit.
- **Defined terms** are Initial Caps. On screen every use is a `DefinedTerm`: medium weight, the `accent` blue
  and a dotted underline. Dotted means "click to expand here"; a solid underline would suggest leaving
  the page. Clicking it opens the definition in place, names where
  it is defined as a `SectionRef`, and briefly flashes that definition. In the printout and PDF they are plain text.
- **Going to a section** (a `SectionRef`, the "defined in" link, or opening a defined term) uses `jumpTo`. It
  scrolls the section to the middle of the screen when it is elsewhere, pulses it amber, then keeps a barely-there
  warm tint (no border) on it while the person reads. The next click or key press anywhere clears it.
  In the editor, going to a section also moves the selection there, so ↑ / ↓ / Enter carry on from it. Opening a
  defined term's definition only peeks and leaves the selection where it was. Highlights never change
  layout, and "reduce motion" gets an instant jump and a shorter pulse.

## Moving sections

- Drag a section by its handle (⋮⋮): the top of a target drops before it, the bottom after it, the middle into it as a
  sub-clause. A line or a ring shows where it will land. Every move carries the sub-clauses.
- Keyboard, while editing: Cmd/Ctrl+] indents, Cmd/Ctrl+[ outdents, Cmd/Ctrl+Shift+Up/Down moves. The handle menu
  lists them. Tab is never captured inside an edit box: it moves focus to Done and Cancel, as in any form.
- Editing happens in place: the clause keeps its position, font and reference links, with a faint tint and a small floating
  Save / Cancel bar under it, so opening a clause never shifts the page. Clicking away saves, and Save flashes so it
  is clear that it did. ⌘Enter also saves. Esc closes an unchanged clause; with changes it takes two presses, and
  Cancel flashes.
- **Adding clauses** works as in Notion. Enter in an open clause starts a new one: at the end it opens an empty clause
  below (or the first sub-clause, when the clause has some); in the middle it splits the clause there. A new clause
  is saved only once it has text ("Added Section 4"); closed empty (Esc, Backspace, click away) it disappears and
  leaves no version. Backspace in an empty clause removes it and returns to the one above, except a section title
  (an empty clause with a heading or sub-clauses), which it never removes. The handle menu also has "Add clause
  below" and "Add sub-clause", and "Add a clause" under the agreement appends one at the end.
- **Headings** ("Term.") are edited in place as well: clicking one opens the clause with the cursor in its heading.
  The full stop after a heading is printed, never typed (one typed at the end is dropped, and the server refuses a
  heading that ends in one or is blank). "Add heading" sits in the floating bar (Tab reaches it) and in the handle
  menu. Enter, → at the end or ↓ moves from the heading into the text; ← or ↑ at the start of the text moves back.
  Backspace in an empty heading removes it. Version summaries name heading changes: "Retitled Section 3
  “Duration”", "Added the heading … to …", "Removed the heading of …".
- While a section is being edited, nothing else can be moved: handles hide and dragging stops. Clicking another
  section saves this one and opens that one. The clause's own shortcuts still work, because they save its text first.
- Every section keeps a version history (who, when, what changed, with a word diff) and can be restored to any
  earlier version. Undo and restore add versions; nothing is ever removed from the history.
- Every move animates: sections glide from where they were to where they are (about 0.3 s), so the eye can follow.
  The moved section then pulses where it landed and keeps the soft highlight until the next click or key press.

## Working without a mouse

Everything in the editor works from the keyboard:

- ↑ / ↓ select a section (a light grey band with a thin blue bar on the left). Enter edits it, and Esc steps back
  out to the selection, or clears it.
- In an open clause, ↑ on the first line or ↓ on the last saves it and moves into the previous or next section.
  Enter starts a new clause; ⌘Enter saves and closes.
- Clicking into a clause puts the cursor where you clicked, not at the end.
- ⌘] / ⌘[ / ⌘⇧↑↓ and ⌘Z / ⌘⇧Z act on the selected section.

## Forms

- `TextField` for every input: a visible label, the error directly underneath, and the right `autoComplete`.
- Passwords are cleared after a failed submit; other fields keep what the person typed.
- Submit buttons are disabled while the form is processing.
- After a successful action, redirect and confirm with a one-line `StatusBanner` message (flash `status`). When
  something didn't happen and the person can fix it by waiting or retrying (a rate limit, an expired link), flash
  `warning` instead: the same banner in amber, saying what to do ("Please wait 18 seconds and try again").
- Rate limits never show a bare error page on a form: the person goes back to the form with the warning. API
  (MCP) callers get the standard JSON 429 with `Retry-After`.

## Navigation and teams

- The top bar: wordmark, Agreements, Teams, Admin (for admins), then the inbox bell and your name. Your name opens a
  menu (Profile, Switch team, Sign out), like Jutly's; it never jumps straight to a page.
- When you belong to more than one team, a clear banner under the top bar names the current team, with "Switch
  team". With one team there is nothing to switch, so neither the banner nor "Switch team" appears.
- "Switch team" is its own page listing your teams (role, personal, Current); switching goes to that team's
  agreements. No team drop-down in the bar.
- Mutually exclusive views of the same thing (Editor / Printout) are one `SegmentedControl`: a light track with the
  chosen option raised in white, arrow keys to move. Two separate buttons would suggest two actions.
- Settings, profile and admin pages show their data read-only first (labels and values), with an **Edit** button
  that opens the form in a modal, so nothing is edited by accident. Agreements are the exception: they are edited
  in place in the block editor.

- A button or menu item that opens a dialog before anything happens ends in "…" ("Archive…", "Import a contract…").
  The button inside the dialog that does it has none. A button that only sometimes asks first shows "…" only then.
  Icon buttons say "(asks first)" in their tooltip. `tests/design_rules_ai.rs` checks this.
- While an admin impersonates someone (preview only, from `/admin/users`), `ImpersonationBanner` stays at the top of
  every page. Signing out, there or in the account menu, returns them to their own account.

## Starting an agreement

- New agreements start from `/templates`: open-source standards (Common Paper, CC BY 4.0) or a blank page. The
  person names it in a Modal and lands in the editor. An account with no agreements sees "Browse templates" first.
- A template's text keeps its credit paragraph (CC BY 4.0 requires it) and its first version says where it came
  from ("Started from the Common Paper Mutual Non-Disclosure Agreement (CC BY 4.0)").
- To add a template: download its Markdown, add it to `SOURCES` in `database/templates/convert_common_paper.py`, run
  the converter, add the JSON to `templates::status::FILES`, and check the preview.

## Inbox and notifications

- Something that happens *to* a person (they're added to a team; later, an AI review finishes) gets a note in their
  inbox: the bell in the top bar, with an unread count. A note has a tone (info, success, warning), a one-line title
  naming who did what ("Sam added you to Acme Legal"), an optional sentence, and a link. Opening it marks it read.
- If it matters outside the app too, the same event also sends an email, written to match the note. Post with
  `inbox::ops::deliver`; send the email from the same place.

## Emails

- Every email uses one frame (`resources/views/vendor/laravel/mail/`): a `paper` page, a white card, the
  wordmark above and a footer saying why the email came. Colours are token values as hex (a test checks them); the
  framework's components (button, panel) are copied into the same folder so the button is Jutly navy.
- Written like the app, in the style of Jutly's emails: a short heading, "Hi there!", one or two plain sentences,
  **one** button, how long the link works, what to do if it wasn't you, and a sign-off from the team. The raw link
  goes in the fine print for when the button doesn't work.
- See every email with sample data at `/admin/ui/mail` (admin only). Add new emails there.

## AI on screen

- Always say which AI and model wrote something (for example "Claude Code · claude-opus-5-5") and which version and hash
  it reviewed.
- AI suggestions are proposals: a person accepts or rejects them. Show changes as a word diff (removed words struck
  through, added words highlighted), never as silently replaced text.
- When an AI tool asks to connect (MCP browser sign-in), the approval page names the tool, says plainly what it
  will and won't be able to do (read, review, suggest; never publish or accept), asks which team, and says where
  the browser goes next. Connections are listed on the profile with Disconnect.
- An accepted AI change is saved like any other edit: a new draft whose author is the person who accepted it (they
  are responsible for it), with a one-line summary ("Accepted 3 AI suggestions: …"). The version also records which
  AI proposed it, and section history shows that as a neutral **AI** badge with "proposed by client · model".

## Checking a UI change

- Every PR that changes what people see carries before/after screenshots (see `docs/pr-screenshots/README.md`).
- Check the screen at 375px and 1280px wide, signed in and signed out where both apply.
