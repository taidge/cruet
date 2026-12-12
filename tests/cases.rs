use cruet::*;
use unicode_normalization::is_nfc;

#[test]
fn boundaries_and_unicode_mapping() {
    assert_eq!(to_snake_case("AB12cd"), "ab_12_cd");
    assert_eq!(to_snake_case("ab12cd"), "ab_12_cd");
    assert_eq!(to_pascal_case("HTTPServer"), "HttpServer");
    assert_eq!(to_title_case("getHTTPServer"), "Get Http Server");
    assert_eq!(to_snake_case("cafe\u{301}"), "caf\u{e9}");
    assert_eq!(to_snake_case("caf\u{e9}"), "caf\u{e9}");
    assert_eq!(to_screaming_snake_case("stra\u{df}e"), "STRASSE");
    assert_eq!(to_screaming_snake_case("\u{e9}cole"), "\u{c9}COLE");
    for input in ["\u{df}eta", "\u{df}", "user_\u{df}eta"] {
        let title = to_title_case(input);
        assert!(is_title_case(&title), "{input} -> {title}");
        let pascal = to_pascal_case(input);
        assert!(is_pascal_case(&pascal), "{input} -> {pascal}");
    }
    assert_eq!("foo_bar".to_pascal_case(), "FooBar");
    assert!("FooBar".to_owned().is_pascal_case());
}

#[test]
fn inflect_before_rendering() {
    for (model, table) in [
        ("UserMouse", "user_mice"),
        ("UserPerson", "user_people"),
        ("UserChild", "user_children"),
        ("UserOx", "user_oxen"),
        ("UserStatus", "user_statuses"),
        ("NewSeries", "new_series"),
        ("OrderItem", "order_items"),
    ] {
        assert_eq!(to_table_case(model), table);
        assert_eq!(to_class_case(table), model);
        assert!(is_table_case(table));
        assert!(is_class_case(model));
    }
    assert_eq!(to_table_case("!!!"), "");
    assert!(!is_table_case(""));
    assert!(!is_class_case(""));
}

type Pair = (fn(&str) -> String, fn(&str) -> bool);

const STYLES: &[Pair] = &[
    (to_snake_case, is_snake_case),
    (to_kebab_case, is_kebab_case),
    (to_screaming_snake_case, is_screaming_snake_case),
    (to_camel_case, is_camel_case),
    (to_pascal_case, is_pascal_case),
    (to_title_case, is_title_case),
    (to_train_case, is_train_case),
    (to_sentence_case, is_sentence_case),
    (to_class_case, is_class_case),
    (to_table_case, is_table_case),
    (to_foreign_key, is_foreign_key),
];

#[test]
fn unicode_case_output_is_normalized() {
    assert_eq!(to_screaming_snake_case("\u{390}"), "\u{3aa}\u{301}");
    assert_eq!(to_screaming_snake_case("\u{3b0}"), "\u{3ab}\u{301}");
    for input in [
        "\u{390}",
        "\u{3b0}",
        "\u{1e96}",
        "\u{3b9}\u{308}\u{301}",
        "prefix_\u{390}",
        "\u{390}_suffix",
    ] {
        for &(convert, check) in STYLES {
            let result = convert(input);
            assert!(is_nfc(&result), "input {input:?}, output {result:?}");
            assert_eq!(convert(&result), result, "input {input:?}");
            assert!(check(&result), "input {input:?}, output {result:?}");
        }
    }
    assert!(!is_screaming_snake_case("\u{399}\u{308}\u{301}"));
}

#[test]
fn uppercase_expansions_preserve_word_boundaries() {
    let screaming = to_screaming_snake_case("\u{149}");
    assert_eq!(screaming, "\u{2bc}N");
    assert_eq!(to_screaming_snake_case(&screaming), screaming);
    assert!(is_screaming_snake_case(&screaming));
    assert_eq!(to_pascal_case("\u{149}foo"), "\u{2bc}Nfoo");
    assert_eq!(to_camel_case("foo_\u{149}"), "foo\u{2bc}N");
    assert_eq!(to_pascal_case("\u{149}_A"), "\u{2bc}Na");
    for input in [
        "\u{149}",
        "\u{149}foo",
        "foo\u{149}",
        "foo_\u{149}",
        "\u{149}_foo",
        "\u{149}_A",
        "foo_\u{149}_A",
        "\u{2bc}N",
        "HTTP\u{2bc}Nfoo",
    ] {
        for &(convert, check) in STYLES {
            let result = convert(input);
            assert_eq!(convert(&result), result, "input {input:?}");
            assert!(check(&result), "input {input:?}, output {result:?}");
        }
    }
}

#[test]
fn combining_marks_preserve_joined_initials() {
    assert_eq!(to_pascal_case("q\u{301}_b"), "Q\u{301}b");
    assert_eq!(to_camel_case("a_q\u{301}_b"), "aQ\u{301}b");
    for input in [
        "q\u{301}_b",
        "a_q\u{301}_b",
        "q\u{301}\u{327}_b",
        "q\u{301}_foo",
        "a_q\u{301}",
        "\u{2bc}\u{301}_foo",
        "a_\u{2bc}\u{301}_b",
        "\u{2bc}\u{301}N_b",
        "HTTPQ\u{301}foo",
    ] {
        for &(convert, check) in STYLES {
            let result = convert(input);
            assert!(is_nfc(&result), "input {input:?}, output {result:?}");
            assert_eq!(convert(&result), result, "input {input:?}");
            assert!(check(&result), "input {input:?}, output {result:?}");
        }
    }
}

#[test]
fn generated_names_are_stable() {
    fn visit(input: &mut String, depth: usize, styles: &[Pair]) {
        for &(convert, check) in styles {
            let result = convert(input);
            if input.chars().any(char::is_alphanumeric) {
                assert!(!result.is_empty(), "input {input:?}");
                assert_eq!(convert(&result), result, "input {input:?}");
                assert!(check(&result), "input {input:?}, output {result:?}");
            } else {
                assert!(result.is_empty(), "input {input:?}, output {result:?}");
            }
        }
        if depth > 0 {
            for c in [
                'a', 'A', 's', '1', '_', '\u{e9}', '\u{4e2d}', '\u{149}', '\u{2bc}', 'q', '\u{301}',
            ] {
                input.push(c);
                visit(input, depth - 1, styles);
                input.pop();
            }
        }
    }
    visit(&mut String::new(), 4, STYLES);
}
