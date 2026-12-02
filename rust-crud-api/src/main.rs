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
// OpenTelemetry defines the trace API, OTLP exporter, and SDK provider. The
// tracing bridge below adapts the API's tracing spans to OpenTelemetry spans.
use opentelemetry::trace::TracerProvider as _;
use opentelemetry_otlp::{Protocol, SpanExporter, WithExportConfig};
use opentelemetry_sdk::{trace::SdkTracerProvider, Resource};
// SQLx provides the async PostgreSQL pool, typed row mapping, and migration
// runner used by the API.
use sqlx::{postgres::PgPoolOptions, FromRow, PgPool};
// Serde's derives let Axum's Json (using serde_json) encode and decode API data.
use serde::{Deserialize, Serialize};
// Tower HTTP emits request/response traces; tracing defines events and
// tracing-subscriber configures their output and the RUST_LOG filter.
use tower_http::trace::{DefaultMakeSpan, DefaultOnRequest, DefaultOnResponse, TraceLayer};
use tracing::{Instrument, Level};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};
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
                tracing::error!(error = %error, "Database operation failed");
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

/// Creates a child span for a parameterized PostgreSQL query.
///
/// The SQL text contains placeholders only, so bound user values are not recorded.
fn database_query_span(operation: &'static str, statement: &'static str) -> tracing::Span {
    tracing::info_span!(
        "db.query",
        "db.system.name" = "postgresql",
        "db.operation.name" = operation,
        "db.query.text" = statement,
    )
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
    const QUERY: &str = "INSERT INTO users (name, email, date_of_birth) \
                         VALUES ($1, $2, $3) \
                         RETURNING id, name, email, date_of_birth";
    let user = sqlx::query_as::<_, User>(QUERY)
        .bind(input.name.trim())
        .bind(input.email.trim())
        .bind(input.date_of_birth)
        .fetch_one(&state.pool)
        .instrument(database_query_span("INSERT", QUERY))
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
    const COUNT_QUERY: &str = "SELECT COUNT(*) FROM users";
    let total: i64 = sqlx::query_scalar(COUNT_QUERY)
        .fetch_one(&state.pool)
        .instrument(database_query_span("SELECT", COUNT_QUERY))
        .await
        .map_err(ApiError::Database)?;

    const USERS_QUERY: &str = "SELECT id, name, email, date_of_birth FROM users \
                               ORDER BY id ASC LIMIT $1 OFFSET $2";
    let users = sqlx::query_as::<_, User>(USERS_QUERY)
        .bind(pagination.limit)
        .bind(pagination.offset)
        .fetch_all(&state.pool)
        .instrument(database_query_span("SELECT", USERS_QUERY))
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
    const QUERY: &str = "SELECT id, name, email, date_of_birth FROM users WHERE id = $1";
    let user = sqlx::query_as::<_, User>(QUERY)
        .bind(id)
        .fetch_optional(&state.pool)
        .instrument(database_query_span("SELECT", QUERY))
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

    const QUERY: &str = "UPDATE users SET name = $1, email = $2, date_of_birth = $3 \
                         WHERE id = $4 RETURNING id, name, email, date_of_birth";
    let user = sqlx::query_as::<_, User>(QUERY)
        .bind(input.name.trim())
        .bind(input.email.trim())
        .bind(input.date_of_birth)
        .bind(id)
        .fetch_optional(&state.pool)
        .instrument(database_query_span("UPDATE", QUERY))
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
    const QUERY: &str = "DELETE FROM users WHERE id = $1 RETURNING id";
    let deleted = sqlx::query(QUERY)
        .bind(id)
        .fetch_optional(&state.pool)
        .instrument(database_query_span("DELETE", QUERY))
        .await
        .map_err(ApiError::Database)?;

    if deleted.is_some() {
        // 204 No Content means the operation succeeded but has no response body.
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound(format!("User {id} was not found")))
    }
}

/// Configures local log output and exports OpenTelemetry spans to Jaeger.
fn init_tracing() -> Result<SdkTracerProvider, Box<dyn std::error::Error + Send + Sync>> {
    // RUST_LOG sets the minimum level captured by the subscriber. If unset, INFO
    // keeps request spans and errors while avoiding more verbose debug events.
    let filter = match env::var("RUST_LOG") {
        Ok(filter) => EnvFilter::try_new(filter)?,
        Err(env::VarError::NotPresent) => EnvFilter::new("info"),
        Err(error) => return Err(Box::new(error)),
    };

    // Use OTLP over HTTP/protobuf. The exporter reads
    // OTEL_EXPORTER_OTLP_ENDPOINT: Compose points it at Jaeger, while a local
    // run defaults to localhost:4318. OTLP adds the traces request path.
    let exporter = SpanExporter::builder()
        .with_http()
        .with_protocol(Protocol::HttpBinary)
        .build()?;

    // A resource describes the emitting application; Jaeger uses service.name
    // to group and search this API's spans.
    let tracer_provider = SdkTracerProvider::builder()
        .with_resource(
            Resource::builder()
                .with_service_name("rust-crud-api")
                .build(),
        )
        // Buffer completed spans and send them in batches to reduce network overhead.
        .with_batch_exporter(exporter)
        .build();
    // Register the provider globally so other OpenTelemetry-aware libraries can reuse it.
    opentelemetry::global::set_tracer_provider(tracer_provider.clone());

    // This bridge converts tracing spans into OpenTelemetry spans using the
    // provider above; the formatter still writes readable logs to stdout.
    let telemetry =
        tracing_opentelemetry::layer().with_tracer(tracer_provider.tracer("rust-crud-api"));
    tracing_subscriber::registry()
        // Apply the same level filter before either output layer receives events.
        .with(filter)
        .with(tracing_subscriber::fmt::layer())
        .with(telemetry)
        .try_init()?;

    Ok(tracer_provider)
}

/// Waits for a shutdown signal so the server can finish requests and flush traces.
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Could not install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("Could not install termination signal handler")
            .recv()
            .await;
    };

    #[cfg(unix)]
    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    #[cfg(not(unix))]
    ctrl_c.await;

    tracing::info!("Shutdown signal received");
}

// Tokio supplies the async runtime that drives Axum and its TCP listener.
#[tokio::main]
async fn main() {
    let tracer_provider = init_tracing().expect("Could not initialize tracing");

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
        // Start one span per HTTP request, including method, URI, and HTTP version.
        // The callbacks log request/response events and response latency inside
        // that span, which the OpenTelemetry layer exports to Jaeger.
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_request(DefaultOnRequest::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .with_state(AppState { pool });

    // Read the bind address from the environment or use port 3000 locally.
    let bind_address = env::var("BIND_ADDRESS").unwrap_or_else(|_| "0.0.0.0:3000".to_string());
    let socket_address: SocketAddr = bind_address
        .parse()
        .expect("BIND_ADDRESS must use an address and port such as 0.0.0.0:3000");

    tracing::info!(%socket_address, "Rust CRUD API listening");

    // Bind the TCP listener and let Axum serve HTTP until the process stops.
    let listener = tokio::net::TcpListener::bind(socket_address)
        .await
        .expect("Could not bind the API port");
    let server_result = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await;

    // Flush queued spans to Jaeger before the provider and exporter are dropped.
    let shutdown_result = tracer_provider.shutdown();
    server_result.expect("HTTP server stopped unexpectedly");
    shutdown_result.expect("Could not shut down the tracing provider");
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
