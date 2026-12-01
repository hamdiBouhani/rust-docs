# Exercises

These exercises assume basic Rust syntax and are designed for an experienced Go
developer. Create a Cargo project and solve them in `src/main.rs` or as unit
tests. Prefer small functions with explicit types.

## 1. Borrowed word count

Write `word_count(text: &str) -> usize`, counting whitespace-separated words.
Call it with both a string literal and a `String`, then use the `String` again
after the call.

**Success criteria:** The function does not take ownership or allocate a new
string.

## 2. Parse a configuration value

Write `parse_port(input: &str) -> Result<u16, ParsePortError>`. Reject invalid
numbers and values outside the valid `u16` range. Define an error type that
lets the caller distinguish invalid syntax from an out-of-range value.

**Success criteria:** No `unwrap()` in the parsing path; test valid input,
invalid syntax, and overflow.

## 3. Model a request

Define an enum with `Get { path }` and `Post { path, body }` variants. Write a
function that returns the path for either variant and another that reports the
HTTP method.

**Success criteria:** Use exhaustive `match` expressions and avoid separate
optional fields for data that belongs only to one variant.

## 4. Summarize records

Define a `Record` with a category and numeric value. Given a slice of records,
return a `HashMap` containing the total value for each category.

**Success criteria:** Accept `&[Record]` rather than taking ownership of the
input vector. Clone a category only when ownership of the map key requires it.

## 5. Read and count lines

Write a function that reads a file and returns the number of non-empty lines.
Return I/O failures to the caller rather than panicking.

**Success criteria:** The result type is `Result<usize, ...>`, and `?` is used
where it makes the flow clearer.

## 6. Choose threads or messages

Create two worker threads that each calculate a partial sum, then combine the
results. Try one version that returns results through thread joins and a second
version that sends results through a channel.

**Success criteria:** Handle thread panics and channel receive errors instead
of silently substituting a result.

## Reflection prompts

- Which functions should accept owned values, and which should borrow?
- Where did Rust's compiler prevent an aliasing or lifetime bug?
- Did you add a clone? If so, is the extra allocation necessary?
- Which parts of the solution would be simpler or more explicit than the
  equivalent Go code?
