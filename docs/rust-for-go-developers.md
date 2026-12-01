# Rust for Go Developers

Rust will feel familiar in its emphasis on explicitness, static types, and
straightforward control flow. The largest adjustment is that Rust makes
ownership and aliasing part of the type system. This guide focuses on that
difference and on the Go patterns it affects.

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

## MCP example: one tool server in Go and Rust

The Model Context Protocol (MCP) lets an AI client discover and call tools
provided by a server. These examples expose the same `greet` tool: it accepts a
person's name and returns a greeting. Both use the official language SDKs and
stdio transport, which is commonly used when an MCP client launches a server as
a child process.

### Go

In a Go module, add the official SDK:

```sh
go get github.com/modelcontextprotocol/go-sdk/mcp
```

```go
package main

import (
	"context"
	"log"

	"github.com/modelcontextprotocol/go-sdk/mcp"
)

// Struct fields and their tags define the tool's JSON input and output.
type GreetInput struct {
	Name string `json:"name" jsonschema:"the name of the person to greet"`
}

type GreetOutput struct {
	Message string `json:"message" jsonschema:"a greeting for the person"`
}

// The SDK uses the typed input/output to expose the tool schema to MCP clients.
func Greet(
	_ context.Context,
	_ *mcp.CallToolRequest,
	input GreetInput,
) (*mcp.CallToolResult, GreetOutput, error) {
	return nil, GreetOutput{Message: "Hello, " + input.Name + "!"}, nil
}

func main() {
	server := mcp.NewServer(
		&mcp.Implementation{Name: "greeting-server", Version: "1.0.0"},
		nil,
	)
	mcp.AddTool(server, &mcp.Tool{
		Name:        "greet",
		Description: "Greet a person by name",
	}, Greet)

	// MCP messages use stdin/stdout; keep diagnostic logging on stderr.
	if err := server.Run(context.Background(), &mcp.StdioTransport{}); err != nil {
		log.Fatal(err)
	}
}
```

### Rust

In a Cargo project, add RMCP and Tokio. The `transport-io` feature enables the
stdio transport:

```sh
cargo add rmcp --features server,transport-io
cargo add tokio --features macros,rt-multi-thread
cargo add serde --features derive
```

```rust
use rmcp::{
    handler::server::wrapper::Parameters, schemars, tool, tool_router, ServiceExt,
    transport::stdio,
};

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
struct GreetInput {
    /// Name of the person to greet.
    name: String,
}

#[derive(Clone)]
struct GreetingServer;

#[tool_router(server_handler)]
impl GreetingServer {
    #[tool(description = "Greet a person by name")]
    fn greet(&self, Parameters(input): Parameters<GreetInput>) -> String {
        // Returning a String sends a text result to the MCP client.
        format!("Hello, {}!", input.name)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Serve MCP over stdin/stdout; the client normally launches this process.
    let service = GreetingServer.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
```

### Go and Rust implementation differences

| Concern | Go implementation | Rust implementation |
| --- | --- | --- |
| Dependencies | `go get github.com/modelcontextprotocol/go-sdk/mcp` | Add `rmcp` with `server,transport-io`, plus Tokio and Serde. |
| Tool input schema | A Go struct uses `json` and `jsonschema` field tags. | A struct derives `Deserialize` and `JsonSchema`; field docs describe the schema. |
| Handler | A function receives `context.Context`, the MCP request, and typed input; it returns result, typed output, and error. | A method receives `Parameters<GreetInput>` and returns a `String` as text content. |
| Tool registration | `mcp.AddTool` registers the name, description, and handler. | `#[tool]` and `#[tool_router(server_handler)]` generate the registration. |
| Server startup | `server.Run` runs the server until the client disconnects. | `serve(stdio()).await` starts the service; `waiting().await` waits for shutdown. |
| Async and errors | The example uses a synchronous handler and checks the `error` returned by `Run`. | Tokio runs the async entry point; `?` propagates startup or shutdown errors. |
| Transport | `mcp.StdioTransport` reads and writes MCP messages on standard input/output. | `transport::stdio()` provides the same stdio transport. |

### Rust libraries used by the MCP example

The Go example uses one SDK package. The Rust example separates MCP support,
async runtime, JSON deserialization, and schema generation into crates:

| Crate | What it does | Where it appears |
| --- | --- | --- |
| `rmcp` | Official Rust MCP SDK; handles MCP messages, stdio transport, and tool registration. | `#[tool]`, `#[tool_router]`, and `serve(stdio())` |
| `tokio` | Async runtime that runs futures and provides the `#[tokio::main]` entry point. | `async fn main` and `.await` |
| `serde` | Serialization framework; its `Deserialize` derive turns incoming JSON arguments into a Rust struct. | `#[derive(serde::Deserialize)]` |
| `schemars` | Generates a JSON Schema from Rust types so the MCP client knows the tool's input shape. | `#[derive(schemars::JsonSchema)]` |

For example, the input type combines Serde and Schemars: Serde handles decoding
the tool call, while Schemars describes the arguments to the MCP client.
`rmcp` re-exports Schemars for this use:

```rust
#[derive(serde::Deserialize, schemars::JsonSchema)]
struct GreetInput {
    /// Included in the generated tool schema.
    name: String,
}
```

The next snippets are excerpts from the complete server above. RMCP's macros
connect the typed input to an MCP tool, and Tokio runs the server's asynchronous
lifecycle:

```rust
#[tool(description = "Greet a person by name")]
fn greet(&self, Parameters(input): Parameters<GreetInput>) -> String {
    format!("Hello, {}!", input.name)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let service = GreetingServer.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
```

In both languages the tool's name and description help the client decide when
to call it; the input type supplies its parameter schema. MCP is a protocol, so
the client and server can be written in different languages. See the official
[Go SDK](https://github.com/modelcontextprotocol/go-sdk) and
[Rust SDK (RMCP)](https://github.com/modelcontextprotocol/rust-sdk) references
for transport setup, protocol versions, and additional tool features.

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
