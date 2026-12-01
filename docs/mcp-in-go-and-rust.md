# MCP in Go and Rust

The Model Context Protocol (MCP) lets an AI client discover and call tools
provided by a server. These examples expose the same `greet` tool: it accepts a
person's name and returns a greeting. Both use the official language SDKs and
stdio transport, commonly used when an MCP client launches a server as a child
process.

## Go server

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

## Rust server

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

## Go and Rust implementation differences

| Concern | Go implementation | Rust implementation |
| --- | --- | --- |
| Dependencies | `go get github.com/modelcontextprotocol/go-sdk/mcp` | Add `rmcp` with `server,transport-io`, plus Tokio and Serde. |
| Tool input schema | A Go struct uses `json` and `jsonschema` field tags. | A struct derives `Deserialize` and `JsonSchema`; field docs describe the schema. |
| Handler | A function receives `context.Context`, the MCP request, and typed input; it returns result, typed output, and error. | A method receives `Parameters<GreetInput>` and returns a `String` as text content. |
| Tool registration | `mcp.AddTool` registers the name, description, and handler. | `#[tool]` and `#[tool_router(server_handler)]` generate the registration. |
| Server startup | `server.Run` runs the server until the client disconnects. | `serve(stdio()).await` starts the service; `waiting().await` waits for shutdown. |
| Async and errors | The example uses a synchronous handler and checks the `error` returned by `Run`. | Tokio runs the async entry point; `?` propagates startup or shutdown errors. |
| Transport | `mcp.StdioTransport` reads and writes MCP messages on standard input/output. | `transport::stdio()` provides the same stdio transport. |

## Rust crates in this example

The Rust implementation separates MCP support, async runtime, JSON
deserialization, and schema generation into crates:

| Crate | Purpose | Usage in the example |
| --- | --- | --- |
| `rmcp` | Official Rust MCP SDK; handles MCP messages, stdio transport, and tool registration. | `#[tool]`, `#[tool_router]`, and `serve(stdio())` |
| `tokio` | Async runtime that runs futures and provides the `#[tokio::main]` entry point. | `async fn main` and `.await` |
| `serde` | Serialization framework; `Deserialize` converts JSON arguments into a Rust struct. | `#[derive(serde::Deserialize)]` |
| `schemars` | Generates a JSON Schema so the MCP client knows the tool's input shape. | `#[derive(schemars::JsonSchema)]` |

Serde handles decoding tool input, while Schemars describes that input to the
MCP client. RMCP re-exports Schemars for this use:

```rust
#[derive(serde::Deserialize, schemars::JsonSchema)]
struct GreetInput {
    /// Included in the generated tool schema.
    name: String,
}
```

RMCP's macros connect the typed input to the tool, and Tokio runs the
asynchronous server lifecycle. The method below belongs inside an
`#[tool_router(server_handler)] impl GreetingServer` block:

```rust
#[tool(description = "Greet a person by name")]
fn greet(&self, Parameters(input): Parameters<GreetInput>) -> String {
    format!("Hello, {}!", input.name)
}
```

The tool name and description help the client decide when to call it; the input
type supplies its parameter schema. Since MCP is a protocol, a client and
server can be written in different languages. See the official
[Go SDK](https://github.com/modelcontextprotocol/go-sdk) and
[Rust SDK (RMCP)](https://github.com/modelcontextprotocol/rust-sdk) references
for transports, protocol versions, and additional features.
