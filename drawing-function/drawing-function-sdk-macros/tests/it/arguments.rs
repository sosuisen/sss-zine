use proc_macro2::TokenStream;
use quote::quote;

use crate::{arguments_error, expand};

fn with_field(field: TokenStream) -> TokenStream {
    quote! {
        #[drawing_function(name = "星", plugin_version = 1)]
        struct Star {
            #field
        }
    }
}

fn with_function(attribute: TokenStream) -> TokenStream {
    quote! {
        #attribute
        struct Star {
            #[field(label = "数", min = 1, max = 3, default = 2)]
            points: i32,
        }
    }
}

fn long() -> String {
    "a".repeat(1025)
}

// 決まりに合う構造体からは、コンパイルを止めるエラーではなく、実装が作られる。
#[test]
fn a_struct_that_follows_the_rules_gives_the_implementation() {
    let output = expand::arguments(with_field(quote! {
        #[field(label = "数", min = 1, max = 3, default = 2)]
        points: i32,
    }))
    .to_string();

    assert!(!output.contains("compile_error"), "{output}");
    assert!(output.contains("Arguments for Star"), "{output}");
}

// 構造体でないものには、Argumentsを作れない。
#[test]
fn arguments_are_derived_only_for_a_struct() {
    assert_eq!(
        arguments_error(quote!(
            enum Star {
                A,
            }
        )),
        "`Arguments` is derived for a struct"
    );
}

// 名前のないフィールドの構造体には、Argumentsを作れない。
#[test]
fn the_fields_of_the_arguments_have_names() {
    assert_eq!(
        arguments_error(quote!(
            struct Star(i32);
        )),
        "the fields of the arguments have names"
    );
}

// ジェネリックな構造体には、Argumentsを作れない。
#[test]
fn the_arguments_have_no_generic_parameters() {
    assert_eq!(
        arguments_error(quote!(
            struct Star<T> {
                value: T,
            }
        )),
        "the arguments have no generic parameters"
    );
}

// drawing_functionの属性がない構造体は、コンパイルが止まる。2つあっても止まる。
#[test]
fn the_struct_needs_one_attribute_of_the_drawing_function() {
    assert_eq!(
        arguments_error(with_function(quote!())),
        "the struct needs `#[drawing_function(name = \"...\", plugin_version = 1)]`"
    );
    assert_eq!(
        arguments_error(with_function(quote! {
            #[drawing_function(name = "星", plugin_version = 1)]
            #[drawing_function(name = "星", plugin_version = 1)]
        })),
        "`#[drawing_function(...)]` is given twice"
    );
}

