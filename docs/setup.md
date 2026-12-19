# Setup and deployment

Select the store through the API process environment. Restart with the same paths or connection string to retain existing quotes.

| Variable | Setting |
| --- | --- |
| `KUOTES_STORE` | `json` (default), `sqlite` or `postgres` |
| `KUOTES_JSON_PATH` | JSON file, defaults to `quotes.json`. Create the parent directory first. |
| `KUOTES_DATABASE_URL` | SQLite URL such as `sqlite://.run/quotes.db?mode=rwc`, or a PostgreSQL URL. PostgreSQL requires an explicit URL. |
| `KUOTES_BIND` | Listen address, defaults to `127.0.0.1:3000` |
| `KUOTES_PUBLIC_URL` | Origin returned in download links, defaults to the HTTP origin derived from the bind address |
| `KUOTES_EDIT_TOKEN` | Optional bearer token. Supply it through the environment or a private deployment secret. |
| `KUOTES_CATEGORIES` | Comma-separated additional category choices. `political` is always available. |

For PostgreSQL, provision an empty database and a role permitted to create its quotes table. Startup creates that table if absent. Repeated startup retains rows. Keep the database port private. The initial schema uses the quote and author together as the primary key. `date_added` stores an ISO UTC date string across all three stores. Versioned migrations can be added when the schema changes.

When running behind a reverse proxy, set the public origin to its HTTPS URL. The service uses the configured URL for exports. Keep bearer tokens and database credentials in private configuration.

## Backup and restore

Stop the service before copying a JSON or SQLite store to back it up. Restore to a separate path and verify the collection before restarting with the restored copy. Use native PostgreSQL backup and restore tools for a PostgreSQL instance. The public JSON snapshot contains the five quote fields and can also serve as a portable archive.

## Container

Build from the repository root.

```sh
docker build -t kuotes -f apps/api/Dockerfile .
docker volume create kuotes-data
docker run --rm -p 127.0.0.1:3000:3000 \
  -e KUOTES_PUBLIC_URL=http://127.0.0.1:3000 \
  -v kuotes-data:/data kuotes
```

To use SQLite in the container, set `KUOTES_STORE=sqlite` and `KUOTES_DATABASE_URL=sqlite:///data/quotes.db?mode=rwc`. To use PostgreSQL, provide a reachable connection URL through private configuration. Check `/health` after startup.
