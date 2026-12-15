use quote::{format_ident, quote};

use crate::{choice_error, expand};

// 決まりに合う列挙型からは、コンパイルを止めるエラーではなく、実装が作られる。
#[test]
fn an_enum_that_follows_the_rules_gives_the_implementation() {
    let output = expand::choice(quote! {
        enum Line {
            #[label("実線")]
            Solid,
        }
    })
    .to_string();

    assert!(!output.contains("compile_error"), "{output}");
    assert!(output.contains("Choice for Line"), "{output}");
}

// 列挙型でないものには、Choiceを作れない。
#[test]
fn a_choice_is_derived_only_for_an_enum() {
    assert_eq!(
        choice_error(quote!(
            struct Line;
        )),
        "`Choice` is derived for an enum"
    );
}

// ジェネリックな列挙型には、Choiceを作れない。
#[test]
fn a_choice_has_no_generic_parameters() {
    assert_eq!(
        choice_error(quote! {
            enum Line<T> {
                #[label("実線")]
                Solid(T),
            }
        }),
        "a choice has no generic parameters"
    );
}

// 列挙子のない列挙型は、コンパイルを止める。
#[test]
fn a_choice_has_at_least_one_item() {
    assert_eq!(
        choice_error(quote!(
            enum Line {}
        )),
        "a choice has at least one item"
    );
}

// データを持つ列挙子は、コンパイルを止める。
#[test]
fn an_item_of_a_choice_holds_no_data() {
    assert_eq!(
        choice_error(quote! {
            enum Line {
                #[label("実線")]
                Solid(u8),
            }
        }),
        "an item of a choice holds no data"
    );
}

// ラベルのない列挙子は、コンパイルを止める。ラベルと値を2回書いても止まる。
#[test]
fn an_item_needs_one_label_and_at_most_one_value() {
    assert_eq!(
        choice_error(quote!(
            enum Line {
                Solid,
            }
        )),
        "an item of a choice needs `#[label(\"...\")]`"
    );
    assert_eq!(
        choice_error(quote! {
            enum Line {
                #[label("実線")]
                #[label("線")]
                Solid,
            }
        }),
        "an item has one `#[label(...)]`"
    );
    assert_eq!(
        choice_error(quote! {
            enum Line {
                #[label("実線")]
                #[value("solid")]
                #[value("line")]
                Solid,
            }
        }),
        "an item has one `#[value(...)]`"
    );
}

// ラベルと値は空でなく、1024バイトまでである。
#[test]
fn a_label_and_a_value_are_not_empty_and_have_at_most_1024_bytes() {
    let long = "a".repeat(1025);
    let cases = [
        (quote!(#[label("")]), "a label is not empty"),
        (
            quote!(#[label("実線")] #[value("")]),
            "a value is not empty",
        ),
        (quote!(#[label(#long)]), "a label has at most 1024 bytes"),
        (
            quote!(#[label("実線")] #[value(#long)]),
            "a value has at most 1024 bytes",
        ),
    ];
    for (attributes, message) in cases {
        assert_eq!(
            choice_error(quote! {
                enum Line {
                    #[label("破線")]
                    Dashed,
                    #attributes
                    Solid,
                }
            }),
            message
        );
    }
}

// 同じ値の項目が2つあると、コンパイルが止まる。大文字と小文字は区別する。
#[test]
fn two_items_with_the_same_value_stop_the_compile_and_the_case_counts() {
    assert_eq!(
        choice_error(quote! {
            enum Line {
                #[label("実線")]
                Solid,
                #[label("破線")]
                #[value("Solid")]
                Dashed,
            }
        }),
        "another item already has the value `Solid`"
    );
    let output = expand::choice(quote! {
        enum Line {
            #[label("実線")]
            Solid,
            #[label("破線")]
            #[value("solid")]
            Dashed,
        }
    })
    .to_string();
    assert!(!output.contains("compile_error"), "{output}");
}

// 項目は256個まで書ける。257個目は、コンパイルを止める。
#[test]
fn a_choice_has_at_most_256_items() {
    let items = |count: usize| {
        let variants = (0..count).map(|index| {
            let ident = format_ident!("Item{index}");
            quote!(#[label("項目")] #ident,)
        });
        quote!(enum Line { #(#variants)* })
    };

    assert!(
        !expand::choice(items(256))
            .to_string()
            .contains("compile_error")
    );
    assert_eq!(choice_error(items(257)), "a choice has at most 256 items");
}
