use drawing_function_api::{
    ChoiceItem, Field, FieldType, Localized, UsageInfo, UsageProblem, check_usage, limits,
};

fn en(text: &str) -> Vec<Localized> {
    vec![Localized::new("en", text)]
}

fn field(name: &str, field_type: FieldType) -> Field {
    Field {
        name: name.to_string(),
        label: en("Label"),
        field_type,
    }
}

fn info(fields: Vec<Field>) -> UsageInfo {
    UsageInfo {
        plugin_version: 1,
        fields,
    }
}

fn integer(min: i32, max: i32, default: i32) -> FieldType {
    FieldType::Integer { min, max, default }
}

fn float(min: f64, max: f64, default: f64) -> FieldType {
    FieldType::Float { min, max, default }
}

fn item(value: &str, label: &str) -> ChoiceItem {
    ChoiceItem {
        value: value.to_string(),
        label: en(label),
    }
}

fn choice(items: Vec<ChoiceItem>, default: &str) -> FieldType {
    FieldType::Choice {
        items,
        default: default.to_string(),
    }
}

fn color(default: &str) -> FieldType {
    FieldType::Color {
        default: default.to_string(),
    }
}

fn problem(fields: Vec<Field>) -> Result<(), UsageProblem> {
    check_usage(&info(fields), None)
}

// 5つの型のフィールドを持つ、決まりに合うusageは通る。
#[test]
fn accepts_a_usage_with_a_field_of_each_type() {
    let fields = vec![
        field("points", integer(3, 20, 5)),
        field("ratio", float(0.1, 1.0, 0.4)),
        field(
            "corner",
            choice(
                vec![item("sharp", "Sharp"), item("round", "Round")],
                "round",
            ),
        ),
        field("fill", color("ffD700")),
        field("seed", FieldType::Seed { default: None }),
    ];

    assert_eq!(problem(fields), Ok(()));
}

// フィールドのないusageは通る。引数のない描画関数である。
#[test]
fn accepts_a_usage_without_fields() {
    assert_eq!(problem(vec![]), Ok(()));
}

// プラグインバージョンが0のusageは通らない。
#[test]
fn rejects_the_plugin_version_zero() {
    let usage = UsageInfo {
        plugin_version: 0,
        fields: vec![],
    };

    assert_eq!(check_usage(&usage, None), Err(UsageProblem::PluginVersion));
}

// 渡したプラグインバージョンと違う番号を返したusageは通らない。
#[test]
fn rejects_a_plugin_version_other_than_the_requested_one() {
    assert_eq!(
        check_usage(&info(vec![]), Some(2)),
        Err(UsageProblem::PluginVersion)
    );
    assert_eq!(check_usage(&info(vec![]), Some(1)), Ok(()));
}

// 名前が空のフィールドは通らない。
#[test]
fn rejects_an_empty_field_name() {
    assert_eq!(
        problem(vec![field("", integer(0, 1, 0))]),
        Err(UsageProblem::FieldName)
    );
}

// 名前が重なるフィールドは通らない。
#[test]
fn rejects_two_fields_with_the_same_name() {
    let fields = vec![
        field("size", integer(0, 1, 0)),
        field("size", color("000000")),
    ];

    assert_eq!(problem(fields), Err(UsageProblem::FieldName));
}

// ラベルのリストが空のフィールドは通らない。
#[test]
fn rejects_an_empty_label_list() {
    let mut no_label = field("size", integer(0, 1, 0));
    no_label.label = Vec::new();

    assert_eq!(problem(vec![no_label]), Err(UsageProblem::FieldLabel));
}

// ラベルの文字が、どれかの言語で空のフィールドは通らない。
#[test]
fn rejects_a_label_with_an_empty_text_in_one_language() {
    let mut half = field("size", integer(0, 1, 0));
    half.label = vec![Localized::new("en", "Size"), Localized::new("ja", "")];

    assert_eq!(problem(vec![half]), Err(UsageProblem::FieldLabel));
}

// 英語と日本語のラベルを持つフィールドと項目は通る。
#[test]
fn accepts_labels_in_two_languages() {
    let both = vec![Localized::new("en", "Size"), Localized::new("ja", "大きさ")];
    let mut sized = field("size", choice(vec![item("a", "A")], "a"));
    sized.label = both.clone();
    if let FieldType::Choice { items, .. } = &mut sized.field_type {
        items[0].label = both;
    }

    assert_eq!(problem(vec![sized]), Ok(()));
}

