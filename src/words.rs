use unicode_normalization::char::is_combining_mark;

/// Borrow word slices. Keep one character of lookahead for the last capital in HTTPServer.
pub(crate) fn split(mut rest: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        rest = rest.trim_start_matches(|c: char| !c.is_alphanumeric() || is_combining_mark(c));
        let mut chars = word_char_indices(rest).peekable();
        let (_, mut prev) = chars.next()?;
        let mut end = rest.len();
        while let Some((i, current)) = chars.next() {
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

// U+0149 uppercases to U+02BC followed by N. Keep that modifier with the
// following cased letter so expansion does not introduce a word boundary.
// Combining marks stay in the borrowed slices but do not count as letters.
fn word_char_indices(input: &str) -> impl Iterator<Item = (usize, char)> {
    let mut chars = input
        .char_indices()
        .filter(|(_, c)| !is_combining_mark(*c))
        .peekable();
    std::iter::from_fn(move || {
        let (i, c) = chars.next()?;
        if c == '\u{2bc}' {
            while chars.next_if(|(_, next)| *next == '\u{2bc}').is_some() {}
            if let Some((_, letter)) = chars.next_if(|(_, next)| cased(*next)) {
                return Some((i, letter));
            }
        }
        Some((i, c))
    })
}

pub(crate) fn is_modifier(word: &str) -> bool {
    word_char_indices(word).all(|(_, c)| c == '\u{2bc}')
}

pub(crate) fn is_initial(word: &str) -> bool {
    let mut chars = word_char_indices(word);
    // A bare modifier can prefix the next initial when words are joined.
    chars
        .next()
        .is_some_and(|(_, c)| cased(c) || c == '\u{2bc}')
        && chars.next().is_none()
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
            ("Q\u{301}B", vec!["Q\u{301}B"]),
            ("HTTPQ\u{301}foo", vec!["HTTP", "Q\u{301}foo"]),
            ("\u{2bc}\u{301}Nfoo", vec!["\u{2bc}\u{301}Nfoo"]),
            ("\u{345}_http", vec!["http"]),
            ("\u{345}", vec![]),
            ("\u{2bc}N", vec!["\u{2bc}N"]),
            ("\u{2bc}Nfoo", vec!["\u{2bc}Nfoo"]),
            ("AA\u{2bc}\u{2bc}N", vec!["AA\u{2bc}\u{2bc}N"]),
            ("foo\u{2bc}N", vec!["foo", "\u{2bc}N"]),
            ("HTTP\u{2bc}Nfoo", vec!["HTTP", "\u{2bc}Nfoo"]),
            ("\u{2bc}nFoo", vec!["\u{2bc}n", "Foo"]),
            ("1\u{2bc}N", vec!["1", "\u{2bc}N"]),
            ("\u{6cb3}\u{6d41}Map", vec!["\u{6cb3}\u{6d41}", "Map"]),
            ("!!!", vec![]),
        ] {
            assert_eq!(split(input).collect::<Vec<_>>(), expected);
        }
    }
}
