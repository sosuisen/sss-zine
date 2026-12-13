use sss_zine_core::{
    Effect, Event, FileEffect, MAX_SAVE_FILE_SIZE, Model, Selection, SheetSize, TextSelectedEvent,
    read_zine,
};

use super::images::{drop_at, images_of, model_with_sheet, png};
use super::saving::{manifest, saved};
use super::text::{add_text, texts_of};

pub(super) fn change_font_family(model: &mut Model, family: Option<&str>) -> Vec<Effect> {
    model
        .selected_text_mut()
        .expect("a text object is selected")
        .handle(TextSelectedEvent::FontFamilyChanged(
            family.map(str::to_owned),
        ));
}

fn font_families(model: &Model) -> Vec<Option<String>> {
    texts_of(model)
        .iter()
        .map(|text| text.font_family().map(str::to_owned))
        .collect()
}

// 新しいテキストオブジェクトには、フォントが指定されていない。既定のフォントで描かれる。
#[test]
fn new_text_object_has_no_font_family() {
    let mut model = model_with_sheet();
    add_text(&mut model);

    assert_eq!(font_families(&model), [None]);
}

// フォントが変わるのは、選択されているテキストオブジェクトだけである。ほかのオブジェクト、文字、フォントサイズ、選択は変わらない。
#[test]
fn font_family_changes_only_on_the_selected_text_object() {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("sample.png", 20, 10), 500., 400.);
    add_text(&mut model);
    let selected = add_text(&mut model);
    let image = images_of(&model)[0].clone();
    let before = texts_of(&model);

    change_font_family(&mut model, Some("Sample Serif"));

    assert_eq!(
        font_families(&model),
        [None, Some("Sample Serif".to_owned())]
    );
    let after = texts_of(&model);
    assert_eq!(after[0], before[0]);
    assert_eq!(after[1].text(), before[1].text());
    assert_eq!(after[1].font_size(), before[1].font_size());
    assert_eq!(images_of(&model), [image]);
    assert_eq!(model.selection(), Selection::TextSelected(selected));
}

// 既定のフォントを選ぶと、テキストオブジェクトのフォントの指定がなくなる。
#[test]
fn choosing_the_default_font_removes_the_font_family() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    change_font_family(&mut model, Some("Sample Serif"));

    change_font_family(&mut model, None);

    assert_eq!(font_families(&model), [None]);
}

// フォントを変えたテキストオブジェクトは、フォントのファミリーの名前を持って保存される。
#[test]
fn changed_font_family_is_saved_in_the_manifest() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    change_font_family(&mut model, Some("Sample Serif"));

    let manifest = manifest(&saved(&mut model));

    assert_eq!(manifest["objects"][0]["font_family"], "Sample Serif");
}

// 保存したフォントのファミリーの名前は、読み解いても同じである。そのフォントがない機械でも、名前は消えない。既定のフォントは、既定のフォントのままである。
#[test]
fn saved_font_family_is_read_back_as_it_was() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    add_text(&mut model);
    change_font_family(&mut model, Some("No Such Font Sample"));

    let read = read_zine(&saved(&mut model), MAX_SAVE_FILE_SIZE).unwrap();

    let families: Vec<_> = read
        .objects()
        .iter()
        .map(|object| object.as_text().unwrap().font_family())
        .collect();
    assert_eq!(families, [None, Some("No Such Font Sample")]);
}

// 新しいテキストオブジェクトは、最後にフォントのメニューで選んだフォントで始まる。
#[test]
fn new_text_object_starts_with_the_font_chosen_last() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    change_font_family(&mut model, Some("Sample Serif"));
    change_font_family(&mut model, Some("Sample Sans"));

    add_text(&mut model);

    assert_eq!(
        font_families(&model),
        [
            Some("Sample Sans".to_owned()),
            Some("Sample Sans".to_owned())
        ]
    );
}

fn written_settings(effects: &[Effect]) -> String {
    let [Effect::File(FileEffect::WriteSettings(content))] = effects else {
        panic!("{effects:?}");
    };
    content.clone()
}

// フォントを選ぶと、モデルは、設定のファイルに書く中身を、エフェクトで返す。その中身から始めたモデルでは、新しいテキストオブジェクトがそのフォントで始まり、前回の台紙のサイズも変わらない。
#[test]
fn chosen_font_is_returned_as_settings_and_used_on_the_next_launch() {
    let mut first = model_with_sheet();
    add_text(&mut first);

    let effects = change_font_family(&mut first, Some("Sample Serif"));

    let mut second = Model::new(Some(&written_settings(&effects)));
    assert_eq!(second.last_sheet_size(), SheetSize::new(1000, 800).unwrap());
    second.handle(Event::SheetSizeChosen(second.last_sheet_size()));
    add_text(&mut second);
    assert_eq!(font_families(&second), [Some("Sample Serif".to_owned())]);
}
