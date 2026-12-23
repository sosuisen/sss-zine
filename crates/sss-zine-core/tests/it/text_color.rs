use std::path::PathBuf;

use sss_zine_core::{Effect, Event, FileEffect, Model, Selection, TextSelectedEvent};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, RgbColor, SheetSize, read_zine};

use super::creating::{create_sheet, replace_sheet};
use super::font_family::change_font_family;
use super::images::{drop_at, images_of, model_with_sheet, png};
use super::saving::{manifest, saved, written};
use super::text::{add_text, texts_of};

const RED: RgbColor = RgbColor::new(200, 30, 40);
const NAVY: RgbColor = RgbColor::new(0, 0, 128);

fn change_color(model: &mut Model, color: RgbColor) -> Vec<Effect> {
    model
        .selected_text_mut()
        .expect("a text object is selected")
        .handle(TextSelectedEvent::ColorChanged(color))
}

fn colors(model: &Model) -> Vec<RgbColor> {
    texts_of(model).iter().map(|text| text.color()).collect()
}

fn written_settings(effects: &[Effect]) -> String {
    let [Effect::File(FileEffect::WriteSettings(content))] = effects else {
        panic!("{effects:?}");
    };
    content.clone()
}

fn model_after_launch(settings: &str) -> Model {
    let mut model = Model::new(Some(settings));
    let size = model.last_sheet_size();
    create_sheet(&mut model, size);
    model
}

// 初めての起動で足したテキストオブジェクトの文字の色は、黒である。
#[test]
fn new_text_object_is_black_on_the_first_launch() {
    let mut model = model_with_sheet();

    add_text(&mut model);

    assert_eq!(colors(&model), [RgbColor::BLACK]);
}

// 文字の色が変わるのは、選択されているテキストオブジェクトだけである。ほかのオブジェクト、文字、フォント、選択は変わらない。
#[test]
fn color_changes_only_on_the_selected_text_object() {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("sample.png", 20, 10), 500., 400.);
    add_text(&mut model);
    let selected = add_text(&mut model);
    let image = images_of(&model)[0].clone();
    let before = texts_of(&model);

    change_color(&mut model, RED);

    assert_eq!(colors(&model), [RgbColor::BLACK, RED]);
    let after = texts_of(&model);
    assert_eq!(after[0], before[0]);
    assert_eq!(after[1].text(), before[1].text());
    assert_eq!(after[1].font_size(), before[1].font_size());
    assert_eq!(after[1].font_family(), before[1].font_family());
    assert_eq!(images_of(&model), [image]);
    assert_eq!(model.selection(), Selection::TextSelected(selected));
}

// 文字の色を変えると、保存していない変更になる。
#[test]
fn changed_color_is_an_unsaved_change() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    written(&mut model, true);

    change_color(&mut model, RED);

    assert!(model.has_unsaved_changes());
}

// テキストオブジェクトの今の色を選んでも、色を覚えて設定のファイルに書く中身を返す。テキストオブジェクトは変わらず、保存していない変更にも、描き手の操作にも数えないので、保存の失敗は消えない。
#[test]
fn choosing_the_current_color_is_not_an_unsaved_change_and_keeps_the_save_failure() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    written(&mut model, true);
    let saved_sheet = model.sheet().cloned();
    written(&mut model, false);

    let effects = change_color(&mut model, RgbColor::BLACK);

    written_settings(&effects);
    assert_eq!(model.sheet().cloned(), saved_sheet);
    assert!(!model.has_unsaved_changes());
    assert!(model.has_save_failed());
    change_color(&mut model, RED);
    assert!(!model.has_save_failed());
}

// 文字の色は、テキストオブジェクトの項目に、小文字の色のコードで保存される。
#[test]
fn changed_color_is_saved_in_the_manifest_as_a_lowercase_code() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    add_text(&mut model);
    change_color(&mut model, RgbColor::new(0xab, 0xcd, 0xef));

    let manifest = manifest(&saved(&mut model));

    assert_eq!(manifest["objects"][0]["color"], "#000000");
    assert_eq!(manifest["objects"][1]["color"], "#abcdef");
}

// 保存した文字の色は、読み解いても同じである。
#[test]
fn saved_color_is_read_back_as_it_was() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    add_text(&mut model);
    change_color(&mut model, RED);

    let read = read_zine(&saved(&mut model), MAX_SAVE_FILE_SIZE).unwrap();

    let colors: Vec<_> = read
        .objects()
        .iter()
        .map(|object| object.as_text().unwrap().color())
        .collect();
    assert_eq!(colors, [RgbColor::BLACK, RED]);
}

