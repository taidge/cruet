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
            // Joined initials lose their individual boundaries. Treat them as one acronym
            // before inflecting, just as the next pass over the rendered identifier will.
            if self.separator().is_none() && capitalize && is_initial(part) {
                while let Some(next) = parts.next_if(|s| is_initial(s)) {
                    word.to_mut().push_str(next);
                }
            }
            if let Some(transform) = last_word
                && parts.peek().is_none()
            {
                word = Cow::Owned(transform(&word));
            }
            // Singularization can shorten a word to a single initial after grouping.
            let initial = self.separator().is_none() && capitalize && is_initial(&word);
            let capitalize = capitalize && !(previous_initial && initial);
            previous_initial = initial;
            for (i, c) in word.chars().enumerate() {
                if self == Self::ScreamingSnake {
                    for mapped in c.to_uppercase() {
                        out.write_char(mapped)?;
                    }
                } else if i == 0 && capitalize {
                    // A single letter can expand to several capitals. Capitalize only the
                    // first so the result does not introduce a new acronym boundary.
                    let mut upper = c.to_uppercase();
                    if let Some(head) = upper.next() {
                        out.write_char(head)?;
                    }
                    for mapped in upper.flat_map(char::to_lowercase) {
                        out.write_char(mapped)?;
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

fn is_initial(word: &str) -> bool {
    let mut chars = word.chars();
    chars
        .next()
        .is_some_and(|c| c.is_uppercase() || c.is_lowercase())
        && chars.as_str().is_empty()
}

struct Compare<'a>(&'a str);

impl Write for Compare<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.0 = self.0.strip_prefix(s).ok_or(fmt::Error)?;
        Ok(())
    }
}