// 最小値が最大値より大きい整数と小数は通らない。最小値と最大値が同じなら通る。
#[test]
fn rejects_a_minimum_above_the_maximum() {
    assert_eq!(
        problem(vec![field("a", integer(2, 1, 2))]),
        Err(UsageProblem::Range)
    );
    assert_eq!(
        problem(vec![field("a", float(2.0, 1.0, 2.0))]),
        Err(UsageProblem::Range)
    );
    assert_eq!(problem(vec![field("a", integer(2, 2, 2))]), Ok(()));
    assert_eq!(problem(vec![field("a", float(2.0, 2.0, 2.0))]), Ok(()));
}

// 小数の最小値、最大値、初期値が有限でないものは通らない。
#[test]
fn rejects_a_float_that_is_not_finite() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            problem(vec![field("a", float(bad, 1.0, 1.0))]),
            Err(UsageProblem::NotFinite)
        );
        assert_eq!(
            problem(vec![field("a", float(0.0, bad, 0.0))]),
            Err(UsageProblem::NotFinite)
        );
        assert_eq!(
            problem(vec![field("a", float(0.0, 1.0, bad))]),
            Err(UsageProblem::NotFinite)
        );
    }
}

// 初期値が最小値と最大値の間にない整数と小数は通らない。端の値は通る。
#[test]
fn rejects_a_default_outside_the_range() {
    assert_eq!(
        problem(vec![field("a", integer(1, 3, 0))]),
        Err(UsageProblem::Default)
    );
    assert_eq!(
        problem(vec![field("a", integer(1, 3, 4))]),
        Err(UsageProblem::Default)
    );
    assert_eq!(
        problem(vec![field("a", float(1.0, 3.0, 0.5))]),
        Err(UsageProblem::Default)
    );
    assert_eq!(
        problem(vec![field("a", float(1.0, 3.0, 3.5))]),
        Err(UsageProblem::Default)
    );
    assert_eq!(
        problem(vec![
            field("a", integer(1, 3, 1)),
            field("b", integer(1, 3, 3))
        ]),
        Ok(())
    );
    assert_eq!(
        problem(vec![
            field("a", float(1.0, 3.0, 1.0)),
            field("b", float(1.0, 3.0, 3.0))
        ]),
        Ok(())
    );
}

// 項目のない列挙は通らない。
#[test]
fn rejects_a_choice_without_items() {
    assert_eq!(
        problem(vec![field("a", choice(vec![], ""))]),
        Err(UsageProblem::ChoiceItems)
    );
}

// 項目の値が空か、重なる列挙は通らない。
#[test]
fn rejects_an_empty_or_repeated_item_value() {
    let empty = choice(vec![item("", "Empty")], "");
    let repeated = choice(vec![item("a", "A"), item("a", "B")], "a");

    assert_eq!(
        problem(vec![field("a", empty)]),
        Err(UsageProblem::ChoiceItems)
    );
    assert_eq!(
        problem(vec![field("a", repeated)]),
        Err(UsageProblem::ChoiceItems)
    );
}

// 項目のラベルのリストが空か、ラベルの文字が空の列挙は通らない。
#[test]
fn rejects_an_empty_item_label() {
    let mut no_label = item("a", "A");
    no_label.label = Vec::new();

    assert_eq!(
        problem(vec![field("a", choice(vec![no_label], "a"))]),
        Err(UsageProblem::ChoiceItems)
    );
    assert_eq!(
        problem(vec![field("a", choice(vec![item("a", "")], "a"))]),
        Err(UsageProblem::ChoiceItems)
    );
}

// 初期値がどの項目の値でもない列挙は通らない。大文字と小文字を区別する。
#[test]
fn rejects_a_choice_default_that_is_no_item() {
    let other_case = choice(vec![item("round", "Round")], "Round");

    assert_eq!(
        problem(vec![field("a", other_case)]),
        Err(UsageProblem::Default)
    );
}

