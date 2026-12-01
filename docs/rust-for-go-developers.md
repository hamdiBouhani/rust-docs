# Rust for Go Developers

This guide set is for experienced Go developers learning Rust. It focuses on
the ideas that change how you design code: ownership, borrowing, error types,
and explicit concurrency.

## Read in this order

1. **[Learning path](learning-path.md)** — follow the topics in sequence and
   use the checkpoints to guide your practice.
2. **[Rust fundamentals](rust-fundamentals.md)** — look up Rust concepts with
   Go comparisons and commented examples.
3. **[MCP in Go and Rust](mcp-in-go-and-rust.md)** — compare one MCP tool server
   implemented with each language's official SDK.

## Suggested workflow

- Read one topic in the learning path, then use the fundamentals guide for
  details.
- Type the examples into a Cargo project and compile them; experiment with
  changing owned values to borrowed values and back.
- Attempt an exercise before checking its success criteria.
- Use `cargo fmt`, `cargo clippy`, and `cargo test` as part of your normal loop.

## Reference material

- [The Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rust standard library](https://doc.rust-lang.org/std/)