// 描画関数の属性には、名前とプラグインバージョンが要る。知らない属性と、2回書いた属性は、コンパイルを止める。
#[test]
fn the_drawing_function_needs_a_name_and_a_plugin_version_and_no_other_key() {
    assert_eq!(
        arguments_error(with_function(
            quote!(#[drawing_function(plugin_version = 1)])
        )),
        "a drawing function needs `name`"
    );
    assert_eq!(
        arguments_error(with_function(quote!(#[drawing_function(name = "星")]))),
        "a drawing function needs `plugin_version`"
    );
    assert_eq!(
        arguments_error(with_function(
            quote!(#[drawing_function(name = "星", plugin_version = 1, icon = "x")])
        )),
        "`icon` is not an attribute of a drawing function"
    );
    assert_eq!(
        arguments_error(with_function(
            quote!(#[drawing_function(name = "星", name = "月", plugin_version = 1)])
        )),
        "`name` is given twice"
    );
}

// 描画関数の名前は空でなく、名前と解説は1024バイトまでである。
#[test]
fn the_name_is_not_empty_and_the_name_and_the_description_have_at_most_1024_bytes() {
    let long = long();
    assert_eq!(
        arguments_error(with_function(
            quote!(#[drawing_function(name = "", plugin_version = 1)])
        )),
        "the name of a drawing function is not empty"
    );
    assert_eq!(
        arguments_error(with_function(
            quote!(#[drawing_function(name = #long, plugin_version = 1)])
        )),
        "a name or a description has at most 1024 bytes"
    );
    assert_eq!(
        arguments_error(with_function(
            quote!(#[drawing_function(name = "星", description = #long, plugin_version = 1)])
        )),
        "a name or a description has at most 1024 bytes"
    );
}

// 1024バイトちょうどの名前と解説は、コンパイルできる。
#[test]
fn a_name_and_a_description_of_1024_bytes_compile() {
    let text = "a".repeat(1024);
    let output = expand::arguments(with_function(
        quote!(#[drawing_function(name = #text, description = #text, plugin_version = 1)]),
    ))
    .to_string();

    assert!(!output.contains("compile_error"), "{output}");
}

// プラグインバージョンは1以上の整数である。
#[test]
fn the_plugin_version_is_an_integer_of_1_or_more() {
    assert_eq!(
        arguments_error(with_function(
            quote!(#[drawing_function(name = "星", plugin_version = 0)])
        )),
        "the plugin version is 1 or more"
    );
    assert_eq!(
        arguments_error(with_function(
            quote!(#[drawing_function(name = "星", plugin_version = -1)])
        )),
        "expected an integer literal from 0"
    );
}

// 文字列を書く属性に、文字列でないものを書くと、コンパイルが止まる。
#[test]
fn a_text_attribute_takes_a_string_literal() {
    assert_eq!(
        arguments_error(with_function(
            quote!(#[drawing_function(name = 1, plugin_version = 1)])
        )),
        "expected a string literal"
    );
}

// fieldの属性がないフィールドは、コンパイルが止まる。2つあっても止まる。
#[test]
fn a_field_needs_one_field_attribute() {
    assert_eq!(
        arguments_error(with_field(quote!(points: i32,))),
        "a field needs `#[field(label = \"...\", ...)]`"
    );
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(label = "数", min = 1, max = 3, default = 2)]
            #[field(label = "数", min = 1, max = 3, default = 2)]
            points: i32,
        })),
        "`#[field(...)]` is given twice"
    );
}

// 型が使わない属性は、コンパイルを止める。
#[test]
fn an_attribute_that_the_type_does_not_use_stops_the_compile() {
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(label = "色", default = "ffcc00ff", min = 1)]
            fill: Color,
        })),
        "`min` is not an attribute of a color field"
    );
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(label = "線", default = Line::Solid, max = 1)]
            line: Line,
        })),
        "`max` is not an attribute of a choice field"
    );
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(label = "ゆらぎ", min = 1)]
            seed: Seed,
        })),
        "`min` is not an attribute of a seed field"
    );
}

// 型ごとに必須の属性がないと、コンパイルが止まる。
#[test]
fn each_type_needs_its_required_attributes() {
    let cases = [
        (
            quote!(#[field(min = 1, max = 3, default = 2)] points: i32,),
            "an integer field needs `label`",
        ),
        (
            quote!(#[field(label = "数", min = 1, default = 2)] points: i32,),
            "an integer field needs `max`",
        ),
        (
            quote!(#[field(label = "倍率", max = 1.0, default = 0.5)] scale: f64,),
            "a float field needs `min`",
        ),
        (
            quote!(#[field(label = "倍率", min = 0.0, max = 1.0)] scale: f64,),
            "a float field needs `default`",
        ),
        (
            quote!(#[field(label = "線")] line: Line,),
            "a choice field needs `default`",
        ),
        (
            quote!(#[field(label = "色")] fill: Color,),
            "a color field needs `default`",
        ),
        (quote!(#[field()] seed: Seed,), "a seed field needs `label`"),
    ];
    for (field, message) in cases {
        assert_eq!(arguments_error(with_field(field)), message);
    }
}

// ラベルは空でなく、1024バイトまでである。
#[test]
fn a_label_is_not_empty_and_has_at_most_1024_bytes() {
    let long = long();
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(label = "", min = 1, max = 3, default = 2)]
            points: i32,
        })),
        "a label is not empty"
    );
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(label = #long, min = 1, max = 3, default = 2)]
            points: i32,
        })),
        "a label has at most 1024 bytes"
    );
}

