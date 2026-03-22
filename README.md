# Oxidize

A blazing fast, self-hosted RSS/Atom feed reader built entirely in Rust. Oxidize runs as a lightweight web server you can deploy anywhere, giving you a clean, distraction-free reading experience for your feeds.

## Features

- **Feed management** — Subscribe to RSS and Atom feeds with automatic feed discovery from HTML pages
- **Categories** — Organize feeds into custom categories
- **Article reader** — Full-text article display with HTML sanitization, syntax highlighting, and KaTeX math rendering
- **Read state & pinning** — Track read/unread articles and pin important ones
- **Settings** — Persistent preferences for theme (light/dark/auto), font, and article retention

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs) (2024 edition)
- [Dioxus CLI](https://dioxuslabs.com/learn/0.6/getting_started) (`cargo install dioxus-cli`)

### Development

```bash
git clone https://github.com/vagmcs/oxidize
cd oxidize

# Start the development server with hot reload
dx serve
```

Then open your browser at `http://localhost:8080`.

### Production Build

```bash
dx build --release
```

The output is placed in `./dist/`. Serve it with:

```bash
./target/release/oxidize
```

### Configuration

| Environment Variable | Default | Description |
|---------------------|---------|-------------|
| `OXIDIZE_DB_PATH` | `oxidize.db` | Path to the SQLite database file |
| `RUST_LOG` | `oxidize=info,warn` | Log level filter |

## Project Structure

```
oxidize/
├── src/
│   ├── main.rs              # Dual entry point (server + WASM)
│   ├── server_fns.rs        # RPC boundary (server functions)
│   ├── api/                 # HTTP API handlers (server-only)
│   ├── db/                  # Database access layer
│   ├── feed/                # Feed fetching, parsing, discovery
│   ├── components/          # Dioxus UI components
│   └── pages/               # Page-level components and state
├── assets/                  # CSS, JS helpers
├── migrations/              # SQLite schema migrations
└── Dioxus.toml              # Build configuration
```

## License

Licensed under the [GNU Affero General Public License v3.0](LICENSE).
