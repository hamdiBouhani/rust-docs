# Learning Path: Go to Rust

This path assumes you are already comfortable designing, testing, and
maintaining Go services. Spend your time on the parts that change how you reason
about a program, rather than relearning general programming concepts.

## Suggested sequence

### 1. Get productive with Cargo

Learn the basic project and test workflow:

```sh
cargo new hello-rust # Create a package with a starter binary.
cd hello-rust
cargo run            # Build and run the binary.
cargo test           # Run unit, integration, and documentation tests.
cargo fmt            # Format Rust source files.
cargo clippy         # Run Rust's common lint checks.
```

Know the roles of `Cargo.toml` (package metadata and dependencies), `src/main.rs`
(binary entry point), and `src/lib.rs` (library entry point). Rust modules and
files do not map one-to-one: a module can be declared inline or in another file.

**Go connection:** Cargo combines dependency management, builds, tests, and
workspace support that you may handle with several Go commands and files.

### 2. Learn ownership before writing larger programs

Study moves, borrowing, and mutability before trying to translate Go code
literally. Be able to explain why a value moved into a function cannot be used
afterward, and how borrowing lets a function inspect or modify a value without
taking ownership.

**Checkpoint:** Implement a function that counts words in a `&str` without
taking ownership of the input.

```rust
fn word_count(text: &str) -> usize {
    // The borrowed &str lets the caller keep using its original String.
    text.split_whitespace().count()
}

fn main() {
    let sentence = String::from("Rust feels different from Go");
    let count = word_count(&sentence);
    println!("{count} words: {sentence}"); // sentence is still available.
}
```

### 3. Replace nil and sentinel values with explicit types

Practice `Option<T>`, `Result<T, E>`, and enums. Model alternatives in the type
instead of relying on `nil`, magic values, or a loosely related set of fields.

**Checkpoint:** Parse a port number and report malformed input without
panicking.

```rust
fn parse_port(input: &str) -> Result<u16, std::num::ParseIntError> {
    // parse returns Ok(port) for a valid u16, or Err(error) for invalid input.
    input.parse::<u16>()
}

fn main() {
    match parse_port("8080") {
        Ok(port) => println!("listening on {port}"),
        Err(error) => eprintln!("invalid port: {error}"),
    }

    // Option represents a value that may be absent.
    let maybe_port = Some(8080);
    if let Some(port) = maybe_port {
        println!("configured port: {port}");
    }
}
```

### 4. Organize behavior with structs, enums, and traits

Use structs for data, enums for a fixed set of variants, and traits to describe
shared behavior. Learn `impl`, `match`, `pub`, and `use`.

**Checkpoint:** Define a small domain model and write a function generic over a
trait it needs.

```rust
struct Article {
    title: String,
}

trait Summary {
    fn summary(&self) -> String;
}

impl Summary for Article {
    fn summary(&self) -> String {
        format!("Article: {}", self.title)
    }
}

// Any type implementing Summary can be passed here.
fn print_summary(item: &impl Summary) {
    println!("{}", item.summary());
}

fn main() {
    let article = Article {
        title: String::from("Ownership in practice"),
    };
    print_summary(&article); // Borrow it; the caller retains ownership.
}
```

### 5. Get fluent with collections and iterators

Practice `Vec<T>`, `HashMap<K, V>`, slices, and iterator adapters such as
`map`, `filter`, and `collect`. Learn when an iterator borrows its input and
when it consumes it.

**Checkpoint:** Transform a list of records into a grouped summary without
unnecessary cloning.

```rust
fn doubled_evens(numbers: &[i32]) -> Vec<i32> {
    numbers
        .iter() // Borrow each number instead of consuming the input slice.
        .filter(|&&number| number % 2 == 0)
        .map(|&number| number * 2)
        .collect() // Collect the transformed values into a new Vec.
}

fn main() {
    let numbers = vec![1, 2, 3, 4];
    let result = doubled_evens(&numbers);
    println!("{result:?}"); // [4, 8]
    println!("{numbers:?}"); // The original vector is still usable.
}
```

### 6. Understand concurrency and async boundaries

Start with threads, `Arc`, `Mutex`, and channels. Then learn the async ecosystem:
`async`/`.await` describe asynchronous computations, while a runtime such as
Tokio or async-std schedules them.

**Checkpoint:** Share mutable state safely between threads, then compare that
design with message passing.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // Arc shares ownership across threads; Mutex permits one thread at a time
    // to mutate the counter.
    let counter = Arc::new(Mutex::new(0));
    let mut workers = Vec::new();

    for _ in 0..3 {
        let counter = Arc::clone(&counter); // Clone the shared handle, not the data.
        workers.push(thread::spawn(move || {
            let mut value = counter.lock().expect("counter lock was poisoned");
            *value += 1;
        }));
    }

    for worker in workers {
        worker.join().expect("worker thread panicked");
    }

    let value = counter.lock().expect("counter lock was poisoned");
    println!("counter: {value}");
}
```

### 7. Build something small end to end

Choose a CLI, log parser, or HTTP service you understand in Go and rebuild a
small version in Rust. Keep the scope narrow. Add tests, run `cargo fmt`,
`cargo clippy`, and `cargo test`, and pay attention to every ownership decision.

For example, test a small helper directly in the same file:

```rust
fn is_valid_port(port: u16) -> bool {
    port != 0 // Port zero asks the OS to choose a port, so reject it in this example.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_port_zero() {
        assert!(!is_valid_port(0));
        assert!(is_valid_port(8080));
    }
}
```

## Go-to-Rust map

| Go concept | Rust starting point | Important difference |
| --- | --- | --- |
| `string` | `String`, `&str` | `String` owns growable UTF-8 data; `&str` borrows a string slice. |
| `[]T` | `Vec<T>`, `&[T]` | A `Vec<T>` owns its elements; a slice borrows a contiguous range. |
| `map[K]V` | `HashMap<K, V>` | Ownership applies to keys and values; access often returns references. |
| `nil` / optional pointer | `Option<T>` | Absence is explicit and must be handled. |
| `(T, error)` | `Result<T, E>` | Errors are values; `?` propagates them through compatible functions. |
| interface | trait | Traits can be used statically with generics or dynamically behind `dyn`. |
| embedding | composition, traits | Rust has no implicit field promotion through embedding. |
| goroutine | thread or async task | Threads are OS threads; async tasks require a runtime. |
| channel | `std::sync::mpsc` or async channel | Channel APIs and concurrency models differ; choose based on the workload. |
| garbage collection | ownership and borrowing | Most cleanup is deterministic and checked at compile time. |

## How to study

- Compile small examples often. Compiler errors are part of the learning loop.
- When a value cannot be used, ask: was it moved, borrowed, or mutably borrowed?
- Avoid adding `.clone()` just to silence an error. First determine who should own
  the value and whether a reference is sufficient.
- Prefer standard-library types until you have a concrete reason to add a crate.
- Use the [Rust fundamentals guide](rust-fundamentals.md) when a familiar Go
  pattern feels awkward in Rust, or the [MCP examples](mcp-in-go-and-rust.md)
  when comparing SDK implementations.
