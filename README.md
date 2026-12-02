# Rust for Experienced Go Developers

A practical Rust learning path for developers who already know Go well. The goal
is not to teach programming from scratch, but to explain Rust's ownership model,
types, error handling, and concurrency by relating them to familiar Go ideas.

## Start here

Start with the [guide for Go developers](docs/rust-for-go-developers.md) for
the recommended reading order, then follow the [learning path](docs/learning-path.md).

## Project map

- [Simple Rust basics project](rust-basics/): a commented runnable example
  covering variables, ownership, borrowing, collections, traits, errors, and
  threads.
- [Simple CRUD API](rust-crud-api/): an Axum and SQLx REST API for PostgreSQL,
  runnable locally or through Docker Compose.
- [Rust fundamentals](docs/rust-fundamentals.md): ownership, types, errors,
  traits, collections, and concurrency.
- [MCP in Go and Rust](docs/mcp-in-go-and-rust.md): parallel server examples,
  a comparison table, and explanations of the Rust crates.
- [Exercises](docs/exercises.md): small tasks for practicing the concepts.

You will need the standard Rust toolchain, including `rustup`, `rustc`, and
Cargo. Create a scratch project with:

```sh
cargo new rust-playground
cd rust-playground
cargo run
```

For official language and standard-library references, see the
[Rust Book](https://doc.rust-lang.org/book/),
[Rust by Example](https://doc.rust-lang.org/rust-by-example/), and
[standard library documentation](https://doc.rust-lang.org/std/).