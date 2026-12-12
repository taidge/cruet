use crate::case::snake::to_snake_case;
use crate::string::QualifiedName;

/// Converts the final path segment to snake case and ensures an _id suffix.
/// Returns an empty string for malformed paths and names without words.
///
/// ```
/// use cruet::suffix::foreign_key::to_foreign_key;
///
/// assert!(to_foreign_key("foo_bar") == "foo_bar_id");
/// assert!(to_foreign_key("Foo bar") == "foo_bar_id");
/// assert!(to_foreign_key("Foo Bar") == "foo_bar_id");
/// assert!(to_foreign_key("Foo::Bar") == "bar_id");
/// assert!(to_foreign_key("Test::Foo::Bar") == "bar_id");
/// assert!(to_foreign_key("FooBar") == "foo_bar_id");
/// assert!(to_foreign_key("fooBar") == "foo_bar_id");
/// assert!(to_foreign_key("fooBar3") == "foo_bar_3_id");
/// ```
pub fn to_foreign_key(input: &str) -> String {
    let Some(path) = QualifiedName::parse(input) else {
        return String::new();
    };
    let mut key = to_snake_case(path.leaf());
    if !key.is_empty() && !key.ends_with("_id") {
        key.push_str("_id");
    }
    key
}

/// Determines if a `&str` is a `foreign_key`
///
/// ```
/// use cruet::suffix::foreign_key::is_foreign_key;
///
/// assert!(!is_foreign_key("Foo bar string that is really really long"));
/// assert!(!is_foreign_key("foo-bar-string-that-is-really-really-long"));
/// assert!(!is_foreign_key("FooBarIsAReallyReallyLongString"));
/// assert!(!is_foreign_key("Foo Bar Is A Really Really Long String"));
/// assert!(!is_foreign_key("fooBarIsAReallyReallyLongString"));
/// assert!(!is_foreign_key("foo_bar_string_that_is_really_really_long"));
/// assert!(is_foreign_key(
///     "foo_bar_string_that_is_really_really_long_id"
/// ));
/// ```
pub fn is_foreign_key(test_string: &str) -> bool {
    !test_string.is_empty() && to_foreign_key(test_string) == test_string
}
