// Axum provides HTTP routing and JSON request/response types.
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
// SQLx supplies an asynchronous PostgreSQL connection pool and query helpers.
use sqlx::{postgres::PgPoolOptions, FromRow, PgPool};
// Serde converts Rust structs into JSON and JSON into Rust structs.
use serde::{Deserialize, Serialize};
use std::env;
use std::net::SocketAddr;

/// Shared state owned by the Axum server.
///
/// Axum clones this state for each request. `PgPool` is deliberately cheap to
/// clone because it represents a pool of database connections, not one socket.
#[derive(Clone)]
struct AppState {
    pool: PgPool,
}

/// Database record returned by the API.
///
/// `Serialize` allows Axum to turn this struct into JSON.
/// `FromRow` allows SQLx to map PostgreSQL columns into struct fields.
#[derive(Debug, Serialize, FromRow)]
struct User {
    id: i64,
    name: String,
    email: String,
}

/// Data accepted when creating or replacing a user.
///
/// `Deserialize` allows Axum to read JSON into this struct.
#[derive(Debug, Deserialize)]
struct UserInput {
    name: String,
    email: String,
}

/// Application errors are converted into HTTP responses.
enum ApiError {
    BadRequest(String),
    NotFound(String),
    Database(sqlx::Error),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        // Match the variant and return both a status code and a JSON-style body.
        match self {
            ApiError::BadRequest(message) => (StatusCode::BAD_REQUEST, message).into_response(),
            ApiError::NotFound(message) => (StatusCode::NOT_FOUND, message).into_response(),
            ApiError::Database(error) => {
                // Do not expose internal database details to API clients.
                eprintln!("Database error: {error}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal database error".to_string(),
                )
                    .into_response()
            }
        }
    }
}

/// Health endpoint used by Docker Compose and monitoring systems.
async fn health() -> &'static str {
    "ok"
}

/// Creates a user and stores it in PostgreSQL.
async fn create_user(
    State(state): State<AppState>,
    Json(input): Json<UserInput>,
) -> Result<(StatusCode, Json<User>), ApiError> {
    // Basic validation keeps invalid records out of the database.
    if input.name.trim().is_empty() || input.email.trim().is_empty() {
        return Err(ApiError::BadRequest(
            "Name and email must not be empty".to_string(),
        ));
    }

    // `RETURNING *` inserts and reads the generated record in one statement.
    let user = sqlx::query_as::<_, User>(
        "INSERT INTO users (name, email) VALUES ($1, $2) RETURNING id, name, email",
    )
    .bind(input.name.trim())
    .bind(input.email.trim())
    .fetch_one(&state.pool)
    .await
    .map_err(ApiError::Database)?;

    // 201 Created is the conventional response status for successful creation.
    Ok((StatusCode::CREATED, Json(user)))
}

/// Returns every user in ascending database ID order.
async fn list_users(State(state): State<AppState>) -> Result<Json<Vec<User>>, ApiError> {
    let users = sqlx::query_as::<_, User>("SELECT id, name, email FROM users ORDER BY id ASC")
        .fetch_all(&state.pool)
        .await
        .map_err(ApiError::Database)?;

    // Axum serializes the vector of `User` values as a JSON array.
    Ok(Json(users))
}

/// Reads one user by ID.
async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<User>, ApiError> {
    let user = sqlx::query_as::<_, User>("SELECT id, name, email FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.pool)
        .await
        .map_err(ApiError::Database)?
        .ok_or_else(|| ApiError::NotFound(format!("User {id} was not found")))?;

    Ok(Json(user))
}

/// Replaces a user's name and email.
async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<UserInput>,
) -> Result<Json<User>, ApiError> {
    if input.name.trim().is_empty() || input.email.trim().is_empty() {
        return Err(ApiError::BadRequest(
            "Name and email must not be empty".to_string(),
        ));
    }

    let user = sqlx::query_as::<_, User>(
        "UPDATE users SET name = $1, email = $2 WHERE id = $3 RETURNING id, name, email",
    )
    .bind(input.name.trim())
    .bind(input.email.trim())
    .bind(id)
    .fetch_optional(&state.pool)
    .await
    .map_err(ApiError::Database)?
    .ok_or_else(|| ApiError::NotFound(format!("User {id} was not found")))?;

    Ok(Json(user))
}

/// Deletes a user and responds with its former ID.
async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    // `DELETE ... RETURNING id` confirms whether a row was actually removed.
    let deleted = sqlx::query("DELETE FROM users WHERE id = $1 RETURNING id")
        .bind(id)
        .fetch_optional(&state.pool)
        .await
        .map_err(ApiError::Database)?;

    if deleted.is_some() {
        // 204 No Content means the operation succeeded but has no response body.
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound(format!("User {id} was not found")))
    }
}

#[tokio::main]
async fn main() {
    // Docker Compose supplies this environment variable; a local default is useful for development.
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@127.0.0.1:5432/rust_crud".to_string());

    // Create a bounded asynchronous pool instead of opening a connection per request.
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to PostgreSQL");

    // Run migrations when the API starts, keeping the database schema reproducible.
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Could not run database migrations");

    // Axum routes a method and path to a handler function.
    let app = Router::new()
        .route("/health", get(health))
        .route("/users", post(create_user).get(list_users))
        .route(
            "/users/:id",
            get(get_user).put(update_user).delete(delete_user),
        )
        .with_state(AppState { pool });

    // Read the bind address from the environment or use port 3000 locally.
    let bind_address = env::var("BIND_ADDRESS").unwrap_or_else(|_| "0.0.0.0:3000".to_string());
    let socket_address: SocketAddr = bind_address
        .parse()
        .expect("BIND_ADDRESS must use an address and port such as 0.0.0.0:3000");

    println!("Rust CRUD API listening on http://{socket_address}");

    // Bind the TCP listener and let Axum serve HTTP until the process stops.
    let listener = tokio::net::TcpListener::bind(socket_address)
        .await
        .expect("Could not bind the API port");
    axum::serve(listener, app)
        .await
        .expect("HTTP server stopped unexpectedly");
}
