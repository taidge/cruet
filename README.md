# Cruet

Cruet is a fork of [Inflector](https://github.com/whatisinternet/Inflector).

[![CI](https://github.com/taidge/cruet/actions/workflows/format.yml/badge.svg)](https://github.com/taidge/cruet/actions) [![Crates.io](https://img.shields.io/crates/v/cruet.svg)](https://crates.io/crates/cruet)[![Crate downloads](https://img.shields.io/crates/d/cruet.svg)](https://crates.io/crates/cruet)
<a href="https://blog.rust-lang.org/2025/08/07/Rust-1.89.0/"><img alt="Rust Version" src="https://img.shields.io/badge/rust-1.89%2B-blue" /></a>

Adds String based inflections for Rust. Snake, kebab, train, camel,
sentence, class, and title cases as well as ordinalize,
deordinalize, demodulize, deconstantize, foreign key, table case, and pluralize/singularize are supported as both traits and pure functions
acting on &str and String types.

-----
## Documentation:

Documentation can be found here at the README or via rust docs below.

[Rust docs with examples](https://docs.rs/cruet)

-----

## Installation:

### As a [crate](http://crates.io)

```toml
[dependencies]
cruet = "2"
```

### Build from source

Install [Rust and Cargo](https://rustup.rs/) and run the following commands.

```sh
git clone https://github.com/taidge/cruet
cd cruet
cargo build --release --lib
```

## Usage

Use the extension trait on strings.

```rust
use cruet::Inflector;

assert_eq!("some_string".to_camel_case(), "someString");
assert_eq!("user_mice".to_class_case(), "UserMouse");
```

The same operations are available as functions.

```rust
use cruet::{to_camel_case, to_screaming_snake_case};

assert_eq!(to_camel_case("some_string"), "someString");
assert_eq!(to_screaming_snake_case("HTTPServer2"), "HTTP_SERVER_2");
```

## Conversion rules

- Case conversion normalizes input and output to NFC and uses Unicode case mappings for cased words. Titlecase letters participate in case boundaries; letters without case mappings do not introduce case transitions. Marks on uncased words are preserved. Digit runs form separate words. The final capital in `HTTPServer` starts `Server`. Adjacent capitalized initials in joined styles form one acronym.
- English inflection acts on the final word. It preserves preceding text, leaves non-ASCII words unchanged and accepts lowercase, capitalized and uppercase words. A final capitalized component in a mixed-case identifier is treated as the last word.
- Class and table names inflect the final word's canonical spelling before formatting. English rules are heuristic and ambiguous words may not round-trip.
- `demodulize` and `deconstantize` extract the original leaf and direct parent. Use `cruet::string::QualifiedName::parse` for borrowed segments and the full parent path. Missing or malformed paths return `None` from the parser and an empty string from the convenience functions.
- Foreign keys use the final path segment and retain an existing `_id` suffix. Missing words produce an empty string for class, table and key conversion. The corresponding predicates reject it.
- Ordinal conversion accepts a full ASCII integer with an optional sign. Invalid input and mismatched ordinal suffixes remain unchanged.

## Contributing

See the [contribution guide](https://github.com/taidge/cruet/blob/main/CONTRIBUTING.md).
