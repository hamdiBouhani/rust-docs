# Rust CRUD API

A small Axum API demonstrating CRUD operations with PostgreSQL and Docker
Compose. The project is intentionally dependency-light and documents each Rust
concept close to the code.

## API endpoints

| Method | Path | Purpose |
| --- | --- | --- |
| GET | `/health` | Health check |
| POST | `/users` | Create a user |
| GET | `/users` | List all users |
| GET | `/users/:id` | Get one user |
| PUT | `/users/:id` | Replace a user's name and email |
| DELETE | `/users/:id` | Delete a user |

## Start with Docker Compose

```sh
docker compose up --build
```

Docker starts PostgreSQL and waits for it to pass the health check before
starting the Rust API. Open `http://localhost:3000/health`.

Stop and remove containers:

```sh
docker compose down
```

The PostgreSQL data remains in a named Docker volume after `down`. PostgreSQL
is published on host port `5433` to avoid a conflict with any existing local
PostgreSQL server.

## Try CRUD requests

Create:

```sh
curl -X POST http://localhost:3000/users ^
  -H "Content-Type: application/json" ^
  -d "{\"name\":\"Ada Lovelace\",\"email\":\"ada@example.com\"}"
```

PowerShell also supports `Invoke-RestMethod`; in Bash, replace `^` with `\`.

List:

```sh
curl http://localhost:3000/users
```

Read:

```sh
curl http://localhost:3000/users/1
```

Update:

```sh
curl -X PUT http://localhost:3000/users/1 ^
  -H "Content-Type: application/json" ^
  -d "{\"name\":\"Ada Byron\",\"email\":\"ada.byron@example.com\"}"
```

Delete:

```sh
curl -X DELETE http://localhost:3000/users/1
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