// 初期値が16進数6桁でないcolorは通らない。不透明度を足した8桁も通らない。
#[test]
fn rejects_a_color_default_that_is_not_six_hex_digits() {
    for bad in [
        "",
        "FFD70",
        "FFD7000",
        "FFD700FF",
        "#FFD700",
        "GGD700",
        "ＦＦD700",
        "ＦＦ",
    ] {
        assert_eq!(
            problem(vec![field("a", color(bad))]),
            Err(UsageProblem::Default),
            "{bad}"
        );
    }
}

// フィールドの数が上限を超えるusageは通らない。上限ちょうどは通る。
#[test]
fn rejects_more_fields_than_the_limit() {
    let fields = |count: usize| {
        (0..count)
            .map(|i| field(&format!("f{i}"), integer(0, 1, 0)))
            .collect()
    };

    assert_eq!(problem(fields(limits::FIELDS)), Ok(()));
    assert_eq!(
        problem(fields(limits::FIELDS + 1)),
        Err(UsageProblem::Limit)
    );
}

// 項目の数が上限を超える列挙は通らない。上限ちょうどは通る。
#[test]
fn rejects_more_items_than_the_limit() {
    let items = |count: usize| (0..count).map(|i| item(&format!("v{i}"), "L")).collect();

    assert_eq!(
        problem(vec![field("a", choice(items(limits::CHOICE_ITEMS), "v0"))]),
        Ok(())
    );
    assert_eq!(
        problem(vec![field(
            "a",
            choice(items(limits::CHOICE_ITEMS + 1), "v0")
        )]),
        Err(UsageProblem::Limit)
    );
}

// 名前、ラベル、項目の値、項目のラベルが、長さの上限を超えるusageは通らない。上限ちょうどは通る。
#[test]
fn rejects_a_text_longer_than_the_limit() {
    let fits = "a".repeat(limits::TEXT_BYTES);
    let long = "a".repeat(limits::TEXT_BYTES + 1);
    let labelled = |label: &str| {
        let mut labelled = field("a", integer(0, 1, 0));
        labelled.label = en(label);
        labelled
    };

    assert_eq!(problem(vec![field(&fits, integer(0, 1, 0))]), Ok(()));
    assert_eq!(problem(vec![labelled(&fits)]), Ok(()));
    assert_eq!(
        problem(vec![field("a", choice(vec![item(&fits, &fits)], &fits))]),
        Ok(())
    );
    assert_eq!(
        problem(vec![field(&long, integer(0, 1, 0))]),
        Err(UsageProblem::Limit)
    );
    assert_eq!(problem(vec![labelled(&long)]), Err(UsageProblem::Limit));
    assert_eq!(
        problem(vec![field("a", choice(vec![item(&long, "L")], &long))]),
        Err(UsageProblem::Limit)
    );
    assert_eq!(
        problem(vec![field("a", choice(vec![item("v", &long)], "v"))]),
        Err(UsageProblem::Limit)
    );
}

// ラベルの言語のタグが長さの上限を超えるか、ラベルの言語の数が上限を超えるusageは通らない。上限ちょうどは通る。
#[test]
fn rejects_a_label_with_a_long_tag_or_too_many_languages() {
    let labelled = |label: Vec<Localized>| {
        let mut labelled = field("a", integer(0, 1, 0));
        labelled.label = label;
        labelled
    };
    let texts = |count: usize| {
        (0..count)
            .map(|i| Localized::new(&format!("x{i}"), "L"))
            .collect::<Vec<_>>()
    };
    let tag = |length: usize| vec![Localized::new(&"a".repeat(length), "L")];

    assert_eq!(problem(vec![labelled(texts(limits::TEXTS))]), Ok(()));
    assert_eq!(problem(vec![labelled(tag(limits::TEXT_BYTES))]), Ok(()));
    assert_eq!(
        problem(vec![labelled(texts(limits::TEXTS + 1))]),
        Err(UsageProblem::Limit)
    );
    assert_eq!(
        problem(vec![labelled(tag(limits::TEXT_BYTES + 1))]),
        Err(UsageProblem::Limit)
    );
    let mut item = item("v", "L");
    item.label = texts(limits::TEXTS + 1);
    assert_eq!(
        problem(vec![field("a", choice(vec![item], "v"))]),
        Err(UsageProblem::Limit)
    );
}
