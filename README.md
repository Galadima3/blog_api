# Blog API

A RESTful blog API built with **Rust**, **Axum**, and **PostgreSQL**.

> 🗺️ Built as a solution to the [Blogging Platform API](https://roadmap.sh/projects/blogging-platform-api) project on [roadmap.sh](https://roadmap.sh).

---

## Tech Stack

| Category | Crate | Purpose |
|----------|-------|---------|
| Web framework | [Axum](https://github.com/tokio-rs/axum) 0.8 | HTTP routing, middleware, state management |
| Async runtime | [Tokio](https://tokio.rs) | Async I/O and task scheduling |
| Database driver | [SQLx](https://github.com/launchbadge/sqlx) 0.8 | Async PostgreSQL driver with compile-time query checking & migrations |
| Serialization | [Serde](https://serde.rs) / [Serde JSON](https://github.com/serde-rs/json) | Request/response (de)serialization |
| Timestamps | [Chrono](https://github.com/chronotope/chrono) 0.4 | `DateTime<Utc>` handling |
| Error handling | [Anyhow](https://github.com/dtolnay/anyhow) / [Thiserror](https://github.com/dtolnay/thiserror) | Contextual error propagation & typed error enums |
| Environment | [Dotenvy](https://github.com/allan2/dotenvy) | `.env` file loading |

---

## Project Structure

```
blog_api/
├── Cargo.toml
├── .env                          # Environment variables (not tracked)
├── migrations/
│   └── 20260427134140_create_posts_table.sql
└── src/
    ├── main.rs                   # Entry point, router setup, server bootstrap
    ├── core.rs                   # Module re-exports for the core sub-modules
    ├── core/
    │   ├── app_state.rs          # Shared application state (PgPool)
    │   ├── config.rs             # Environment-based configuration
    │   ├── db.rs                 # Database pool initialization & migration runner
    │   └── error.rs              # AppError enum with Axum IntoResponse impl
    ├── handler.rs                # Axum route handlers (thin HTTP layer)
    ├── model.rs                  # Request (PostRequest) / response (PostResult) structs
    ├── repository.rs             # Raw SQL queries (CRUD + search)
    └── service.rs                # Business logic & validation layer
```

### Layer Responsibilities

| Layer | File | Role |
|-------|------|------|
| **Router** | [`main.rs`](src/main.rs) | Defines routes, nests `/posts`, binds TCP listener |
| **Handler** | [`handler.rs`](src/handler.rs) | Extracts request data, delegates to service, returns HTTP response |
| **Service** | [`service.rs`](src/service.rs) | Validates input, orchestrates business rules, maps errors |
| **Repository** | [`repository.rs`](src/repository.rs) | Executes raw SQL via SQLx, returns domain types |
| **Model** | [`model.rs`](src/model.rs) | Defines `PostRequest` (input) and `PostResult` (output) |
| **Core** | [`core/`](src/core/) | Shared infrastructure: config, DB pool, error types, app state |

---

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs) (edition 2024, stable toolchain)
- [PostgreSQL](https://www.postgresql.org) 14+
- [sqlx-cli](https://github.com/launchbadge/sqlx/tree/main/sqlx-cli) — for database migrations

```bash
cargo install sqlx-cli --no-default-features --features postgres
```

### Setup

1. **Clone the repository**

```bash
git clone https://github.com/your-username/blog-api.git
cd blog-api
```

2. **Configure environment variables**

```bash
cp .env.example .env
```

Edit `.env` with your values:

```env
DATABASE_URL=postgres://myapp_user:password@localhost:5432/mydb
HOST=0.0.0.0
PORT=3000
```

3. **Create the database and run migrations**

```bash
sqlx database create
sqlx migrate run
```

4. **Run the server**

```bash
cargo run
```

The API will be available at `http://localhost:3000`.

---

## API Reference

### Health Check

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET`  | `/`      | Returns `"Hello World"` — confirms the server is running |

### Posts

| Method | Endpoint              | Description              | Status Codes               |
|--------|-----------------------|--------------------------|----------------------------|
| `POST` | `/posts`              | Create a new post        | `201` Created / `422` / `500` |
| `GET`  | `/posts`              | Fetch all posts          | `200` OK                   |
| `GET`  | `/posts/{id}`         | Fetch a single post      | `200` OK / `404`           |
| `PUT`  | `/posts/{id}`         | Update a post            | `200` OK / `404` / `422`   |
| `DELETE` | `/posts/{id}`       | Delete a post            | `204` No Content / `404`   |
| `GET`  | `/posts/search?term=` | Search posts by term     | `200` OK / `422`           |

> **Note:** Path parameters use `{id}` syntax (Axum 0.8 style), not `:id`.

### Request Body — `PostRequest`

```json
{
  "title": "My First Post",
  "content": "Hello, world!",
  "category": "Tech",
  "tags": ["rust", "backend"]
}
```

All fields are required. `tags` must be a non-empty array of strings.

### Response Body — `PostResult`

```json
{
  "id": 1,
  "title": "My First Post",
  "content": "Hello, world!",
  "category": "Tech",
  "tags": ["rust", "backend"],
  "created_at": "2026-04-27T12:00:00Z",
  "updated_at": "2026-04-27T12:00:00Z"
}
```

### Search

```
GET /posts/search?term=rust
```

Searches case-insensitively across `title`, `content`, `category`, and checks if `term` matches any element in the `tags` array. Results are ordered by `created_at DESC`.

### Error Responses

All errors return a JSON body with an `error` field:

```json
{ "error": "Post not found" }
```

| Status | Code | Meaning |
|--------|------|---------|
| `200`  | OK | Request succeeded |
| `201`  | Created | Post created successfully |
| `204`  | No Content | Post deleted successfully |
| `404`  | Not Found | Post with the given ID does not exist |
| `422`  | Unprocessable Entity | Validation error (e.g., empty title/content, empty search term) |
| `500`  | Internal Server Error | Database or unexpected server error |

---

## Database

### Schema

Posts are stored in a single `posts` table:

```sql
CREATE TABLE posts (
    id          SERIAL       PRIMARY KEY,
    title       TEXT         NOT NULL,
    content     TEXT         NOT NULL,
    category    TEXT         NOT NULL,
    tags        TEXT[]       NOT NULL DEFAULT '{}',
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
```

### Automatic `updated_at` Trigger

A Postgres trigger function automatically updates `updated_at` on every row `UPDATE`:

```sql
CREATE OR REPLACE FUNCTION update_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER posts_updated_at
    BEFORE UPDATE ON posts
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at();
```

### Connection Pool Configuration

The pool is configured in [`src/core/db.rs`](src/core/db.rs) with the following defaults:

| Setting | Value | Description |
|---------|-------|-------------|
| `max_connections` | 10 | Maximum concurrent connections |
| `min_connections` | 2 | Minimum idle connections maintained |
| `acquire_timeout` | 5s | Max time to wait for a connection |
| `idle_timeout` | 600s | Close connections idle longer than this |
| `max_lifetime` | 1800s | Maximum connection lifetime |

### Migration Commands

```bash
sqlx migrate run        # Apply pending migrations
sqlx migrate revert     # Roll back the last migration
sqlx migrate info       # Show migration status
sqlx database reset     # Drop, recreate, and re-migrate
```

---

## Environment Variables

| Variable | Required | Default | Description |
|----------|----------|---------|-------------|
| `DATABASE_URL` | Yes | — | PostgreSQL connection string (e.g., `postgres://user:pass@host:5432/db`) |
| `HOST` | No | `0.0.0.0` | IP address to bind the server to |
| `PORT` | No | `3000` | Port to listen on |

---

## Development

### Running with auto-reload

```bash
cargo install cargo-watch
cargo watch -x run
```

### Running tests

```bash
cargo test
```

---

## License

This project is open source and available under the [MIT License](LICENSE).
