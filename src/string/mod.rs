pub(crate) mod english;

/// Provides deconstantize a string.
///
/// Example string `Foo::Bar` becomes `Foo`
pub mod deconstantize;
pub use deconstantize::deconstantize;

/// Provides demodulize a string.
///
/// Example string `Foo::Bar` becomes `Bar`
pub mod demodulize;
pub use demodulize::demodulize;

/// Provides conversion to plural strings.
///
/// Example string `FooBar` -> `FooBars`
pub mod pluralize;
pub use pluralize::to_plural;

/// Provides conversion to singular strings.
///
/// Example string `FooBars` -> `FooBar`
pub mod singularize;
pub use singularize::to_singular;

mod constants;

/// Borrowed segments of a qualified name. A leading double colon is optional.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QualifiedName<'a> {
    leaf: &'a str,
    prefix: Option<&'a str>,
}

impl<'a> QualifiedName<'a> {
    /// Rejects empty segments and stray colons. Retains the original spelling of each segment.
    pub fn parse(input: &'a str) -> Option<Self> {
        let body = input.strip_prefix("::").unwrap_or(input);
        if body.split("::").any(|s| s.is_empty() || s.contains(':')) {
            return None;
        }
        let (prefix, leaf) = match input.rsplit_once("::") {
            Some((prefix, leaf)) => ((!prefix.is_empty()).then_some(prefix), leaf),
            None => (None, input),
        };
        Some(Self { leaf, prefix })
    }

    /// Final segment without any class or case conversion.
    pub fn leaf(self) -> &'a str {
        self.leaf
    }

    /// Direct parent segment, if present.
    pub fn parent(self) -> Option<&'a str> {
        self.prefix.and_then(|p| p.rsplit("::").next())
    }

    /// Complete path before the last segment, retaining any leading double colon.
    pub fn prefix(self) -> Option<&'a str> {
        self.prefix
    }
}
