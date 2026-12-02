# Rust CRUD API

A small Axum API demonstrating CRUD operations with PostgreSQL and Docker
Compose. The project is intentionally dependency-light and documents each Rust
concept close to the code.

## API endpoints

| Method | Path | Purpose |
| --- | --- | --- |
| GET | `/health` | Health check |
| POST | `/users` | Create a user (name, email, optional date of birth) |
| GET | `/users` | List users (paginated) |
| GET | `/users/:id` | Get one user |
| PUT | `/users/:id` | Replace a user's name, email, and date of birth |
| DELETE | `/users/:id` | Delete a user |

## Start with Docker Compose

```sh
docker compose up --build
```

Docker starts PostgreSQL and waits for it to pass the health check before
starting the Rust API. Open `http://localhost:3000/health`.

The API writes structured request logs to standard output, including the HTTP
method, path, status, and request duration. View them while running Compose:

```sh
docker compose logs -f api
```

Request spans are also exported to Jaeger using OTLP. Open the Jaeger UI at
`http://localhost:16686`, select the `rust-crud-api` service, and send a request
to the API to view its trace. Each request includes child `db.query` spans with
the PostgreSQL operation, query text, and duration; bound parameter values are
not recorded. Jaeger's local all-in-one container uses temporary in-memory
storage.

By default, the log level is `info`. Set `RUST_LOG` to change it. For example,
in PowerShell:

```powershell
$env:RUST_LOG = "debug"
docker compose up --build
```

For local execution, set `$env:RUST_LOG = "debug"` before `make run` in
PowerShell, or run `RUST_LOG=debug cargo run` in Bash. Database failures are
logged with details on the server while API responses keep internal details
private. Request bodies are not logged.

Stop and remove containers:

```sh
docker compose down
```

The PostgreSQL data remains in a named Docker volume after `down`. PostgreSQL
is published on host port `5433` to avoid a conflict with any existing local
PostgreSQL server.

## Test the API with curl

Start the API with Docker Compose as shown above. On Windows PowerShell, run
these commands with `curl.exe` (rather than PowerShell's `curl` alias). In
Bash, use `curl` instead of `curl.exe`. The `-i` option displays the HTTP
status and response headers along with the response body.

Health check:

```sh
curl.exe -i http://localhost:3000/health
```

Create a user:

```sh
curl.exe -i -X POST http://localhost:3000/users -H "Content-Type: application/json" -d '{"name":"Ada Lovelace","email":"ada@example.com","date_of_birth":"1815-12-10"}'
```

`date_of_birth` uses the `YYYY-MM-DD` format and may be omitted or set to
`null`. Save the `id` from the create response and replace `1` in the
read/update/delete examples below with that ID. Names and emails must be
unique; duplicate values return HTTP 409.

List users (10 per page by default):

```sh
curl.exe -i http://localhost:3000/users
```

Request a specific page and page size (`per_page` is limited to 100):

```sh
curl.exe -i "http://localhost:3000/users?page=2&per_page=5"
```

Get one user:

```sh
curl.exe -i http://localhost:3000/users/1
```

Replace a user's name, email, and date of birth:

```sh
curl.exe -i -X PUT http://localhost:3000/users/1 -H "Content-Type: application/json" -d '{"name":"Ada Byron","email":"ada.byron@example.com","date_of_birth":"1815-12-10"}'
```

Delete a user (a successful delete returns HTTP 204):

```sh
curl.exe -i -X DELETE http://localhost:3000/users/1
```

## Local commands

```sh
make fmt
make fmt-check
make lint
make test
make run
make up
make down
```

For local execution without Docker, install and start PostgreSQL, create the
`rust_crud` database, and set `DATABASE_URL` before running `make run`.
