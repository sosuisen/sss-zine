use std::path::PathBuf;

use sss_zine_core::{Effect, Event, FileEffect, Model, Selection, TextSelectedEvent};
use sss_zine_document::{FontSize, MAX_SAVE_FILE_SIZE, RgbColor, SheetSize, read_zine};

use super::creating::{create_sheet, replace_sheet};
use super::images::{drop_at, images_of, model_with_sheet, png};
use super::saving::saved;
use super::text::{add_text, texts_of};

fn change_font_size(model: &mut Model, text: &str) -> Vec<Effect> {
    model
        .selected_text_mut()
        .expect("a text object is selected")
        .handle(TextSelectedEvent::FontSizeChanged(
            FontSize::parse(text).unwrap(),
        ))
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

fn font_sizes(model: &Model) -> Vec<u32> {
    texts_of(model)
        .iter()
        .map(|text| text.font_size())
        .collect()
}

// フォントサイズが変わるのは、選択されているテキストオブジェクトだけである。ほかのオブジェクト、文字、枠、選択は変わらない。画像、テキストオブジェクト、テキストオブジェクトの順に足して、最後のテキストオブジェクトのフォントサイズを変える。
#[test]
fn font_size_changes_only_on_the_selected_text_object() {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("sample.png", 20, 10), 500., 400.);
    add_text(&mut model);
    let selected = add_text(&mut model);
    let image = images_of(&model)[0].clone();
    let before = texts_of(&model);

    change_font_size(&mut model, "48");

    assert_eq!(font_sizes(&model), [32, 48]);
    let after = texts_of(&model);
    assert_eq!(after[0], before[0]);
    assert_eq!(after[1].text(), before[1].text());
    assert_eq!(
        (
            after[1].x(),
            after[1].y(),
            after[1].width(),
            after[1].height()
        ),
        (
            before[1].x(),
            before[1].y(),
            before[1].width(),
            before[1].height()
        )
    );
    assert_eq!(images_of(&model), [image]);
    assert_eq!(model.selection(), Selection::TextSelected(selected));
}

// フォントサイズを変えたテキストオブジェクトは、新しいフォントサイズで保存される。保存の中身を読み解いて確かめる。
#[test]
fn changed_font_size_is_saved() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    change_font_size(&mut model, "1000");

    let read = read_zine(&saved(&mut model), MAX_SAVE_FILE_SIZE).unwrap();

    assert_eq!(read.objects()[0].as_text().unwrap().font_size(), 1000);
}

// 新しいテキストオブジェクトは、横書きも縦書きも、最後に変えたフォントサイズで始まる。
#[test]
fn new_text_object_starts_with_the_font_size_chosen_last() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    change_font_size(&mut model, "20");
    change_font_size(&mut model, "48");

    add_text(&mut model);
    model.handle(Event::AddVerticalTextPressed);

    assert_eq!(font_sizes(&model), [48, 48, 48]);
}

// フォントサイズを変えると、モデルは、設定のファイルに書く中身を、エフェクトで返す。その中身から始めたモデルでは、新しいテキストオブジェクトがそのフォントサイズで始まり、台紙のサイズと文字の色も変わらない。
#[test]
fn chosen_font_size_is_returned_as_settings_and_used_on_the_next_launch() {
    let red = RgbColor::new(200, 30, 40);
    let mut first = model_with_sheet();
    add_text(&mut first);
    first
        .selected_text_mut()
        .unwrap()
        .handle(TextSelectedEvent::ColorChanged(red));

    let effects = change_font_size(&mut first, "48");

    let mut second = model_after_launch(&written_settings(&effects));
    assert_eq!(second.last_sheet_size(), SheetSize::new(1000, 800).unwrap());
    add_text(&mut second);
    assert_eq!(font_sizes(&second), [48]);
    assert_eq!(texts_of(&second)[0].color(), red);
}

// 文字の色を選んだときに書く設定のファイルにも、覚えたフォントサイズが残る。
#[test]
fn settings_written_for_a_color_keep_the_font_size_chosen_last() {
    let mut first = model_with_sheet();
    add_text(&mut first);
    change_font_size(&mut first, "48");

    let effects = first
        .selected_text_mut()
        .unwrap()
        .handle(TextSelectedEvent::ColorChanged(RgbColor::WHITE));

    let mut second = model_after_launch(&written_settings(&effects));
    add_text(&mut second);
    assert_eq!(font_sizes(&second), [48]);
}

// 保存のファイルを開いても、覚えたフォントサイズは変わらない。ファイルのテキストオブジェクトが別のフォントサイズを持っていても同じである。
#[test]
fn opening_a_file_does_not_change_the_font_size_chosen_last() {
    let mut source = model_with_sheet();
    add_text(&mut source);
    change_font_size(&mut source, "100");
    let mut model = model_with_sheet();
    add_text(&mut model);
    change_font_size(&mut model, "48");

    model.handle(Event::SaveFileRead {
        path: PathBuf::from("sample.zine"),
        bytes: Some(saved(&mut source)),
    });
    add_text(&mut model);

    assert_eq!(font_sizes(&model), [100, 48]);
}

// 別のフォントサイズのテキストオブジェクトを選択しても、覚えたフォントサイズは変わらない。
#[test]
fn selecting_a_text_object_does_not_change_the_font_size_chosen_last() {
    let mut model = model_with_sheet();
    let large = add_text(&mut model);
    change_font_size(&mut model, "100");
    add_text(&mut model);
    change_font_size(&mut model, "48");

    model.handle(Event::ObjectClicked(large));
    assert_eq!(model.selection(), Selection::TextSelected(large));
    add_text(&mut model);

    assert_eq!(font_sizes(&model), [100, 48, 48]);
}

// 新しい台紙にしても、覚えたフォントサイズは変わらない。
#[test]
fn new_sheet_keeps_the_font_size_chosen_last() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    change_font_size(&mut model, "48");

    replace_sheet(&mut model, SheetSize::new(640, 480).unwrap());
    add_text(&mut model);

    assert_eq!(font_sizes(&model), [48]);
}

// 設定のファイルのフォントサイズは、1から10000までの整数なら読まれる。
#[test]
fn font_size_at_the_ends_of_the_range_is_read_from_the_settings() {
    for size in [1, 10000] {
        let mut model = model_after_launch(&format!(
            r#"{{"sheet_width": 640, "sheet_height": 480, "font_size": {size}}}"#
        ));

        add_text(&mut model);

        assert_eq!(font_sizes(&model), [size]);
    }
}

// 設定のファイルのフォントサイズがないとき、または1から10000までの整数でないときは、新しいテキストオブジェクトは32pxで始まり、台紙のサイズとフォントは読まれる。
#[test]
fn missing_or_bad_font_size_in_the_settings_gives_32() {
    let items = ["0", "10001", "4294967328", "-3", "1.5", r#""48""#, "null"]
        .map(|size| format!(r#", "font_size": {size}"#));
    for item in items.iter().map(String::as_str).chain([""]) {
        let mut model = model_after_launch(&format!(
            r#"{{"sheet_width": 640, "sheet_height": 480, "font_family": "Sample Serif"{item}}}"#
        ));

        add_text(&mut model);

        assert_eq!(model.last_sheet_size(), SheetSize::new(640, 480).unwrap());
        assert_eq!(font_sizes(&model), [32], "{item:?}");
        assert_eq!(texts_of(&model)[0].font_family(), Some("Sample Serif"));
    }
}
