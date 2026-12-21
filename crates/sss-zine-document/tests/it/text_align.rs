use sss_zine_document::TextAlign;

// 揃えの名前は、`left`、`center`、`right`、`justify`、`justify-all`である。名前から読むと、同じ揃えに戻る。ほかの名前は、読めない。
#[test]
fn align_has_its_name_and_is_read_back_from_it() {
    let named = [
        (TextAlign::Left, "left"),
        (TextAlign::Center, "center"),
        (TextAlign::Right, "right"),
        (TextAlign::Justify, "justify"),
        (TextAlign::JustifyAll, "justify-all"),
    ];

    for (align, name) in named {
        assert_eq!(align.name(), name);
        assert_eq!(TextAlign::from_name(name), Some(align));
    }
    assert_eq!(TextAlign::from_name("justify_all"), None);
    assert_eq!(TextAlign::from_name(""), None);
}
