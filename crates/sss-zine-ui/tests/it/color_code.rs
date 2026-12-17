use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::sheet_settings::show_settings;
use super::sheet_size_dialog::{color_code_area, color_code_field, type_color_code};
use super::sheet_view::{area_of, assert_near, cancelled_dialogs, start_new_sheet};

fn new_sheet_dialog(dir: &TempDir) -> TestingRunner {
    start_new_sheet(dir.path(), (1024., 768.), 1., cancelled_dialogs())
}

// 新規作成のダイアログの色のコードの欄に7字を打った後、8字目を打っても、欄は7字のままである。
#[test]
fn eighth_character_in_the_new_sheet_color_code_is_not_taken() {
    let dir = TempDir::new().unwrap();
    let mut runner = new_sheet_dialog(&dir);
    type_color_code(&mut runner, "#ff0000");

    runner.write_text("1");

    assert_eq!(color_code_field(&runner).text, "#ff0000");
}

// 台紙の設定のダイアログの色のコードの欄に7字を打った後、8字目を打っても、欄は7字のままである。
#[test]
fn eighth_character_in_the_settings_color_code_is_not_taken() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_color_code(&mut runner, "#00ff00");

    runner.write_text("1");

    assert_eq!(color_code_field(&runner).text, "#00ff00");
}

// IMEの確定のように、1回で届く文字列で欄が7字を超えるときは、その文字列は1字も入らない。7字に切り詰めて入れることはしない。
#[test]
fn input_that_would_pass_seven_characters_at_once_is_not_taken_at_all() {
    let dir = TempDir::new().unwrap();
    let mut runner = new_sheet_dialog(&dir);
    type_color_code(&mut runner, "#ff00");

    runner.write_text("0000");

    assert_eq!(color_code_field(&runner).text, "#ff00");
}

pub(super) fn shown_code_width(runner: &TestingRunner, code: &str) -> f32 {
    runner
        .find_many(|node, element| {
            sss_zine_ui::paragraph_of(element)
                .filter(|paragraph| {
                    paragraph
                        .spans
                        .iter()
                        .map(|span| span.text.to_string())
                        .collect::<String>()
                        == code
                })
                .map(|_| area_of(&node).width)
        })
        .into_iter()
        .next()
        .expect("missing the color code text")
}

// 色のコードの欄の幅を決めるために置いた見本の文字（「#」と、16進数の数字を6字並べたもの）は、どれも読み上げから隠れている。
#[test]
fn sample_codes_that_size_the_field_are_hidden_from_screen_readers() {
    let dir = TempDir::new().unwrap();
    let runner = show_settings(&dir);

    let samples: Vec<bool> = runner
        .find_many(|_, element| {
            Label::try_downcast(element)
                .filter(|label| is_sample_code(&label.text))
                .map(|label| label.accessibility.builder.is_hidden())
        })
        .into_iter()
        .collect();

    assert!(!samples.is_empty());
    assert!(samples.iter().all(|hidden| *hidden), "{samples:?}");
}

fn is_sample_code(text: &str) -> bool {
    text == "#"
        || (text.chars().count() == 6
            && text.chars().all(|digit| digit.is_ascii_hexdigit())
            && text.chars().all(|digit| text.starts_with(digit)))
}

// いちばん幅の広い7字の色のコード「#DDDDDD」も、内側の余白を含めて、欄の幅に切れずに収まる。16進数の数字と、大文字と小文字の英字のうち、いちばん幅が広いのは「D」である。
#[test]
fn widest_color_code_fits_in_the_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);

    type_color_code(&mut runner, "#DDDDDD");

    let field = color_code_area(&runner).unwrap();
    assert!(shown_code_width(&runner, "#DDDDDD") <= field.width);
    assert!(field.width < 100.);
}

fn sample_width(runner: &TestingRunner, is_wanted: impl Fn(&str) -> bool) -> f32 {
    runner
        .find_many(|node, element| {
            Label::try_downcast(element)
                .filter(|label| is_sample_code(&label.text) && is_wanted(&label.text))
                .map(|_| area_of(&node).width)
        })
        .into_iter()
        .fold(0., f32::max)
}

// 色のコードの欄の幅は、いちばん幅の広い見本の文字の幅に、左右の余白の6pxずつを足して、小数を切り上げた幅である。
#[test]
fn color_code_field_is_as_wide_as_the_widest_sample_code_with_six_px_on_each_side() {
    let dir = TempDir::new().unwrap();
    let runner = show_settings(&dir);

    let widest =
        sample_width(&runner, |text| text == "#") + sample_width(&runner, |text| text != "#");

    let field = color_code_area(&runner).unwrap();
    assert!(widest > 0.);
    assert_near(field.width, (widest + 12.).ceil());
}
