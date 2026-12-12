use cruet::string::QualifiedName;
use cruet::{deconstantize, demodulize, is_foreign_key, to_foreign_key};

#[test]
fn segments_are_borrowed_without_inflecting() {
    let path = QualifiedName::parse("::Sales::API::Users").unwrap();
    assert_eq!(path.prefix(), Some("::Sales::API"));
    assert_eq!(path.parent(), Some("API"));
    assert_eq!(path.leaf(), "Users");
    assert_eq!(demodulize("Admin::OrderItems"), "OrderItems");
    assert_eq!(deconstantize("Admin::API::Users"), "API");
    assert_eq!(to_foreign_key("Admin::OrderItems"), "order_items_id");
    assert_eq!(to_foreign_key("::User"), "user_id");
    assert_eq!(to_foreign_key("AB1"), "ab_1_id");
    assert_eq!(to_foreign_key("user_id"), "user_id");
}

#[test]
fn missing_segments_cannot_produce_a_key() {
    for input in ["", "User::", "Foo::::Bar", "foo:::bar", "x:y", "::"] {
        assert!(QualifiedName::parse(input).is_none());
        assert_eq!(to_foreign_key(input), "");
        assert_eq!(demodulize(input), "");
        assert_eq!(deconstantize(input), "");
    }
    assert_eq!(to_foreign_key("!!!"), "");
    assert!(!is_foreign_key(""));
    assert!(!is_foreign_key("_id"));
}