// 指定したフィールドの名前は、空でなく、1024バイトまでで、ほかのフィールドと重ならない。
#[test]
fn a_given_field_name_is_not_empty_has_at_most_1024_bytes_and_is_not_repeated() {
    let long = long();
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(name = "", label = "数", min = 1, max = 3, default = 2)]
            points: i32,
        })),
        "a field name is not empty"
    );
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(name = #long, label = "数", min = 1, max = 3, default = 2)]
            points: i32,
        })),
        "a field name has at most 1024 bytes"
    );
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(label = "数", min = 1, max = 3, default = 2)]
            points: i32,
            #[field(name = "points", label = "角", min = 1, max = 3, default = 2)]
            corners: i32,
        })),
        "another field already has the name `points`"
    );
}

// 最小が最大より大きいと、コンパイルが止まる。等しいときは止まらない。
#[test]
fn a_minimum_above_the_maximum_stops_the_compile() {
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(label = "数", min = 4, max = 3, default = 3)]
            points: i32,
        })),
        "`min` is above `max`"
    );
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(label = "倍率", min = 1.5, max = 1.0, default = 1.0)]
            scale: f64,
        })),
        "`min` is above `max`"
    );
    let output = expand::arguments(with_field(quote! {
        #[field(label = "数", min = 3, max = 3, default = 3)]
        points: i32,
    }))
    .to_string();
    assert!(!output.contains("compile_error"), "{output}");
}

// 範囲の外の既定値は、コンパイルを止める。
#[test]
fn a_default_outside_the_range_stops_the_compile() {
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(label = "数", min = 1, max = 3, default = 4)]
            points: i32,
        })),
        "the default is from `min` to `max`"
    );
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(label = "倍率", min = 0.0, max = 1.0, default = -0.5)]
            scale: f64,
        })),
        "the default is from `min` to `max`"
    );
}

// 有限でない小数は、コンパイルを止める。
#[test]
fn a_float_that_is_not_finite_stops_the_compile() {
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(label = "倍率", min = 0.0, max = 1e999, default = 0.5)]
            scale: f64,
        })),
        "the limits and the default of a float field are finite"
    );
}

// 8桁の16進数でない色の既定値は、コンパイルを止める。
#[test]
fn a_color_default_that_is_not_8_hex_digits_stops_the_compile() {
    for default in ["ffcc00", "ffcc00ffx", "ggcc00ff"] {
        assert_eq!(
            arguments_error(with_field(quote! {
                #[field(label = "色", default = #default)]
                fill: Color,
            })),
            "a color is 8 hex digits: red, green, blue and opacity"
        );
    }
}

// 数を書く属性に、数でないものや、型に収まらない数を書くと、コンパイルが止まる。
#[test]
fn a_number_attribute_takes_a_number_literal_that_fits_the_type() {
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(label = "数", min = "1", max = 3, default = 2)]
            points: i32,
        })),
        "expected a number literal"
    );
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(label = "数", min = 1.5, max = 3, default = 2)]
            points: i32,
        })),
        "expected an integer literal"
    );
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(label = "数", min = 1, max = 2147483648, default = 2)]
            points: i32,
        })),
        "the value does not fit in i32"
    );
    assert_eq!(
        arguments_error(with_field(quote! {
            #[field(label = "ゆらぎ", default = -1)]
            seed: Seed,
        })),
        "expected an integer literal from 0"
    );
}

// i32の端の値は、そのまま書ける。
#[test]
fn the_ends_of_i32_can_be_written() {
    let output = expand::arguments(with_field(quote! {
        #[field(label = "数", min = -2147483648, max = 2147483647, default = 0)]
        points: i32,
    }))
    .to_string();

    assert!(!output.contains("compile_error"), "{output}");
}

// フィールドは64個まで書ける。65個目は、コンパイルを止める。
#[test]
fn a_drawing_function_has_at_most_64_fields() {
    let fields = |count: usize| {
        let fields = (0..count).map(|index| {
            let ident = quote::format_ident!("field{index}");
            quote! {
                #[field(label = "数", min = 1, max = 3, default = 2)]
                #ident: i32,
            }
        });
        with_field(quote!(#(#fields)*))
    };

    assert!(
        !expand::arguments(fields(64))
            .to_string()
            .contains("compile_error")
    );
    assert_eq!(
        arguments_error(fields(65)),
        "a drawing function has at most 64 fields"
    );
}
