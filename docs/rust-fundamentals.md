# Rust Fundamentals for Go Developers

Rust will feel familiar in its emphasis on explicitness, static types, and
straightforward control flow. The largest adjustment is that Rust makes
ownership and aliasing part of the type system. This guide focuses on that
difference and on the Go patterns it affects. For the recommended order, see
the [learning path](learning-path.md); for MCP-specific code, see
[MCP in Go and Rust](mcp-in-go-and-rust.md).

## A small syntax comparison

Go:

```go
func Double(n int) int {
    return n * 2
}
```

Rust:

```rust
fn double(n: i32) -> i32 {
    n * 2
}
```

Rust uses `fn`, puts the return type after `->`, and uses a semicolon to turn an
expression into a statement. The final expression in a block is returned
without `return` or a semicolon.

```rust
fn is_even(n: i32) -> bool {
    n % 2 == 0
}
```

Common integer types include `i32`, `i64`, `u32`, and `usize`. Unlike Go's
machine-sized `int`, Rust code often chooses a specific width when the range or
representation matters.

## Ownership is the main new mental model

Go values remain usable according to Go's value, pointer, and garbage-collection
rules. In Rust, a non-`Copy` value has one owner. Assigning it to another
variable or passing it by value generally **moves** it:

```rust
let name = String::from("Ada");
let greeting_name = name;
// `name` can no longer be used here; its String was moved.
```

Some small types, such as integers and booleans, implement `Copy`; using them
does not invalidate the original variable. `String` and `Vec<T>` are not `Copy`.

A function that accepts a `String` by value takes ownership:

```rust
fn print_name(name: String) {
    println!("{name}");
}
```

If a function only needs to read a value, borrow it:

```rust
fn print_name(name: &str) {
    println!("{name}");
}

let name = String::from("Ada");
print_name(&name);
println!("{name}"); // still valid
```

`&str` is a borrowed string slice. It can refer to string data owned by a
`String` or to a string literal. Use `&String` only when you specifically need a
reference to a `String`; `&str` is usually the more flexible input type.

For mutation through a borrow, the reference and the binding must both be
mutable:

```rust
fn add_suffix(text: &mut String) {
    text.push('!');
}

let mut message = String::from("hello");
add_suffix(&mut message);
```

Rust prevents having a mutable reference while other references to the same
data are in use. This rule prevents many data races and iterator invalidation
bugs before the program runs. A useful starting rule is: **many readers or one
writer at a time**.

### Strings and collections

- `String` owns growable UTF-8 text; `&str` borrows text.
- `Vec<T>` owns a growable sequence; `&[T]` borrows a sequence.
- `HashMap<K, V>` owns its keys and values unless they are themselves references.

Go strings can be indexed by byte too, but Rust makes UTF-8 explicit: indexing a
`String` by an integer is not supported because an index may fall inside a
multi-byte character. Use `.chars()` for Unicode scalar values or `.bytes()` for
bytes.

## Absence and errors are values

Rust does not use a nullable value for every optional result. `Option<T>` is
either `Some(T)` or `None`:

```rust
fn first_word(text: &str) -> Option<&str> {
    text.split_whitespace().next()
}

match first_word("hello rust") {
    Some(word) => println!("{word}"),
    None => println!("there was no word"),
}
```

This resembles Go's `value, ok` map lookup, but `Option` is a general type and
`match` must account for its alternatives. `if let Some(value) = ...` is useful
when only one case matters.

Fallible operations usually return `Result<T, E>`, equivalent in spirit to Go's
`(T, error)` but represented as one enum:

```rust
use std::fs;
use std::io;

fn read_config(path: &str) -> Result<String, io::Error> {
    let contents = fs::read_to_string(path)?;
    Ok(contents)
}
```

`?` returns an error early, converting it when the function's error type
supports that conversion. `Ok(value)` and `Err(error)` are the two `Result`
variants. Use `match` when you need to handle an error locally. Use `unwrap()`
or `expect()` only when failure is genuinely impossible or intentionally fatal;
they panic rather than return an error to the caller.

