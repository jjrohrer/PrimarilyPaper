# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Local development (Herd)

- Herd (2.2+) runs the app itself (`laravel dev`: server, queue worker and Vite) and serves it at
  **https://example-app.test** (`herd secure example-app` made it HTTPS; Inertia's history encryption needs a secure
  page). `herd processes` shows what it runs. `APP_URL` in `.env` is that address, so links in emails match.
- The app trusts only loopback proxies (`src/app.rs`), so behind Herd's nginx it sees https and each visitor's IP.
- Outgoing email goes to Herd Mail through its SES-compatible endpoint (`MAIL_MAILER=ses`,
  `AWS_ENDPOINT_URL_SESV2=http://127.0.0.1:2304`; see `.env.example`). Open Mail in Herd to read it, or use the CLI in
  checks: `herd mail:latest --to=<address>` prints the newest email with its links (verification, reset).
- Herd doesn't receive email for the app; inbound email will need a provider's webhook.

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.

## Domains (these win over the skeleton locations above)

New application code lives in a domain under `src/domains/<domain>/`, not in the flat `src/models`, `src/actions` or `src/http/handlers` folders. `src/models/user.rs` stays where the skeleton put it because auth depends on it.

- **One domain per concept**: `versioning`, `hashing`, `documents`, `reviews`, `access`, `mcp`, `design_language`, `inbox`, `templates`, `signing`, `suggestions`, `counterparty`. The domain's `mod.rs` doc comment says what it owns and why.
- **Models are private to their domain** (`pub(super) struct`), so Rust enforces "no cross-domain model access". Other domains go through the domain's functions.
- **Writes go in `ops.rs`, reads in `status.rs`.** Handlers, pages, tools and commands stay thin and call those.
- **Data crossing a domain boundary is a `…Dto` type**, never a model or a loose `serde_json::Value`.
- **Pages for a domain** render Inertia components under `resources/js/pages/domains/<kebab-domain>/`.
- **Reusable UI** lives in `resources/js/ui` and is shown with sample data on `/admin/ui` (the design language page). Build screens from these components; add a component to the showcase when you add it to the kit. The rules behind them are in `docs/design-playbook.md`.
- **AI-authored tests** go in files ending `_ai.rs`; comments written by an AI start with `(ai)`.

## Pull requests (GitHub: jjrohrer/PrimarilyPaper)

Same rules as JJ's other projects (Jutly):

- Work on a branch; never push to `main` directly. Commit and push only when JJ asks.
- Before opening or updating a PR, run the gate `./_deployments/doTests_deep.sh`. It mirrors `.github/workflows/ci.yml`; keep the two in step.
- Use `./_deployments/githubPr.sh` (`find`, `get`, `create-draft`, `update`, `checks`) rather than hand-rolled `gh` or `curl` calls. Write description files in the scratchpad.
- PRs are always drafts. JJ promotes them to ready and merges.
- The first line of every description is: `> 🤖 **Opened by Claude Code (AI).** Responsible human: **JJ Rohrer**. Please direct questions and approval to JJ.` Request JJ (`jjrohrer`) as reviewer.
- After that line, every description has these sections: **Problem** (a clear problem statement), **Why this approach** (the rationale, including options rejected), **Assumptions** (stated explicitly), **How it's solved**, and **What we ran into** (surprises, dead ends and fixes along the way).
- Stacked work: one PR per branch, each targeting the branch below it; every description states the merge order.
  Merge from the bottom up: merge the PR into `main` first, then retarget the next one to `main` (GitHub does this automatically when the base branch is deleted on merge), and so on. Merging top-down folds everything into the bottom PR, and because a merge into a PR branch counts as a push by whoever merged, the "most recent push approved by someone else" rule then blocks that person's own approval until someone else pushes.
  To land a whole stack at once without reviewing each PR: change the **top** PR's base to `main` first, then approve it and merge it with "Create a merge commit" (not squash). Its branch holds every commit below it, so the lower PRs show as merged on their own. Merging the top PR without changing its base only merges it into the branch below (as happened with #11 into #10's branch); recover by retargeting that PR to `main` and having the bot push a commit to it, so the approval counts again.
- A change people can see needs before/after screenshots embedded in the description, one image per screen. See `docs/pr-screenshots/README.md`.
- A change that brings code up to a rule starts with a commit adding a test that fails on the current shortcomings; later commits make it pass.
