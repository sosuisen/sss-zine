//! The tests of the derive macros of drawing-function-sdk.
//!
//! Each case in `tests/compile_fail/` is a small crate that must not compile. Its `.stderr`
//! file holds the error that the compiler gives, with the place that the error points at.
//! Each case in `tests/pass/` must compile and run.

fn fail(cases: &[&str]) {
    let tests = trybuild::TestCases::new();
    for case in cases {
        tests.compile_fail(format!("tests/compile_fail/{case}.rs"));
    }
}

fn pass(cases: &[&str]) {
    let tests = trybuild::TestCases::new();
    for case in cases {
        tests.pass(format!("tests/pass/{case}.rs"));
    }
}

// Argumentsは、名前のあるフィールドを持ち、ジェネリックでない構造体にだけ作れる。
#[test]
fn arguments_are_derived_only_for_a_struct_with_named_fields_and_no_generic_parameters() {
    fail(&[
        "arguments_for_an_enum",
        "arguments_with_unnamed_fields",
        "arguments_with_a_generic_parameter",
    ]);
}

// 構造体には、drawing_functionの属性が1つ要る。属性には、文字列の名前とプラグインバージョンが要る。知らない属性と、2回書いた属性は、コンパイルを止める。
#[test]
fn the_struct_needs_one_attribute_with_a_string_name_and_a_plugin_version_and_no_unknown_or_repeated_key()
 {
    fail(&[
        "function_without_its_attribute",
        "function_attribute_twice",
        "function_without_a_name",
        "function_without_a_plugin_version",
        "function_with_an_unknown_key",
        "function_key_twice",
        "function_name_not_a_string",
    ]);
}

// 属性には、文字列の名前空間が要る。名前空間は、小文字、数字、「-」でできた1文字から39文字の文字で、「-」で始まらず、「-」で終わらない。
#[test]
fn the_struct_needs_a_namespace_that_follows_the_rule_of_the_api() {
    fail(&[
        "function_without_a_namespace",
        "function_namespace_not_a_string",
        "function_namespace_empty",
        "function_namespace_in_upper_case",
        "function_namespace_too_long",
        "function_namespace_with_a_hyphen_at_its_start",
        "function_namespace_with_a_hyphen_at_its_end",
    ]);
}

// 描画関数の名前は空でなく、名前と解説は1024バイトまでである。プラグインバージョンは1以上の整数である。
#[test]
fn the_name_and_the_description_and_the_plugin_version_follow_the_rules_of_the_api() {
    fail(&[
        "function_name_empty",
        "function_name_too_long",
        "function_description_too_long",
        "plugin_version_zero",
        "plugin_version_negative",
    ]);
}

// フィールドには、fieldの属性が1つ要る。型が使わない属性と、2回書いた属性は、コンパイルを止める。
#[test]
fn a_field_needs_one_field_attribute_with_only_the_keys_of_its_type() {
    fail(&[
        "field_without_its_attribute",
        "field_attribute_twice",
        "field_key_twice",
        "color_field_with_min",
        "choice_field_with_max",
        "seed_field_with_min",
    ]);
}

// 型ごとに必須の属性がないと、コンパイルが止まる。ラベルはどの型にも要り、整数と小数には範囲と既定値が、選択と色には既定値が要る。
#[test]
fn each_type_needs_its_required_attributes() {
    fail(&[
        "integer_field_without_a_label",
        "integer_field_without_min",
        "integer_field_without_max",
        "integer_field_without_a_default",
        "float_field_without_min",
        "float_field_without_max",
        "float_field_without_a_default",
        "choice_field_without_a_default",
        "color_field_without_a_default",
        "seed_field_without_a_label",
    ]);
}

// ラベルとフィールドの名前は、空でなく、1024バイトまでである。フィールドの名前は、ほかのフィールドと重ならない。
#[test]
fn labels_and_field_names_are_not_empty_have_at_most_1024_bytes_and_names_are_not_repeated() {
    fail(&[
        "label_empty",
        "label_too_long",
        "field_name_empty",
        "field_name_too_long",
        "field_name_repeated",
    ]);
}

// 最小が最大より大きいとき、既定値が範囲の外にあるとき、小数が有限でないときは、コンパイルが止まる。
#[test]
fn a_range_with_its_default_follows_the_rules_of_the_api() {
    fail(&[
        "min_above_max",
        "float_min_above_max",
        "integer_default_outside_the_range",
        "float_default_outside_the_range",
        "float_not_finite",
    ]);
}

// 6桁の16進数でない色の既定値は、コンパイルを止める。不透明度を足した8桁も止める。
#[test]
fn a_color_default_that_is_not_6_hex_digits_stops_the_compile() {
    fail(&[
        "color_default",
        "color_default_with_seven_digits",
        "color_default_not_hex",
    ]);
}

// 数を書く属性に、数でないものや、型に収まらない数を書くと、コンパイルが止まる。
#[test]
fn a_number_attribute_takes_a_number_literal_that_fits_the_type() {
    fail(&[
        "integer_from_a_string",
        "integer_from_a_float",
        "integer_outside_i32",
        "seed_default_negative",
    ]);
}

