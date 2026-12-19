use drawing_function_api::{FrameSize, Localized, SvgProblem, SvgSize, UsageProblem};
use std::path::Path;

use drawing_function_preview::model::{
    Export, Outcome, Plugin, accepts_destination, destination_folder, last_lines,
};

use crate::sample::{Broken, Framed, Sample};

fn texts(changes: &[(usize, &str)]) -> Vec<String> {
    let mut texts = Plugin::of::<Sample>().texts();
    for (index, text) in changes {
        texts[*index] = (*text).to_string();
    }
    texts
}

fn draw(changes: &[(usize, &str)]) -> Outcome {
    Plugin::of::<Sample>().draw(&texts(changes), None)
}

fn svg(changes: &[(usize, &str)]) -> String {
    match draw(changes) {
        Outcome::Picture { svg, .. } => svg,
        other => panic!("{other:?}"),
    }
}

// プレビューは、描画関数の表示名、解説、定義の順のフィールドを持つ。
#[test]
fn the_plugin_has_the_name_the_description_and_the_fields_in_the_order_of_the_definition() {
    let plugin = Plugin::of::<Sample>();

    let labels: Vec<&str> = plugin
        .fields
        .iter()
        .map(|field| &*field.label[0].text)
        .collect();
    assert_eq!(
        plugin.name,
        [Localized::new("ja", "見本"), Localized::new("en", "Sample")]
    );
    assert_eq!(
        plugin.description,
        [
            Localized::new("ja", "テストのための描画関数です。"),
            Localized::new("en", "A drawing function for the tests."),
        ]
    );
    assert_eq!(labels, ["数", "倍率", "線", "色", "ゆらぎ"]);
    assert_eq!(plugin.fields[2].label[1], Localized::new("en-US", "Line"));
    assert_eq!(plugin.problem, None);
}

// 入力欄の最初の文字は、フィールドの既定値である。既定値のないseedは0である。
#[test]
fn the_first_texts_are_the_defaults_and_zero_for_a_seed_without_a_default() {
    assert_eq!(texts(&[]), ["5", "1.5", "solid", "ff0000", "0"]);
}

// 既定値で描くと、SVGと、その大きさが返る。
#[test]
fn drawing_with_the_defaults_gives_the_svg_and_its_size() {
    let outcome = draw(&[]);

    let Outcome::Picture { svg, size } = outcome else {
        panic!("{outcome:?}");
    };
    assert!(svg.contains("fill=\"#ff0000\""));
    assert_eq!(
        size,
        SvgSize {
            width: 50.0,
            height: 50.0
        }
    );
}

// 入力欄の文字を変えると、その値が描画関数に渡る。
#[test]
fn the_values_of_the_changed_texts_reach_the_drawing_function() {
    let svg = svg(&[
        (0, "7"),
        (1, "2.25"),
        (2, "dashed"),
        (3, "00ff00"),
        (4, "42"),
    ]);

    assert!(svg.contains("width=\"70\""));
    assert!(svg.contains("fill=\"#00ff00\""));
    assert!(svg.contains("<!-- 2.25 dashed 42 -->"));
}

// 型に合わない文字や、範囲の外の値の入力欄があると、描かず、そのフィールドの名前が返る。
#[test]
fn texts_that_are_no_value_of_their_field_are_named_and_nothing_is_drawn() {
    assert_eq!(draw(&[(0, "five")]), Outcome::Unread(vec!["count".into()]));
    assert_eq!(draw(&[(0, "21")]), Outcome::Unread(vec!["count".into()]));
    assert_eq!(draw(&[(0, "")]), Outcome::Unread(vec!["count".into()]));
    assert_eq!(draw(&[(1, "4.5")]), Outcome::Unread(vec!["scale".into()]));
    assert_eq!(draw(&[(1, "NaN")]), Outcome::Unread(vec!["scale".into()]));
    assert_eq!(draw(&[(2, "dotted")]), Outcome::Unread(vec!["line".into()]));
    assert_eq!(
        draw(&[(3, "ff0000ff")]),
        Outcome::Unread(vec!["fill".into()])
    );
    assert_eq!(draw(&[(4, "-1")]), Outcome::Unread(vec!["seed".into()]));
    assert_eq!(
        draw(&[(0, "x"), (4, "y")]),
        Outcome::Unread(vec!["count".into(), "seed".into()])
    );
}

