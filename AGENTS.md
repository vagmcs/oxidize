# Oxidize — Agent Instructions

## Project Overview

Oxidize is a self-hosted RSS/Atom feed reader built entirely in Rust. It uses **Dioxus** as a fullstack framework that compiles the same codebase to both a native server (Tokio + Axum) and a WASM browser client.

## Tech Stack

- **Dioxus** — fullstack UI framework (server + WASM)
- **Axum** — HTTP server
- **SQLx** — async SQLite, compile-time checked queries, no ORM
- **Tokio** — async runtime (server-side only)
- **feed-rs** — RSS/Atom parsing
- **reqwest** — HTTP client for fetching feeds
- **ammonia** — HTML sanitization before rendering articles
- **anyhow / thiserror** — error handling

## Architecture

The codebase has a dual-target build: `server` and `web` features are mutually exclusive.

```
src/
  api/          — server-only HTTP handlers
  db/           — database layer (SQLx queries, one file per domain)
  feed/         — feed fetching, parsing, auto-discovery
  components/   — Dioxus UI components
  pages/        — page-level components
  util/         — shared utilities
  ui_api.rs     — server function definitions (RPC layer)
  main.rs       — dual entry point (server + WASM)
assets/
  style.css     — all styles live here, no inline CSS, no CSS frameworks
```

Client-server communication uses **Dioxus server functions** (not a REST API).

## Code Style

- Follow Rust 2024 edition conventions
- Use `thiserror` for library errors, `anyhow` for application-level errors
- SQL queries use SQLx typed macros — keep them compile-time checked
- CSS goes in `assets/style.css` — do not add inline styles or introduce CSS frameworks
- UI philosophy: **minimal** — avoid visual clutter, decorative elements, and unnecessary UI chrome
- Use conventional commits for all commit messages

## What to Avoid

- Do not add docstrings or comments unless the logic is non-obvious
- Do not introduce new dependencies without asking
- Do not over-engineer — prefer the simplest solution that works
- Do not add error handling for impossible cases; validate only at system boundaries
- Do not create abstractions for one-off operations

## Build & Run

```bash
# Development (hot reload)
dx serve --package oxidize --platform web

# Production
dx build --package oxidize --platform web --release
./target/release/oxidize
```

Requires the Dioxus CLI: `cargo install dioxus-cli`

Configuration via env vars:

- `OXIDIZE_DB_PATH` — SQLite file path (default: `oxidize.db`)

## Workflow

- If something is not clear ask clarification questions.
- At the end of each work item, prepare a commit with a conventional commit message summarizing the changes. Present the commit for the user for review.
