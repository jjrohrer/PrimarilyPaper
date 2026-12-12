# PrincipallyPaper

(ai) The repository is named PrimarilyPaper; the product is PrincipallyPaper everywhere people see it.

Lightweight contract server for indie developers.

Contracts are built from open standard terms, adopted word for word, plus a short cover page. Every version gets a SHA-256 hash that anyone can check with their computer's built-in tools, shown on screen as a colour strip and an SSH-style randomart stamp. AIs such as Claude Code and Codex connect over MCP to read agreements and post reviews, using the person's own AI subscription.

Status: early prototype. See [ROADMAP.md](ROADMAP.md).

## What works today

- Sign up, sign in, password reset, profile, and teams that own agreements.
- Agreements as trees of numbered clauses (1. / 1.1 / (a) / (i)), with references that renumber themselves.
- One version store; each version's canonical text hashes the same way `shasum -a 256` does.
- An MCP endpoint (`/api/mcp`) with tools to list and read agreements and post reviews; a page that lines up reviews from several AIs clause by clause.
- A design-language page (`/admin/ui`) showing every reusable UI component.

## Running it locally

It's a [Laravel for Rust](https://laravel.com/rust/docs) app with an Inertia + React + TypeScript frontend and PostgreSQL.

```sh
cp .env.example .env      # then set DATABASE_URL
npm install
cargo run -- migrate
cargo run -- db:seed      # creates test@example.com / password, an admin, with a sample agreement
npm run dev               # serves on http://localhost:8000
```

Connect Claude Code: sign in, open your profile, create a token, and run the `claude mcp add …` command it shows.

## Tests and checks

```sh
cargo test
cargo clippy --all-targets
npm run types:check && npm run check
```

## How the code is organised

Code lives in domains under `src/domains/` (access, documents, versioning, hashing, reviews, teams, users, mcp, design_language). Each domain owns its tables; writes go through `ops.rs` and reads through `status.rs`. See `AGENTS.md` for the conventions.

## License

MIT, see [LICENSE](LICENSE). The project started from the Laravel for Rust skeleton, whose license is kept in [LICENSE-laravel-skeleton.md](LICENSE-laravel-skeleton.md).
