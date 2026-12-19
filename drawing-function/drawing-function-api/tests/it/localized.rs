use drawing_function_api::{Localized, localized_text};

fn texts(pairs: &[(&str, &str)]) -> Vec<Localized> {
    pairs
        .iter()
        .map(|(language, text)| Localized::new(language, text))
        .collect()
}

// 今の言語の文字があれば、その文字を選ぶ。
#[test]
fn picks_the_text_in_the_chosen_language() {
    let label = texts(&[("en", "Size"), ("ja", "大きさ")]);

    assert_eq!(localized_text(&label, "ja"), Some("大きさ"));
    assert_eq!(localized_text(&label, "en"), Some("Size"));
}

// 今の言語の文字がなければ、英語の文字を選ぶ。
#[test]
fn picks_english_when_the_chosen_language_is_missing() {
    let label = texts(&[("fr", "Taille"), ("en", "Size")]);

    assert_eq!(localized_text(&label, "ja"), Some("Size"));
}

// 今の言語も英語もなければ、リストの最初の文字を選ぶ。
#[test]
fn picks_the_first_text_when_neither_the_language_nor_english_is_there() {
    let label = texts(&[("fr", "Taille"), ("de", "Größe")]);

    assert_eq!(localized_text(&label, "ja"), Some("Taille"));
}

// リストが空なら、文字を選ばない。
#[test]
fn picks_nothing_from_an_empty_list() {
    assert_eq!(localized_text(&[], "ja"), None);
}

// タグは`-`より前の部分で比べる。`ja-JP`は`ja`と、`en-US`は`en`と同じに扱う。
#[test]
fn compares_the_tags_by_the_part_before_the_hyphen() {
    let label = texts(&[("en-US", "Size"), ("ja-JP", "大きさ")]);

    assert_eq!(localized_text(&label, "ja"), Some("大きさ"));
    assert_eq!(localized_text(&label, "ja-JP"), Some("大きさ"));
    assert_eq!(
        localized_text(&texts(&[("en-US", "Size")]), "ja"),
        Some("Size")
    );
    assert_eq!(localized_text(&label, "jap"), Some("Size"));
}

// 同じ言語の文字が2つあれば、前のほうを選ぶ。英語に戻るときも同じである。
#[test]
fn picks_the_earlier_text_of_a_repeated_language() {
    let label = texts(&[
        ("en", "Size"),
        ("ja", "大きさ"),
        ("ja-JP", "サイズ"),
        ("en-GB", "Bigness"),
    ]);

    assert_eq!(localized_text(&label, "ja"), Some("大きさ"));
    assert_eq!(localized_text(&label, "fr"), Some("Size"));
}

// タグは大文字と小文字を区別せずに比べる。`JA`と`Ja-JP`は`ja`と、`EN`は`en`と同じに扱う。
#[test]
fn compares_tags_without_case() {
    let list = texts(&[("Ja-JP", "日本語"), ("EN", "English")]);

    assert_eq!(localized_text(&list, "ja"), Some("日本語"));
    assert_eq!(localized_text(&list, "fr"), Some("English"));
    assert_eq!(
        localized_text(&texts(&[("JA", "日本語")]), "ja-jp"),
        Some("日本語")
    );
}
