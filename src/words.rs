use unicode_normalization::char::is_combining_mark;

/// Borrow word slices, preserving marks and modifiers while inspecting case boundaries.
pub(crate) fn split(mut rest: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        rest = rest.trim_start_matches(|c: char| !c.is_alphanumeric() || is_combining_mark(c));
        let mut chars = word_char_indices(rest).peekable();
        let (_, mut prev) = chars.next()?;
        let mut previous_lowercase = lowercase(prev);
        let mut end = rest.len();
        while let Some((i, current)) = chars.next() {
            if !current.is_alphanumeric()
                || current.is_numeric() != prev.is_numeric()
                || cased(current) != cased(prev)
                || (capital(current)
                    && (previous_lowercase
                        || chars
                            .clone()
                            .find(|(_, next)| lowercase(*next) || capital(*next) || !cased(*next))
                            .is_some_and(|(_, next)| lowercase(next))))
            {
                end = i;
                break;
            }
            if lowercase(current) || capital(current) || !cased(current) {
                previous_lowercase = lowercase(current);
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
fn word_char_indices(input: &str) -> impl Iterator<Item = (usize, char)> + Clone {
    let mut chars = input
        .char_indices()
        .filter(|(_, c)| !is_combining_mark(*c))
        .peekable();
    let mut previous_cased = false;
    std::iter::from_fn(move || {
        loop {
            let (i, c) = chars.next()?;
            // U+1E9A uppercases to A followed by the modifier U+02BE.
            if c == '\u{2be}' && previous_cased {
                continue;
            }
            if modifier(c) {
                while chars.next_if(|(_, next)| modifier(*next)).is_some() {}
                if let Some((_, letter)) = chars.next_if(|(_, next)| cased(*next)) {
                    previous_cased = true;
                    return Some((i, letter));
                }
            }
            previous_cased = cased(c);
            return Some((i, c));
        }
    })
}

pub(crate) fn is_modifier(word: &str) -> bool {
    word_char_indices(word).all(|(_, c)| modifier(c))
}

pub(crate) fn has_cased_letter(word: &str) -> bool {
    word_char_indices(word).any(|(_, c)| cased(c))
}

pub(crate) fn has_lowercase(word: &str) -> bool {
    word_char_indices(word)
        .flat_map(|(_, c)| c.to_lowercase())
        .any(lowercase)
}

pub(crate) fn is_initial(word: &str) -> bool {
    let mut any = false;
    let mut active = false;
    for (_, c) in word_char_indices(word) {
        // Letters without case mappings cannot preserve a boundary between joined initials.
        // A bare modifier can prefix the next initial when words are joined.
        if !modifier(c) {
            if !cased(c) {
                return false;
            }
            if lowercase(c) || capital(c) {
                if active {
                    return false;
                }
                active = true;
            }
        }
        any = true;
    }
    any
}

fn modifier(c: char) -> bool {
    matches!(c, '\u{2bc}' | '\u{2be}')
}

pub(crate) fn cased(c: char) -> bool {
    c.is_lowercase() || c.is_uppercase() || capital(c)
}

fn capital(c: char) -> bool {
    // This includes titlecase letters (Lt). Letters without a lowercase mapping
    // remain cased, but cannot establish an upper-to-lower case boundary.
    c.to_lowercase().ne(std::iter::once(c))
}

fn lowercase(c: char) -> bool {
    c.is_lowercase() && c.to_uppercase().ne(std::iter::once(c))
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