// 数の前後の空白は、無視される。
#[test]
fn spaces_around_a_number_are_ignored() {
    assert!(svg(&[(0, " 7 ")]).contains("width=\"70\""));
}

// 描画関数がバリデーションエラーを返すと、そのエラーが返る。
#[test]
fn the_validation_errors_of_the_drawing_function_are_given() {
    let Outcome::Invalid(general) = draw(&[(1, "0")]) else {
        panic!();
    };
    let Outcome::Invalid(of_field) = draw(&[(0, "11"), (2, "dashed")]) else {
        panic!();
    };

    assert_eq!(general.len(), 1);
    assert_eq!(general[0].name, "");
    assert_eq!(
        general[0].message,
        [
            Localized::new("en", "The scale cannot be 0."),
            Localized::new("ja", "倍率が0では描けません。")
        ]
    );
    assert_eq!(of_field.len(), 1);
    assert_eq!(of_field[0].name, "count");
    assert_eq!(
        of_field[0].message,
        [Localized::new("en", "破線は10個までです。")]
    );
}

// 描画関数がpanicすると、プレビューは終わらず、panicのメッセージが返る。その後も描ける。
#[test]
fn a_panic_of_the_drawing_function_gives_its_message_and_the_next_draw_works() {
    assert_eq!(
        draw(&[(0, "13")]),
        Outcome::Panic("thirteen is unlucky".to_string())
    );
    assert!(matches!(draw(&[]), Outcome::Picture { .. }));
}

// ホストが断るSVGは、その問題が返る。
#[test]
fn an_svg_that_the_host_refuses_gives_its_problem() {
    assert_eq!(draw(&[(0, "20")]), Outcome::Svg(SvgProblem::Unreadable));
}

// フィールドの定義がAPIの決まりを破っていると、その問題を持つ。
#[test]
fn fields_that_break_a_rule_of_the_api_give_the_problem() {
    assert_eq!(Plugin::of::<Broken>().problem, Some(UsageProblem::Range));
}

// payloadが文字でないpanicは、空のメッセージで返る。
#[test]
fn a_panic_without_a_text_gives_an_empty_message() {
    assert_eq!(draw(&[(0, "12")]), Outcome::Panic(String::new()));
}

// ホストが受け取らないバリデーションエラーの並び（64個より多い）は、そのことが返る。
#[test]
fn more_validation_errors_than_the_host_takes_are_refused() {
    assert_eq!(draw(&[(0, "11")]), Outcome::Errors);
}

// ホストが受け取るちょうど64個のバリデーションエラーは、そのまま返る。名前か文が1024バイトを超えると、断られる。
#[test]
fn validation_errors_within_the_limits_of_the_host_are_given_and_a_long_text_is_refused() {
    use drawing_function_api::ValidationError;
    use drawing_function_preview::model::host_takes;
    let error = |name: &str, message: &str| ValidationError {
        name: name.to_string(),
        message: vec![Localized::new("en", message)],
    };
    let long = "a".repeat(1025);

    assert!(host_takes(&vec![error("", "x"); 64]));
    assert!(!host_takes(&vec![error("", "x"); 65]));
    assert!(!host_takes(&[]));
    assert!(host_takes(&[error(&long[..1024], &long[..1024])]));
    assert!(!host_takes(&[error(&long, "x")]));
    assert!(!host_takes(&[error("x", &long)]));
}

// ホストは、文のリストが空のエラーを受け取る。言語の数が16を超える文と、1024バイトを超える言語のタグは、断られる。
#[test]
fn the_host_takes_an_empty_message_and_refuses_too_many_languages_or_a_long_tag() {
    use drawing_function_api::ValidationError;
    use drawing_function_preview::model::host_takes;
    let error = |message: Vec<Localized>| ValidationError {
        name: String::new(),
        message,
    };
    let languages = |count: usize| {
        (0..count)
            .map(|i| Localized::new(&format!("x{i}"), "m"))
            .collect()
    };
    let tag = |length: usize| vec![Localized::new(&"a".repeat(length), "m")];

    assert!(host_takes(&[error(Vec::new())]));
    assert!(host_takes(&[error(languages(16))]));
    assert!(!host_takes(&[error(languages(17))]));
    assert!(host_takes(&[error(tag(1024))]));
    assert!(!host_takes(&[error(tag(1025))]));
}