// 新しいテキストオブジェクトは、最後に選んだ文字の色で始まる。
#[test]
fn new_text_object_starts_with_the_color_chosen_last() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    change_color(&mut model, RED);
    change_color(&mut model, NAVY);

    add_text(&mut model);

    assert_eq!(colors(&model), [NAVY, NAVY]);
}

// 文字の色を選ぶと、モデルは、設定のファイルに書く中身を、エフェクトで返す。その中身から始めたモデルでは、新しいテキストオブジェクトがその色で始まり、台紙のサイズとフォントも変わらない。
#[test]
fn chosen_color_is_returned_as_settings_and_used_on_the_next_launch() {
    let mut first = model_with_sheet();
    add_text(&mut first);
    change_font_family(&mut first, Some("Sample Serif"));

    let effects = change_color(&mut first, RED);

    let mut second = model_after_launch(&written_settings(&effects));
    assert_eq!(second.last_sheet_size(), SheetSize::new(1000, 800).unwrap());
    add_text(&mut second);
    assert_eq!(colors(&second), [RED]);
    assert_eq!(texts_of(&second)[0].font_family(), Some("Sample Serif"));
}

// フォントを選んだときに書く設定のファイルにも、覚えた文字の色が残る。
#[test]
fn settings_written_for_a_font_keep_the_color_chosen_last() {
    let mut first = model_with_sheet();
    add_text(&mut first);
    change_color(&mut first, RED);

    let effects = change_font_family(&mut first, Some("Sample Serif"));

    let mut second = model_after_launch(&written_settings(&effects));
    add_text(&mut second);
    assert_eq!(colors(&second), [RED]);
}

// 保存のファイルを開いても、覚えた文字の色は変わらない。ファイルのテキストオブジェクトが別の色を持っていても同じである。
#[test]
fn opening_a_file_does_not_change_the_color_chosen_last() {
    let mut source = model_with_sheet();
    add_text(&mut source);
    change_color(&mut source, RED);
    let mut model = model_with_sheet();
    add_text(&mut model);
    change_color(&mut model, NAVY);

    model.handle(Event::SaveFileRead {
        path: PathBuf::from("sample.zine"),
        bytes: Some(saved(&mut source)),
    });
    add_text(&mut model);

    assert_eq!(colors(&model), [RED, NAVY]);
}

// 別の色のテキストオブジェクトを選択しても、覚えた文字の色は変わらない。
#[test]
fn selecting_a_text_object_does_not_change_the_color_chosen_last() {
    let mut model = model_with_sheet();
    let red = add_text(&mut model);
    change_color(&mut model, RED);
    add_text(&mut model);
    change_color(&mut model, NAVY);

    model.handle(Event::ObjectClicked(red));
    add_text(&mut model);

    assert_eq!(colors(&model)[2], NAVY);
}

// 文字の色の項目がない前の版の設定のファイルでは、台紙のサイズは読まれ、新しいテキストオブジェクトは黒で始まる。
#[test]
fn settings_without_a_text_color_give_black() {
    let mut model = model_after_launch(r#"{"sheet_width": 640, "sheet_height": 480}"#);

    add_text(&mut model);

    assert_eq!(model.last_sheet_size(), SheetSize::new(640, 480).unwrap());
    assert_eq!(colors(&model), [RgbColor::BLACK]);
}

// 設定のファイルの文字の色が色のコードでないときは、新しいテキストオブジェクトは黒で始まり、台紙のサイズとフォントは読まれる。
#[test]
fn text_color_that_is_not_a_color_code_gives_black() {
    for color in [r#""red""#, r##""#12345""##, "123", "null"] {
        let settings = format!(
            r#"{{"sheet_width": 640, "sheet_height": 480, "font_family": "Sample Serif", "text_color": {color}}}"#
        );
        let mut model = model_after_launch(&settings);

        add_text(&mut model);

        assert_eq!(model.last_sheet_size(), SheetSize::new(640, 480).unwrap());
        assert_eq!(colors(&model), [RgbColor::BLACK], "{settings}");
        assert_eq!(texts_of(&model)[0].font_family(), Some("Sample Serif"));
    }
}

// 設定のファイルの文字の色は、大文字の色のコードでも読まれる。
#[test]
fn text_color_in_upper_case_is_read_from_the_settings() {
    let mut model = model_after_launch(
        r##"{"sheet_width": 640, "sheet_height": 480, "text_color": "#C81E28"}"##,
    );

    add_text(&mut model);

    assert_eq!(colors(&model), [RED]);
}

// 新しい台紙にしても、覚えた文字の色は変わらない。新しい台紙に足すテキストオブジェクトは、その色で始まる。
#[test]
fn new_sheet_keeps_the_color_chosen_last() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    change_color(&mut model, RED);

    replace_sheet(&mut model, SheetSize::new(640, 480).unwrap());
    add_text(&mut model);

    assert_eq!(colors(&model), [RED]);
}
