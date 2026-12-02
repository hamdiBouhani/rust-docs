# Build stage: compile the Rust binary in a Rust-enabled image.
FROM rust:1.100-slim AS builder

WORKDIR /app

# Copy manifests first so later builds can reuse Cargo's downloaded dependencies.
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations

# Compile a release binary for the Linux container.
RUN cargo build --release

# Runtime stage: keep the final image small and omit Rust build tools.
FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the compiled executable from the builder stage.
COPY --from=builder /app/target/release/rust-crud-api /app/rust-crud-api

# Document the container port even though Docker does not publish it automatically.
EXPOSE 3000

# Start the API process.
CMD ["/app/rust-crud-api"]
