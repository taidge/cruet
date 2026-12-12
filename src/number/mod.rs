/// Provides deordinalization of a string.
///
/// Example string "1st" becomes "1"
pub mod deordinalize;
pub use deordinalize::deordinalize;

/// Provides ordinalization of a string.
///
/// Example string "1" becomes "1st"
pub mod ordinalize;
pub use ordinalize::ordinalize;

// Validate the entire spelling without imposing a range or losing leading zeros.
pub(super) fn suffix(input: &str) -> Option<&'static str> {
    let digits = input.strip_prefix(['+', '-']).unwrap_or(input).as_bytes();
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    Some(match digits {
        [.., b'1', _] => "th",
        [.., b'1'] => "st",
        [.., b'2'] => "nd",
        [.., b'3'] => "rd",
        _ => "th",
    })
}
