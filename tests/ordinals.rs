use cruet::{InflectorNumbers, deordinalize, ordinalize};

#[test]
fn check_signed_integers_against_arithmetic() {
    for n in -10_000_i32..=10_000 {
        let suffix = match n.unsigned_abs() % 100 {
            11..=13 => "th",
            v => match v % 10 {
                1 => "st",
                2 => "nd",
                3 => "rd",
                _ => "th",
            },
        };
        let expected = format!("{n}{suffix}");
        assert_eq!(ordinalize(&n.to_string()), expected);
        assert_eq!(n.ordinalize(), expected);
        assert_eq!(deordinalize(&expected), n.to_string());
    }
}

#[test]
fn preserve_signs_padding_and_unbounded_digits() {
    for (digits, expected) in [("+001", "+001st"), ("-011", "-011th"), ("0023", "0023rd")] {
        assert_eq!(ordinalize(digits), expected);
        assert_eq!(deordinalize(expected), digits);
    }
    let long = "9".repeat(500);
    assert_eq!(ordinalize(&long), format!("{long}th"));
    assert_eq!(i128::MIN.ordinalize(), format!("{}th", i128::MIN));
    assert_eq!(u128::MAX.ordinalize(), format!("{}th", u128::MAX));
}

#[test]
fn reject_non_integers_and_wrong_suffixes() {
    for i in 0..100 {
        let text = format!("0.{i:02}");
        assert_eq!(ordinalize(&text), text);
    }
    assert_eq!(0.11_f64.ordinalize(), "0.11");
    for input in [
        "v2",
        "1e3",
        " 1",
        "+",
        "--3",
        "\u{ff12}",
        "v2nd",
        "1nd",
        "12nd",
        "1stst",
        "a\u{4e2d}",
    ] {
        assert_eq!(ordinalize(input), input);
        assert_eq!(deordinalize(input), input);
    }
}
