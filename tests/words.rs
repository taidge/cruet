use cruet::{Inflector, to_plural, to_singular};

#[test]
fn only_inflect_the_last_word() {
    for prefix in ["red ", "api.", "user::", "foo-bar_", "\u{4e2d}/", ""] {
        for (one, many) in [
            ("box", "boxes"),
            ("story", "stories"),
            ("cat", "cats"),
            ("Ox", "Oxen"),
            ("CHILD", "CHILDREN"),
        ] {
            let a = format!("{prefix}{one}");
            let b = format!("{prefix}{many}");
            assert_eq!(to_plural(&a), b);
            assert_eq!(to_singular(&b), a);
            assert_eq!(a.to_plural(), b);
            assert_eq!(b.to_singular(), a);
        }
    }
    assert_eq!(to_plural("UserPerson"), "UserPeople");
    assert_eq!(to_singular("UserPeople"), "UserPerson");
    assert_eq!(to_singular("grandchildren"), "grandchild");
    assert_eq!(to_singular("UserMICE"), "UserMOUSE");
    assert_eq!(to_plural("userPERSON"), "userPEOPLE");
    assert_eq!(to_plural("re\u{301}sume"), "re\u{301}sume");
    for input in ["", "_", "foo-", "box.", "api::", "caf\u{e9}", "99"] {
        assert_eq!(to_plural(input), input);
        assert_eq!(to_singular(input), input);
    }
}
