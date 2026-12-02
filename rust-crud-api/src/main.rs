// Axum is the HTTP framework: its router connects paths to handlers, and its
// extractors read request data such as JSON bodies, path IDs, and query values.
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
// Chrono represents calendar dates without time zones, matching PostgreSQL's
// DATE type; its Serde support encodes them as YYYY-MM-DD in JSON.
use chrono::NaiveDate;
// SQLx provides the async PostgreSQL pool, typed row mapping, and migration
// runner used by the API.
use sqlx::{postgres::PgPoolOptions, FromRow, PgPool};
// Serde's derives let Axum's Json (using serde_json) encode and decode API data.
use serde::{Deserialize, Serialize};
// These standard-library modules read configuration and parse the server address.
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
    date_of_birth: Option<NaiveDate>,
}

/// Data accepted when creating or replacing a user.
///
/// `Deserialize` allows Axum to read JSON into this struct.
#[derive(Debug, Deserialize)]
struct UserInput {
    name: String,
    email: String,
    // Optional to keep the birth date from being required by existing clients.
    date_of_birth: Option<NaiveDate>,
}

#[derive(Debug, Deserialize)]
struct UserListQuery {
    page: Option<u64>,
    per_page: Option<u64>,
}

struct Pagination {
    page: u64,
    per_page: u64,
    limit: i64,
    offset: i64,
}

impl UserListQuery {
    fn pagination(&self) -> Result<Pagination, ApiError> {
        const DEFAULT_PAGE: u64 = 1;
        const DEFAULT_PER_PAGE: u64 = 10;
        const MAX_PER_PAGE: u64 = 100;

        let page = self.page.unwrap_or(DEFAULT_PAGE);
        let per_page = self.per_page.unwrap_or(DEFAULT_PER_PAGE);

        if page == 0 {
            return Err(ApiError::BadRequest(
                "Page must be greater than zero".to_string(),
            ));
        }

        if per_page == 0 || per_page > MAX_PER_PAGE {
            return Err(ApiError::BadRequest(format!(
                "per_page must be between 1 and {MAX_PER_PAGE}"
            )));
        }

        let offset = page
            .checked_sub(1)
            .and_then(|page_index| page_index.checked_mul(per_page))
            .and_then(|offset| i64::try_from(offset).ok())
            .ok_or_else(|| ApiError::BadRequest("Requested page is too large".to_string()))?;

        Ok(Pagination {
            page,
            per_page,
            limit: i64::try_from(per_page).expect("per_page is bounded"),
            offset,
        })
    }
}

#[derive(Debug, Serialize)]
struct PaginatedUsers {
    users: Vec<User>,
    page: u64,
    per_page: u64,
    total: i64,
    total_pages: i64,
}

/// Application errors are converted into HTTP responses.
#[derive(Debug)]
enum ApiError {
    BadRequest(String),
    Conflict(String),
    NotFound(String),
    Database(sqlx::Error),
}

impl ApiError {
    fn user_write(error: sqlx::Error) -> Self {
        if matches!(
            &error,
            sqlx::Error::Database(database_error)
                if database_error.code().as_deref() == Some("23505")
        ) {
            ApiError::Conflict("A user with that name or email already exists".to_string())
        } else {
            ApiError::Database(error)
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        // Match the variant and return both a status code and a JSON-style body.
        match self {
            ApiError::BadRequest(message) => (StatusCode::BAD_REQUEST, message).into_response(),
            ApiError::Conflict(message) => (StatusCode::CONFLICT, message).into_response(),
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

    // `RETURNING` inserts and reads the generated record in one statement.
    let user = sqlx::query_as::<_, User>(
        "INSERT INTO users (name, email, date_of_birth) VALUES ($1, $2, $3) \
         RETURNING id, name, email, date_of_birth",
    )
    .bind(input.name.trim())
    .bind(input.email.trim())
    .bind(input.date_of_birth)
    .fetch_one(&state.pool)
    .await
    .map_err(ApiError::user_write)?;

    // 201 Created is the conventional response status for successful creation.
    Ok((StatusCode::CREATED, Json(user)))
}

/// Returns one page of users in ascending database ID order.
async fn list_users(
    State(state): State<AppState>,
    Query(query): Query<UserListQuery>,
) -> Result<Json<PaginatedUsers>, ApiError> {
    let pagination = query.pagination()?;
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&state.pool)
        .await
        .map_err(ApiError::Database)?;

    let users = sqlx::query_as::<_, User>(
        "SELECT id, name, email, date_of_birth FROM users \
         ORDER BY id ASC LIMIT $1 OFFSET $2",
    )
    .bind(pagination.limit)
    .bind(pagination.offset)
    .fetch_all(&state.pool)
    .await
    .map_err(ApiError::Database)?;

    let per_page = i64::try_from(pagination.per_page).expect("per_page is bounded");
    let total_pages = total / per_page + i64::from(total % per_page != 0);

    Ok(Json(PaginatedUsers {
        users,
        page: pagination.page,
        per_page: pagination.per_page,
        total,
        total_pages,
    }))
}

/// Reads one user by ID.
async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<User>, ApiError> {
    let user =
        sqlx::query_as::<_, User>("SELECT id, name, email, date_of_birth FROM users WHERE id = $1")
            .bind(id)
            .fetch_optional(&state.pool)
            .await
            .map_err(ApiError::Database)?
            .ok_or_else(|| ApiError::NotFound(format!("User {id} was not found")))?;

    Ok(Json(user))
}

/// Replaces a user's name, email, and date of birth.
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
        "UPDATE users SET name = $1, email = $2, date_of_birth = $3 \
         WHERE id = $4 RETURNING id, name, email, date_of_birth",
    )
    .bind(input.name.trim())
    .bind(input.email.trim())
    .bind(input.date_of_birth)
    .bind(id)
    .fetch_optional(&state.pool)
    .await
    .map_err(ApiError::user_write)?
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

// Tokio supplies the async runtime that drives Axum and its TCP listener.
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

#[cfg(test)]
mod tests {
    use super::UserListQuery;

    #[test]
    fn pagination_uses_defaults() {
        let pagination = UserListQuery {
            page: None,
            per_page: None,
        }
        .pagination()
        .unwrap();

        assert_eq!(pagination.page, 1);
        assert_eq!(pagination.per_page, 10);
        assert_eq!(pagination.limit, 10);
        assert_eq!(pagination.offset, 0);
    }

    #[test]
    fn pagination_calculates_offset() {
        let pagination = UserListQuery {
            page: Some(3),
            per_page: Some(20),
        }
        .pagination()
        .unwrap();

        assert_eq!(pagination.limit, 20);
        assert_eq!(pagination.offset, 40);
    }

    #[test]
    fn pagination_rejects_invalid_values_and_overflow() {
        for query in [
            UserListQuery {
                page: Some(0),
                per_page: None,
            },
            UserListQuery {
                page: None,
                per_page: Some(0),
            },
            UserListQuery {
                page: None,
                per_page: Some(101),
            },
            UserListQuery {
                page: Some(u64::MAX),
                per_page: Some(100),
            },
        ] {
            assert!(query.pagination().is_err());
        }
    }
}
