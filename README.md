# E-Library API

A small REST API built with Axum, SeaORM, PostgreSQL, JWT, and utoipa-axum.
The code is organized into domain, application, infrastructure, and HTTP layers.

## Run

1. Create a PostgreSQL database named `e_library`.
2. Copy `.env.example` to `.env` and set `DATABASE_URL` plus a random `JWT_SECRET`
   of at least 32 bytes.
3. Start the server with `cargo run`. Pending SeaORM migrations run automatically.
   The startup seeder inserts three sample books if their ISBNs are not present.
   To seed an initial account, set both `ADMIN_EMAIL` and `ADMIN_PASSWORD`.
   The account is created only if that email is not registered; its password
   is never reset on later starts.

Migration files live in `src/infrastructure/migrations/`; each migration has
reversible `up` and `down` operations.

## CORS and rate limiting

Set `CORS_ORIGINS` to a comma-separated list of allowed browser origins.
The default allows local origins on port 3000. CORS permits the API's
`GET`, `POST`, `PUT`, `DELETE`, and preflight `OPTIONS` methods, plus the
`Authorization` and `Content-Type` headers.

`RATE_LIMIT_REQUESTS_PER_MINUTE` configures the per-IP token bucket (default
`60` requests per minute). It allows an initial burst up to the configured
limit and replenishes one request at a time. The client IP is taken from the
direct peer connection; forwarded-IP headers are not trusted by default.
Rate-limited responses return `429 Too Many Requests` with `Retry-After`.

Interactive API documentation: <http://127.0.0.1:3000/swagger-ui>. The OpenAPI
document for v1 is available at `/api-docs/v1/openapi.json` and includes its
own title, description, version, endpoint tags, and JWT Bearer authentication
scheme.

Routes are grouped in `src/interfaces/http/routes.rs`: `/api/v1` and `/api/v2`
each contain `/auth` and `/books` subgroups. Handler paths are relative to
their subgroup, for example `/login` becomes `/api/v1/auth/login` or
`/api/v2/auth/login`. Each version has its own router and OpenAPI document,
so the versions can evolve independently.

## Authentication

Register or log in to receive a one-hour JWT:

```http
POST /api/v1/auth/register
Content-Type: application/json

{"email":"reader@example.com","password":"correct-horse"}
```

Both v1 and v2 currently expose the same functionality; use `/api/v1/...` or
`/api/v2/...` as the prefix. Their OpenAPI documents are independently available
at `/api-docs/v1/openapi.json` and `/api-docs/v2/openapi.json`, and both can be
selected in Swagger UI.

Send the token as `Authorization: Bearer <token>` for every `/api/v1/books` or
`/api/v2/books` route.
Without both admin variables, no account is seeded; register an account to obtain a token.

## Book endpoints

All book routes require a valid JWT.

| Method | Path | Purpose |
| --- | --- | --- |
| GET | `/api/v1/books` | List books |
| GET | `/api/v1/books/{id}` | Get a book |
| POST | `/api/v1/books` | Create a book |
| PUT | `/api/v1/books/{id}` | Replace a book |
| DELETE | `/api/v1/books/{id}` | Delete a book |

The v2 equivalents use the `/api/v2/books` prefix.

Book request example:

```json
{
  "title": "Domain-Driven Design",
  "author": "Eric Evans",
  "description": "Tackling complexity in the heart of software",
  "isbn": "9780321125217"
}
```
