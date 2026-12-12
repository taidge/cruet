use std::borrow::Cow;
use std::fmt::{self, Write};

use unicode_normalization::{UnicodeNormalization, is_nfc};

use crate::words;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Style {
    Snake,
    ScreamingSnake,
    Kebab,
    Train,
    Title,
    Sentence,
    Pascal,
    Camel,
}

impl Style {
    fn separator(self) -> Option<char> {
        match self {
            Self::Snake | Self::ScreamingSnake => Some('_'),
            Self::Kebab | Self::Train => Some('-'),
            Self::Sentence | Self::Title => Some(' '),
            Self::Camel | Self::Pascal => None,
        }
    }

    fn capitalize(self, first: bool) -> bool {
        match self {
            Self::Train | Self::Title | Self::Pascal => true,
            Self::Camel => !first,
            Self::Sentence => first,
            _ => false,
        }
    }

    fn render(
        self,
        input: &str,
        out: &mut impl Write,
        last_word: Option<fn(&str) -> String>,
    ) -> fmt::Result {
        let normalized;
        let source = if input.is_ascii() || is_nfc(input) {
            input
        } else {
            normalized = input.nfc().collect::<String>();
            &normalized
        };
        let mut parts = words::split(source).peekable();
        let mut first = true;
        let mut previous_initial = false;
        while let Some(part) = parts.next() {
            if !first && let Some(separator) = self.separator() {
                out.write_char(separator)?;
            }
            let capitalize = self.capitalize(first);
            let mut word = Cow::Borrowed(part);
            // In joined styles, a standalone modifier becomes a prefix of the next word.
            if self.separator().is_none() {
                while words::is_modifier(&word) {
                    let Some(next) = parts.next() else {
                        break;
                    };
                    word.to_mut().push_str(next);
                }
                // Joined initials lose their individual boundaries. Treat them as one
                // acronym before inflecting, just as the next pass over the result will.
                let group_initials = if capitalize {
                    words::is_initial(&word)
                } else {
                    // A first camel word without a lowercase mapping cannot preserve
                    // the boundary before another capitalized initial either.
                    words::has_cased_letter(&word) && !words::has_lowercase(&word)
                };
                if group_initials {
                    while let Some(next) = parts.next_if(|s| words::is_initial(s)) {
                        word.to_mut().push_str(next);
                    }
                }
            }
            if let Some(transform) = last_word
                && parts.peek().is_none()
            {
                // Case expansion can turn a non-ASCII word into an English word.
                // Inflect its canonical spelling, which subsequent passes will see.
                word = Cow::Owned(if word.is_ascii() {
                    transform(&word)
                } else {
                    transform(&self.convert(&word))
                });
            }
            // Singularization can shorten a word to a single initial after grouping.
            let initial = self.separator().is_none() && capitalize && words::is_initial(&word);
            let mut capitalize = capitalize && !(previous_initial && initial);
            previous_initial = initial;
            // Marks attached to digits or uncased scripts are not word letters.
            // Preserve them rather than expanding a mark into a new cased word.
            if !words::has_cased_letter(&word) {
                out.write_str(&word)?;
                first = false;
                continue;
            }
            for c in word.chars() {
                if self == Self::ScreamingSnake {
                    for mapped in c.to_uppercase() {
                        out.write_char(mapped)?;
                    }
                } else if capitalize {
                    // A single letter can expand to several capitals. Capitalize only the
                    // first cased letter, allowing uncased prefixes such as U+02BC.
                    for mapped in c.to_uppercase() {
                        if capitalize {
                            out.write_char(mapped)?;
                            capitalize = !words::cased(mapped);
                        } else {
                            for lower in mapped.to_lowercase() {
                                out.write_char(lower)?;
                            }
                        }
                    }
                } else {
                    for mapped in c.to_lowercase() {
                        out.write_char(mapped)?;
                    }
                }
            }
            first = false;
        }
        Ok(())
    }

    pub(super) fn convert(self, input: &str) -> String {
        self.with_last_word(input, None)
    }

    pub(super) fn with_last_word(
        self,
        input: &str,
        transform: Option<fn(&str) -> String>,
    ) -> String {
        let mut out = String::with_capacity(input.len());
        self.render(input, &mut out, transform)
            .expect("writing to a String cannot fail");
        // Case mappings can introduce combining marks even when the input is NFC.
        if out.is_ascii() || is_nfc(&out) {
            out
        } else {
            out.nfc().collect()
        }
    }

    pub(super) fn matches(self, input: &str) -> bool {
        if !input.is_ascii() {
            return self.convert(input) == input;
        }
        let mut expected = Compare(input);
        self.render(input, &mut expected, None).is_ok() && expected.0.is_empty()
    }
}

struct Compare<'a>(&'a str);

impl Write for Compare<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.0 = self.0.strip_prefix(s).ok_or(fmt::Error)?;
        Ok(())
    }
}
