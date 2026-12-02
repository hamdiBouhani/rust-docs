# Rust Basics

This small Cargo project introduces Rust without external dependencies. It uses
short examples and heavily commented source code, with unit tests to verify the
library functions.

## Run it

```sh
cd rust-basics
cargo run
```

## Test it

```sh
cargo test
```

## Format and lint it

```sh
cargo fmt
cargo clippy
```

## Use the Makefile

The project includes a `Makefile` for common commands:

```sh
make run        # Run the example
make fmt        # Format the Rust source code
make fmt-check  # Check formatting without changing files
make check      # Type-check the project
make lint       # Check formatting and run Clippy strictly
make test       # Run unit and documentation tests
make build      # Build the project
make clean      # Remove generated build files
make all        # Run formatting, type-check, lint, and test checks
```

## Concepts covered

1. Immutable and mutable variables
2. Arrays, tuples, slices, and explicit types
3. `String` ownership and `&str` borrowing
4. Functions and integer types
5. `Result<T, E>` for fallible operations
6. `Option<T>` for values that may be absent
7. Structs, methods, and traits
8. Enums and exhaustive `match` expressions
9. `Vec<T>` collections
10. `HashMap<K, V>` collections
11. `HashSet<T>` for unique values
12. `BTreeMap<K, V>` for sorted key/value pairs
13. `VecDeque<T>` for double-ended queues
14. Lazy iterator pipelines
15. Threads and message passing

Read [src/main.rs](src/main.rs) first for the complete executable example.
Read [src/lib.rs](src/lib.rs) for reusable functions, types, and unit tests.
