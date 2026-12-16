# fab-limited-free-api

Scrapes current limited-time free Fab assets with Playwright, stores them in SQLite, and serves them via an Axum REST API.

## Structure

- `crates/models` - shared types (`Asset`, `RepositoryError`)
- `crates/db` - SQLite repository and migrations (`sqlx`, WAL mode)
- `crates/scraper` - headless Chromium scraper (`playwright-rs`)
- `crates/api` - Axum HTTP server with Swagger UI (`utoipa`)

## Setup

Requires a Rust toolchain (edition 2024) and Playwright Chromium binaries for the scraper.

```bash
git clone https://github.com/Asujiro/fab-limited-free-api.git
cd fab-limited-free-api
cargo build --release
```

## Usage

Run the scraper to populate `fab.db`:

```bash
cargo run -p scraper
```

Start the API server:

```bash
cargo run -p api
```

The API listens on `127.0.0.1:3001` by default. You can override the bind address, database path, and optional extra Swagger UI specs via environment variables:

```bash
BIND_ADDR=127.0.0.1:3001 DATABASE_URL=sqlite:fab.db cargo run -p api
```

Optional: add other OpenAPI specs to the Swagger UI dropdown (comma-separated `Name=URL` pairs):

```bash
SWAGGER_EXTRA_URLS="Luna Games=/luna/openapi.json" cargo run -p api
```

## Endpoints

Swagger UI is available at `/swagger-ui` (OpenAPI spec at `/fab/openapi.json`).

- `GET /fab/assets` - returns all limited-time free assets
- `GET /fab/assets/{id}` - returns a single asset by ID (`404` if not found)

Example response:

```json
[
  {
    "id": "26d11592-c261-4c4f-be68-30f25f0d837d",
    "name": "Example Asset",
    "url": "https://www.fab.com/listings/26d11592-c261-4c4f-be68-30f25f0d837d",
    "description": "Example asset description"
  }
]
```

## License

[MIT](LICENSE)
