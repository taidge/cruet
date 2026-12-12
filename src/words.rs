use unicode_normalization::char::is_combining_mark;

/// Borrow word slices. Keep one character of lookahead for the last capital in HTTPServer.
pub(crate) fn split(mut rest: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        rest = rest.trim_start_matches(|c: char| !c.is_alphanumeric());
        let mut chars = rest.char_indices().peekable();
        let (_, mut prev) = chars.next()?;
        let mut end = rest.len();
        while let Some((i, current)) = chars.next() {
            if is_combining_mark(current) {
                continue;
            }
            if !current.is_alphanumeric()
                || current.is_numeric() != prev.is_numeric()
                || cased(current) != cased(prev)
                || (current.is_uppercase()
                    && (prev.is_lowercase()
                        || chars.peek().is_some_and(|(_, next)| next.is_lowercase())))
            {
                end = i;
                break;
            }
            prev = current;
        }
        let (word, remaining) = rest.split_at(end);
        rest = remaining;
        Some(word)
    })
}

fn cased(c: char) -> bool {
    c.is_lowercase() || c.is_uppercase()
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn boundaries_are_independent_of_output_style() {
        for (input, expected) in [
            ("HTTPServer", vec!["HTTP", "Server"]),
            ("getHTTPServer", vec!["get", "HTTP", "Server"]),
            ("AB12cd", vec!["AB", "12", "cd"]),
            ("  a---b__c  ", vec!["a", "b", "c"]),
            ("a\u{301}B", vec!["a\u{301}", "B"]),
            ("\u{6cb3}\u{6d41}Map", vec!["\u{6cb3}\u{6d41}", "Map"]),
            ("!!!", vec![]),
        ] {
            assert_eq!(split(input).collect::<Vec<_>>(), expected);
        }
    }
}
