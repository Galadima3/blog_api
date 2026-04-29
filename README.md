# Blog API

A RESTful blog API built with Rust, Axum, and PostgreSQL.

> 🗺️ Built as a solution to the [Blogging Platform API](https://roadmap.sh/projects/blogging-platform-api) project on [roadmap.sh](https://roadmap.sh).

## Tech Stack

- **[Axum](https://github.com/tokio-rs/axum)** — Web framework
- **[SQLx](https://github.com/launchbadge/sqlx)** — Async PostgreSQL driver with compile-time query checking
- **[Tokio](https://tokio.rs)** — Async runtime
- **[Serde](https://serde.rs)** — Serialization / deserialization
- **[Chrono](https://github.com/chronotope/chrono)** — Timestamp handling
- **[Anyhow](https://github.com/dtolnay/anyhow) / [Thiserror](https://github.com/dtolnay/thiserror)** — Error handling
- **[Dotenvy](https://github.com/allan2/dotenvy)** — Environment variable loading
- **[Tracing](https://github.com/tokio-rs/tracing)** — Structured logging

---

## Project Structure

```
src/
├── core/
│   ├── app_state.rs       # Shared application state (DB pool, JWT secret)
│   ├── config.rs          # Environment-based configuration
│   └── db.rs              # Database pool initialization
├── db.rs                  # SQL query functions (CRUD + search)
├── errors.rs              # AppError type with Axum IntoResponse impl
├── handler.rs             # Axum route handlers
├── model.rs               # Request/response structs
├── service.rs             # Business logic layer
└── main.rs                # App entry point and router setup
migrations/
└── TIMESTAMP_create_posts_table.sql
```

---

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs) (stable)
- [PostgreSQL](https://www.postgresql.org)
- [sqlx-cli](https://github.com/launchbadge/sqlx/tree/main/sqlx-cli)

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
JWT_SECRET=your-long-random-secret
HOST=127.0.0.1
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

The API will be available at `http://127.0.0.1:3000`.

---

## API Reference

### Health Check

| Method | Endpoint | Description       |
|--------|----------|-------------------|
| GET    | `/`      | Health check      |

### Posts

| Method | Endpoint          | Description              |
|--------|-------------------|--------------------------|
| POST   | `/posts`          | Create a new post        |
| GET    | `/posts`          | Fetch all posts          |
| GET    | `/posts/:id`      | Fetch a single post      |
| PUT    | `/posts/:id`      | Update a post            |
| DELETE | `/posts/:id`      | Delete a post            |
| GET    | `/posts/search`   | Search posts by term     |

### Request Body — `PostRequest`

```json
{
  "title": "My First Post",
  "content": "Hello, world!",
  "category": "Tech",
  "tags": ["rust", "backend"]
}
```

### Response Body — `PostResult`

```json
{
  "id": 1,
  "title": "My First Post",
  "content": "Hello, world!",
  "category": "Tech",
  "tags": ["rust", "backend"],
  "created_at": "2024-04-27T12:00:00Z",
  "updated_at": "2024-04-27T12:00:00Z"
}
```

### Search

```
GET /posts/search?term=rust
```

Searches across `title`, `content`, `category`, and `tags` (case-insensitive).

### Error Responses

All errors return a JSON body with an `error` field:

```json
{ "error": "Post not found" }
```

| Status | Meaning                        |
|--------|--------------------------------|
| 200    | OK                             |
| 201    | Created                        |
| 204    | Deleted successfully           |
| 404    | Post not found                 |
| 422    | Validation error               |
| 500    | Internal server error          |

---

## Database

Posts are stored in a single `posts` table:

```sql
CREATE TABLE posts (
    id          SERIAL PRIMARY KEY,
    title       TEXT        NOT NULL,
    content     TEXT        NOT NULL,
    category    TEXT        NOT NULL,
    tags        TEXT[]      NOT NULL DEFAULT '{}',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

`updated_at` is automatically maintained by a Postgres trigger on every `UPDATE`.

### Migration Commands

```bash
sqlx migrate run        # Apply pending migrations
sqlx migrate revert     # Roll back last migration
sqlx migrate info       # Show migration status
sqlx database reset     # Drop, recreate, and re-migrate
```

---

## Environment Variables

| Variable       | Required | Default     | Description                        |
|----------------|----------|-------------|------------------------------------|
| `DATABASE_URL` | Yes      | —           | PostgreSQL connection string       |
| `JWT_SECRET`   | Yes      | —           | Secret key for signing JWTs        |
| `HOST`         | No       | `127.0.0.1` | Address to bind the server to      |
| `PORT`         | No       | `3000`      | Port to listen on                  |

---

## Development

```bash
# Run with auto-reload (requires cargo-watch)
cargo install cargo-watch
cargo watch -x run

# Run tests
cargo test

# Check without building
cargo check

# Format code
cargo fmt

# Lint
cargo clippy
```

---

## Security Notes

- `JWT_SECRET` is wrapped in an opaque `JwtSecret` type — it cannot be logged or cloned accidentally
- The app database user should only have `SELECT`, `INSERT`, `UPDATE`, `DELETE` privileges — never superuser
- Never commit `.env` to version control — use `.env.example` with dummy values instead

---

## License

MIT