# Cruet

Cruet is a fork of [Inflector](https://github.com/whatisinternet/Inflector).

[![CI](https://github.com/taidge/cruet/actions/workflows/format.yml/badge.svg)](https://github.com/taidge/cruet/actions/workflows/format.yml) [![Crates.io](https://img.shields.io/crates/v/cruet.svg)](https://crates.io/crates/cruet) [![Crate downloads](https://img.shields.io/crates/d/cruet.svg)](https://crates.io/crates/cruet)
<a href="https://blog.rust-lang.org/2025/08/07/Rust-1.89.0/"><img alt="Rust Version" src="https://img.shields.io/badge/rust-1.89%2B-blue" /></a>

Cruet converts naming conventions, inflects English words, extracts qualified-name segments, and formats English ordinals. Functions and extension traits work with `&str` and `String`; numeric ordinal extensions also support integer types through `i128` and `u128`.

**2.0 changes existing conversion results.** Read [Upgrading from 1.x](#upgrading-from-1x) before updating applications that persist generated names.

-----
## Documentation

[API documentation and examples](https://docs.rs/cruet) cover the public functions and traits. See the [changelog](https://github.com/taidge/cruet/blob/main/CHANGELOG.md) for release details.

-----

## Installation

Rust 1.89 or newer is required. Add the crate from [crates.io](https://crates.io/crates/cruet):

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

### Naming conventions and English inflection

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

Snake, screaming snake, kebab, train, camel, Pascal, sentence, and title case share the same word boundaries. Class and table case additionally singularize or pluralize the final word.

### Borrowed qualified-name segments

`QualifiedName` validates a path and borrows its original spelling without class-case conversion or inflection.

```rust
use cruet::string::QualifiedName;
use cruet::{demodulize, to_foreign_key};

let name = QualifiedName::parse("::Sales::API::Users").unwrap();
assert_eq!(name.leaf(), "Users");
assert_eq!(name.parent(), Some("API"));
assert_eq!(name.prefix(), Some("::Sales::API"));
assert!(QualifiedName::parse("Sales::::Users").is_none());
assert_eq!(demodulize("Admin::OrderItems"), "OrderItems");
assert_eq!(to_foreign_key("Admin::OrderItems"), "order_items_id");
```

### Strict ordinal strings and numeric extensions

```rust
use cruet::{InflectorNumbers, deordinalize, ordinalize};

assert_eq!(ordinalize("-21"), "-21st");
assert_eq!(deordinalize("-21st"), "-21");
assert_eq!(ordinalize("v2"), "v2");
assert_eq!(deordinalize("12001th"), "12001th");
assert_eq!((-21_i128).ordinalize(), "-21st");
assert_eq!((23_u128).ordinalize(), "23rd");
```

## Upgrading from 1.x

Change the dependency requirement to `cruet = "2"`. The minimum Rust version remains 1.89. Function signatures remain familiar, but these output contracts change:

| Operation | 1.x result | 2.0 result |
| --- | --- | --- |
| `demodulize("Admin::OrderItems")` | `"OrderItem"` | `"OrderItems"` |
| `deconstantize("Admin::API::Users")` | `"Api"` | `"API"` |
| `to_foreign_key("")` | `"_id"` | `""` |
| `ordinalize("v2")` | `"v2nd"` | `"v2"` |
| `deordinalize("12001th")` | `"12001"` | `"12001th"` |

To retain the old normalized leaf behavior, compose path extraction with class conversion explicitly:

```rust
use cruet::{demodulize, to_class_case};

let leaf = demodulize("Admin::OrderItems");
assert_eq!(leaf, "OrderItems");
assert_eq!(to_class_case(&leaf), "OrderItem");
```

Apply the same composition to `deconstantize` when a normalized parent is needed. Handle empty results for invalid paths and empty identifiers. Review generated database names, foreign keys, and serialized identifiers: Unicode normalization, digit boundaries, acronym handling, and corrected word inflections can alter existing values.

## Conversion rules

- Case conversion normalizes input and output to NFC and uses Unicode case mappings for cased words. Titlecase letters participate in case boundaries; letters without case mappings do not introduce case transitions. Marks on uncased words are preserved. Digit runs form separate words. The final capital in `HTTPServer` starts `Server`. Adjacent capitalized initials in joined styles form one acronym.
- English inflection acts on the final word. It preserves preceding text, leaves non-ASCII words unchanged and accepts lowercase, capitalized and uppercase words. A final capitalized component in a mixed-case identifier is treated as the last word.
- Class and table names inflect the final word's canonical spelling before formatting. English rules are heuristic and ambiguous words may not round-trip.
- `demodulize` and `deconstantize` extract the original leaf and direct parent. Use `cruet::string::QualifiedName::parse` for borrowed segments and the full parent path. Missing or malformed paths return `None` from the parser and an empty string from the convenience functions.
- Foreign keys use the final path segment and retain an existing `_id` suffix. Missing words produce an empty string for class, table and key conversion. The corresponding predicates reject it.
- Ordinal conversion accepts a full ASCII integer with an optional sign. Invalid input and mismatched ordinal suffixes remain unchanged.

## Contributing

See the [contribution guide](https://github.com/taidge/cruet/blob/main/CONTRIBUTING.md).