// 型は、パスの最後の名前で決まる。Color、Seedという名前の型は、SDKの色とシードとして扱われ、それ以外の型でないときは、型の所でコンパイルが止まる。i32、f64、Color、Seedでない型のフィールドは、選択のフィールドである。選択のフィールドの型は、Choiceを付けた列挙型であり、既定値は、その列挙型の列挙子である。
#[test]
fn a_type_is_known_by_its_last_name_and_any_other_type_is_a_choice_of_an_enum_with_choice() {
    fail(&[
        "own_enum_named_color",
        "own_type_named_seed",
        "not_a_choice",
        "tuple_field",
        "choice_default_of_another_type",
    ]);
}

// フィールドは64個までである。
#[test]
fn a_drawing_function_has_at_most_64_fields() {
    fail(&["too_many_fields"]);
}

// 型つきの名前にない名前を書くと、コンパイルが止まる。
#[test]
fn a_name_that_is_not_a_field_stops_the_compile() {
    fail(&["unknown_field_name"]);
}

// Choiceは、データを持たない列挙子が1つ以上ある、ジェネリックでない列挙型にだけ作れる。
#[test]
fn a_choice_is_derived_only_for_an_enum_with_items_without_data_and_no_generic_parameters() {
    fail(&[
        "choice_for_a_struct",
        "choice_with_a_generic_parameter",
        "choice_without_items",
        "choice_item_with_data",
    ]);
}

// 選択の項目には、ラベルが1つ要る。値の指定は1つまでである。
#[test]
fn an_item_needs_one_label_and_at_most_one_value() {
    fail(&[
        "choice_item_without_a_label",
        "choice_label_twice",
        "choice_value_twice",
    ]);
}

// 項目のラベルと値は、空でなく、1024バイトまでである。値は、ほかの項目と重ならない。項目は256個までである。
#[test]
fn the_items_follow_the_rules_of_the_api() {
    fail(&[
        "choice_label_empty",
        "choice_value_empty",
        "choice_label_too_long",
        "choice_value_too_long",
        "repeated_choice_value",
        "too_many_choice_items",
    ]);
}

// 上限ちょうどのもの（1024バイトの文字、64個のフィールド、256個の項目、i32の端、最小と等しい最大）と、大文字と小文字だけが違う値は、コンパイルでき、そのまま定義される。
#[test]
fn what_is_just_at_the_limits_and_values_that_differ_only_in_case_compile() {
    pass(&[
        "texts_of_1024_bytes",
        "64_fields_and_256_items",
        "limits_that_meet",
        "values_that_differ_in_case",
    ]);
}

// 別のモジュールの選択、別名のパスの色とシード、括弧やマクロの中の型、大文字の色、valuesという名前のフィールドも、コンパイルでき、定義され、読み取られる。
#[test]
fn types_by_other_paths_and_a_field_named_values_are_defined_and_read() {
    pass(&["paths_and_names"]);
}

// ラベルは、言語のタグを付けた`en`と`ja`で書ける。ほかの言語、同じ言語の2回、文字のないラベル、どれかの言語で空の文字は、コンパイルを止める。
#[test]
fn a_label_takes_texts_in_english_and_japanese_once_each_and_not_empty() {
    fail(&[
        "label_in_an_unknown_language",
        "label_language_twice",
        "label_without_a_text",
        "label_empty_in_japanese",
        "choice_label_empty_in_japanese",
    ]);
}

// 長すぎるラベルのエラーは、長すぎる言語の文字を指す。空の文字と長すぎる文字が両方あれば、長すぎる文字を指す。
#[test]
fn a_label_that_is_too_long_points_at_the_text_that_is_too_long() {
    fail(&["label_too_long_in_japanese", "label_empty_and_too_long"]);
}

// 描画関数の名前と解説は、言語のタグを付けた`en`と`ja`で書ける。ほかの言語、同じ言語の2回、文字のない名前と解説、どれかの言語で空の文字は、コンパイルを止め、誤りの文字を指す。
#[test]
fn a_name_and_a_description_take_texts_in_english_and_japanese_once_each_and_not_empty() {
    fail(&[
        "function_name_in_an_unknown_language",
        "function_name_language_twice",
        "function_name_without_a_text",
        "function_name_empty_in_japanese",
        "function_description_in_an_unknown_language",
        "function_description_without_a_text",
        "function_description_empty",
        "function_description_empty_in_japanese",
    ]);
}

// 長すぎる名前と解説のエラーは、長すぎる言語の文字を指す。空の文字と長すぎる文字が両方あれば、長すぎる文字を指す。
#[test]
fn a_name_or_a_description_that_is_too_long_points_at_the_text_that_is_too_long() {
    fail(&[
        "function_name_too_long_in_japanese",
        "function_description_too_long_in_japanese",
    ]);
}

// タグを付けた名前と解説は、書いた順の言語の文字になる。タグのない名前と解説は、英語の文字になる。
#[test]
fn tagged_names_and_descriptions_keep_their_order_and_untagged_ones_are_english() {
    pass(&["names_in_two_languages"]);
}

// タグを付けたラベルは、書いた順の言語の文字になる。タグのないラベルは、英語の文字になる。
#[test]
fn tagged_labels_keep_their_order_and_an_untagged_label_is_english() {
    pass(&["labels_in_two_languages"]);
}