// ホストが断るSVG（長すぎる、入れ子が深すぎる、描く量が多すぎる）は、その問題が返る。
#[test]
fn an_svg_over_a_limit_of_the_host_gives_its_problem() {
    assert_eq!(draw(&[(0, "17")]), Outcome::Svg(SvgProblem::TooLong));
    assert_eq!(draw(&[(0, "18")]), Outcome::Svg(SvgProblem::TooDeep));
    assert_eq!(draw(&[(0, "16")]), Outcome::Svg(SvgProblem::TooMuchToDraw));
}

// 空のエクスポート先と、「/」で区切った名前は、受け付けられる。
#[test]
fn an_empty_destination_and_names_separated_by_slashes_are_accepted() {
    for subfolder in ["", "shapes", "shapes/stars", "my shapes/a.b", "a-b/c_d"] {
        assert!(accepts_destination(subfolder), "{subfolder:?}");
    }
}

// 「/」か「-」で始まるエクスポート先と、「..」「\」「:」を含むエクスポート先は、断られる。
#[test]
fn a_destination_that_starts_with_a_slash_or_a_hyphen_or_holds_dots_a_backslash_or_a_colon_is_refused()
 {
    for subfolder in [
        "/shapes",
        "-shapes",
        "..",
        "shapes/..",
        "shapes/../stars",
        "a..b",
        "shapes\\stars",
        "C:",
        "shapes:stars",
    ] {
        assert!(!accepts_destination(subfolder), "{subfolder:?}");
    }
}

// 空のエクスポート先のフォルダーは、プラグインのフォルダーそのものである。
#[test]
fn the_folder_of_an_empty_destination_is_the_plugin_folder_itself() {
    let plugins = Path::new("home").join("plugins");

    assert_eq!(destination_folder(&plugins, ""), plugins);
}

// エクスポート先のフォルダーは、プラグインのフォルダーの下に、「/」で区切った名前を順につないだものである。
#[test]
fn the_folder_of_a_destination_joins_its_names_under_the_plugin_folder() {
    let plugins = Path::new("home").join("plugins");

    assert_eq!(
        destination_folder(&plugins, "shapes/stars"),
        plugins.join("shapes").join("stars")
    );
    assert_eq!(
        destination_folder(&plugins, "shapes//stars/"),
        plugins.join("shapes").join("stars")
    );
}

// 長い出力は、終わりの行だけが残る。前後の空白の行は除かれる。
#[test]
fn a_long_output_keeps_only_its_last_lines_without_the_blank_lines_around_it() {
    assert_eq!(last_lines("\n one\ntwo\nthree\n\n", 2), "two\nthree");
    assert_eq!(last_lines("one\r\ntwo\r\n", 5), "one\ntwo");
    assert_eq!(last_lines("  \n", 3), "");
}

// エクスポートの結果は、成功ならコピーしたファイルのパスを、失敗なら理由を持つ状態になる。
#[test]
fn the_result_of_an_export_becomes_the_state_with_the_copied_file_or_with_the_reason() {
    let file = Path::new("plugins").join("sample.wasm");

    assert_eq!(Export::from(Ok(file.clone())), Export::Done(file));
    assert_eq!(
        Export::from(Err("no build".to_owned())),
        Export::Failed("no build".to_owned())
    );
}

// 枠の大きさを渡して描くと、描画関数は、その枠の大きさで描く。
#[test]
fn drawing_with_a_frame_size_draws_in_that_frame() {
    let outcome = Plugin::of::<Framed>().draw(&[], FrameSize::new(300., 200.));

    let Outcome::Picture { size, .. } = outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!(
        size,
        SvgSize {
            width: 300.0,
            height: 200.0
        }
    );
}
