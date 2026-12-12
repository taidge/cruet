/// Strips one correct English ordinal suffix from a signed or unsigned ASCII integer.
/// Invalid suffixes and non-integers are returned unchanged.
///
/// ```
/// use cruet::number::deordinalize::deordinalize;
///
/// assert!(deordinalize("0.1") == "0.1");
/// assert!(deordinalize("-1st") == "-1");
/// assert!(deordinalize("0th") == "0");
/// assert!(deordinalize("1st") == "1");
/// assert!(deordinalize("2nd") == "2");
/// assert!(deordinalize("3rd") == "3");
/// assert!(deordinalize("9th") == "9");
/// assert!(deordinalize("12th") == "12");
/// assert!(deordinalize("12000th") == "12000");
/// assert_eq!(deordinalize("12001th"), "12001th");
/// assert!(deordinalize("12002nd") == "12002");
/// assert!(deordinalize("12003rd") == "12003");
/// assert!(deordinalize("12004th") == "12004");
/// assert!(deordinalize("3rd") == "3");
/// assert!(deordinalize("3rd") == "3");
/// assert!(deordinalize("") == "");
/// ```
///
/// Non-ordinal trailing characters are preserved:
/// ```
/// use cruet::number::deordinalize::deordinalize;
///
/// assert_eq!(deordinalize("south"), "south");
/// assert_eq!(deordinalize("ststst"), "ststst");
/// ```
pub fn deordinalize(input: &str) -> String {
    if let Some((number, suffix)) = input.split_at_checked(input.len().saturating_sub(2))
        && super::suffix(number) == Some(suffix)
    {
        return number.to_owned();
    }
    input.to_owned()
}

#[cfg(test)]
mod tests {
    use super::deordinalize;

    #[test]
    fn strips_each_valid_suffix() {
        assert_eq!(deordinalize("1st"), "1");
        assert_eq!(deordinalize("2nd"), "2");
        assert_eq!(deordinalize("3rd"), "3");
        assert_eq!(deordinalize("4th"), "4");
        assert_eq!(deordinalize("12000th"), "12000");
    }

    #[test]
    fn preserves_non_ordinal_words() {
        assert_eq!(deordinalize("south"), "south");
        assert_eq!(deordinalize("band"), "band");
        assert_eq!(deordinalize("hard"), "hard");
        assert_eq!(deordinalize("nest"), "nest");
    }

    #[test]
    fn does_not_repeat_strip() {
        // Previously `trim_end_matches` would chain strip multiple times,
        // turning "ststst" into "" because "st" repeats.
        assert_eq!(deordinalize("ststst"), "ststst");
        assert_eq!(deordinalize("1stst"), "1stst");
    }

    #[test]
    fn preserves_decimal_input() {
        assert_eq!(deordinalize("0.1"), "0.1");
        assert_eq!(deordinalize("3.14th"), "3.14th");
    }

    #[test]
    fn empty_input() {
        assert_eq!(deordinalize(""), "");
    }
}
