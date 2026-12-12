use std::sync::LazyLock;

use regex::Regex;
use unicode_normalization::char::is_combining_mark;

use super::constants::UNCOUNTABLE_WORDS;
use crate::words;

#[derive(Clone, Copy)]
pub(crate) enum Form {
    Singular,
    Plural,
}

// Check both spellings before suffix rules, including words already in the requested form.
const PAIRS: &[(&str, &str)] = &[
    ("child", "children"),
    ("codebase", "codebases"),
    ("die", "dice"),
    ("eave", "eaves"),
    ("foot", "feet"),
    ("goose", "geese"),
    ("man", "men"),
    ("mouse", "mice"),
    ("ox", "oxen"),
    ("person", "people"),
    ("quiz", "quizzes"),
    ("tooth", "teeth"),
    ("woman", "women"),
    ("yes", "yeses"),
];

pub(super) type Rules = LazyLock<Vec<(Regex, &'static str)>>;

pub(super) fn compile(pattern: &str) -> Regex {
    // A partial match would discard the text preceding the first capture.
    Regex::new(&format!("^{pattern}")).expect("invalid built-in inflection rule")
}

pub(crate) fn word(lower: &str, form: Form) -> String {
    // An isolated s is a letter, not a removable plural suffix.
    if lower == "s"
        || lower.is_empty()
        || !lower.bytes().all(|c| c.is_ascii_alphabetic())
        || UNCOUNTABLE_WORDS.contains(lower)
    {
        return lower.to_owned();
    }
    for &(singular, plural) in PAIRS {
        if lower == singular || lower == plural {
            return match form {
                Form::Singular => singular,
                Form::Plural => plural,
            }
            .to_owned();
        }
    }
    let rules = match form {
        Form::Singular => &super::singularize::RULES,
        Form::Plural => &super::pluralize::RULES,
    };
    for (rule, ending) in rules.iter().rev() {
        if let Some(captures) = rule.captures(lower) {
            return format!("{}{ending}", &captures[1]);
        }
    }
    match form {
        Form::Singular => lower.to_owned(),
        Form::Plural => format!("{lower}s"),
    }
}

// Keep all text outside the final English word byte-for-byte, including delimiters.
pub(super) fn inflect(input: &str, form: Form) -> String {
    let tail = input
        .rsplit(|c: char| !c.is_alphabetic() && !is_combining_mark(c))
        .next()
        .unwrap_or_default();
    if tail.is_empty() || !tail.is_ascii() {
        return input.to_owned();
    }
    let last = words::split(tail).last().unwrap_or(tail);
    let uppercase = last.bytes().all(|c| c.is_ascii_uppercase());
    let mut output = word(&last.to_ascii_lowercase(), form);
    if uppercase {
        output.make_ascii_uppercase();
    } else if last.as_bytes()[0].is_ascii_uppercase() && !output.is_empty() {
        output[..1].make_ascii_uppercase();
    }
    let prefix = &input[..input.len() - last.len()];
    if prefix.is_empty() {
        output
    } else {
        format!("{prefix}{output}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{to_class_case, to_plural, to_singular};

    #[test]
    fn irregular_pairs_are_stable_in_both_directions() {
        for &(one, many) in PAIRS {
            for input in [one, many] {
                assert_eq!(to_plural(input), many);
                assert_eq!(to_singular(input), one);
            }
        }
    }

    #[test]
    fn preserve_uncountables_in_each_case() {
        for &word in UNCOUNTABLE_WORDS.iter() {
            let mut title = word.to_owned();
            title[..1].make_ascii_uppercase();
            assert_eq!(to_class_case(&format!("new_{word}")), format!("New{title}"));
            for input in [word, &title, &word.to_ascii_uppercase()] {
                assert_eq!(to_plural(input), input);
                assert_eq!(to_singular(input), input);
            }
        }
    }
}
