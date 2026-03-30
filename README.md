# Oxidize

A blazing fast, self-hosted RSS/Atom feed reader built entirely in Rust. Oxidize runs as a lightweight web server you can deploy anywhere, giving you a clean, distraction-free reading experience for your feeds.

## Features

- **Feed management** — Subscribe to RSS and Atom feeds
- **Categories** — Organize feeds into custom categories
- **Article reader** — Full-text display with HTML sanitization, syntax highlighting, and KaTeX math
- **Full-text search** — Search across all article titles and content
- **Read state & pinning** — Mark articles as read and pin important ones for later
- **Export** — Save any article as a Markdown file
- **Theming** — Light/dark themes and choice of reader fonts
- **Retention policy** — Automatically clean up read articles after a configurable period of time

## Self-Hosting

### Docker

```bash
docker run -d -p 8080:8080 -v oxidize-data:/data vagmcs/oxidize:latest
```

Then open your browser at `http://localhost:8080`.

### Docker Compose

```yaml
services:
  oxidize:
    image: vagmcs/oxidize:latest
    ports:
      - "8080:8080"
    volumes:
      - oxidize-data:/data

volumes:
  oxidize-data:
```

Then open your browser at `http://localhost:8080`.

### Building from source

Install [Dioxus CLI](https://dioxuslabs.com/learn/0.6/getting_started) (`cargo install dioxus-cli`).

**Development**

```bash
dx serve --package oxidize --platform web
```

**Package**

```bash
dx build --package oxidize --platform web --release
./target/release/oxidize
```

### Configuration

Set `OXIDIZE_DB_PATH` to control where the SQLite database is stored (default: `oxidize.db`).

## License

Licensed under the [GNU Affero General Public License v3.0](LICENSE).