**Go comparison:** Rust's `?` is similar to checking `if err != nil` and
returning the error, but it does not erase error types. An application may use
an error-handling crate for convenient context, while libraries often define
their own error enums.

## Enums and pattern matching

Rust enums can carry different data in each variant. This makes them useful for
states that are often represented in Go with an interface plus concrete types,
or a struct with a discriminator and several optional fields.

```rust
enum Request {
    Get { path: String },
    Put { path: String, body: Vec<u8> },
}

fn describe(request: &Request) -> &str {
    match request {
        Request::Get { .. } => "GET",
        Request::Put { .. } => "PUT",
    }
}
```

`match` is exhaustive: every possible variant must be handled, or covered by a
wildcard arm. This makes adding a new variant visible at call sites that need to
respond to it.

## Structs, traits, and generics

Go interfaces are satisfied implicitly. Rust traits also describe behavior, but
the trait must be implemented explicitly:

```rust
trait Summary {
    fn summary(&self) -> String;
}

struct Article {
    title: String,
}

impl Summary for Article {
    fn summary(&self) -> String {
        format!("Article: {}", self.title)
    }
}
```

A generic function can accept any type implementing a trait:

```rust
fn print_summary(item: &impl Summary) {
    println!("{}", item.summary());
}
```

The longer equivalent uses a trait bound: `fn print_summary<T: Summary>(item:
&T)`. This is statically dispatched by default. For runtime polymorphism, use a
trait object such as `&dyn Summary`; this has different layout and dispatch
tradeoffs.

Rust has no inheritance or Go-style embedding. Compose structs and implement
traits for shared behavior.

## Lifetimes: describe relationships, not durations

References cannot outlive the data they point to. The compiler usually infers
lifetimes. You only write lifetime parameters when a function's signature needs
to explain how its returned reference relates to its inputs:

```rust
fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() { left } else { right }
}
```

`'a` does not extend the lifetime of either string. It states that the returned
reference is valid only for a lifetime shared by the inputs. If a function can
return owned data instead, returning a `String` may make the relationship
simpler.

## Iterators and collection transformations

Rust iterators are lazy until consumed by an operation such as `collect`,
`sum`, or a `for` loop:

```rust
let numbers = vec![1, 2, 3, 4];
let doubled: Vec<i32> = numbers
    .iter()
    .map(|number| number * 2)
    .collect();
```

`.iter()` borrows each element. `.into_iter()` consumes the collection and
yields owned elements. `.iter_mut()` yields mutable references. Recognizing
which one is used often explains ownership errors in collection pipelines.

## Concurrency: make sharing explicit

Go makes it easy to start goroutines, but shared-memory correctness still
requires care. Rust's type system checks that data shared across threads is
safe.

- Use `std::thread::spawn` for OS threads.
- Use channels to send messages between threads.
- Use `Arc<T>` for shared ownership across threads.
- Use `Mutex<T>` when shared mutable access is needed.
- `Arc<Mutex<T>>` is a common combination; the mutex guard controls access.

Rust's standard `std::sync::mpsc` channel is suitable for basic message passing.
For async applications, use the channel types provided by the chosen async
runtime when appropriate.

Rust `async` functions produce futures; they do not start executing on their own.
An async runtime is needed to poll and schedule those futures. This differs from
Go, where the runtime and scheduler are built into the language implementation.

## A reliable debugging loop

When the compiler reports an ownership or type error:

1. Find the exact type: is this an owned value, `&T`, or `&mut T`?
2. Identify who should own the value after this operation.
3. If ownership should remain with the caller, borrow it.
4. If both sides need ownership, decide whether cloning is semantically right,
   or redesign to share/transfer the value.
5. If returning a reference, make sure the referenced data outlives that
   reference.

Do not treat `.clone()` as the universal fix. It may be correct, but it can also
hide a design that should use borrowing or ownership transfer.
