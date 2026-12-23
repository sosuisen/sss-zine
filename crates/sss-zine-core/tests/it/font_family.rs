use std::path::PathBuf;

use sss_zine_core::{Effect, Event, FileEffect, Model, Selection, TextSelectedEvent};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, SheetSize, read_zine};

use super::creating::create_sheet;
use super::images::{drop_at, images_of, model_with_sheet, png};
use super::saving::{manifest, saved};
use super::text::{add_text, texts_of};

pub(super) fn change_font_family(model: &mut Model, family: Option<&str>) -> Vec<Effect> {
    model
        .selected_text_mut()
        .expect("a text object is selected")
        .handle(TextSelectedEvent::FontFamilyChanged(
            family.map(str::to_owned),
        ))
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

    let mut second = model_after_launch(&written_settings(&effects));
    assert_eq!(second.last_sheet_size(), SheetSize::new(1000, 800).unwrap());
    add_text(&mut second);
    assert_eq!(font_families(&second), [Some("Sample Serif".to_owned())]);
}

fn model_after_launch(settings: &str) -> Model {
    let mut model = Model::new(Some(settings));
    let size = model.last_sheet_size();
    create_sheet(&mut model, size);
    model
}

// 「既定のフォント」を選ぶと、新しいテキストオブジェクトは、既定のフォントで始まる。次の起動でも同じである。
#[test]
fn new_text_object_starts_with_the_default_font_after_the_default_font_is_chosen() {
    let mut first = model_with_sheet();
    add_text(&mut first);
    change_font_family(&mut first, Some("Sample Serif"));

    let effects = change_font_family(&mut first, None);
    add_text(&mut first);

    assert_eq!(font_families(&first), [None, None]);
    let mut second = model_after_launch(&written_settings(&effects));
    add_text(&mut second);
    assert_eq!(font_families(&second), [None]);
}

// 保存のファイルを開いても、覚えたフォントは変わらない。ファイルのテキストオブジェクトが別のフォントを持っていても同じである。
#[test]
fn opening_a_file_does_not_change_the_font_chosen_last() {
    let mut source = model_with_sheet();
    add_text(&mut source);
    change_font_family(&mut source, Some("Sample Serif"));
    let mut model = model_with_sheet();
    add_text(&mut model);
    change_font_family(&mut model, Some("Sample Sans"));

    model.handle(Event::SaveFileRead {
        path: PathBuf::from("sample.zine"),
        bytes: Some(saved(&mut source)),
    });
    add_text(&mut model);

    assert_eq!(
        font_families(&model),
        [
            Some("Sample Serif".to_owned()),
            Some("Sample Sans".to_owned())
        ]
    );
}

// 別のフォントのテキストオブジェクトを選択しても、覚えたフォントは変わらない。
#[test]
fn selecting_a_text_object_does_not_change_the_font_chosen_last() {
    let mut model = model_with_sheet();
    let serif = add_text(&mut model);
    change_font_family(&mut model, Some("Sample Serif"));
    add_text(&mut model);
    change_font_family(&mut model, Some("Sample Sans"));

    model.handle(Event::ObjectClicked(serif));
    add_text(&mut model);

    assert_eq!(font_families(&model)[2], Some("Sample Sans".to_owned()));
}

// フォントの項目がない前の版の設定のファイルでは、台紙のサイズは読まれ、新しいテキストオブジェクトは既定のフォントで始まる。
#[test]
fn settings_without_a_font_give_the_default_font() {
    let mut model = model_after_launch(r#"{"sheet_width": 640, "sheet_height": 480}"#);

    add_text(&mut model);

    assert_eq!(model.last_sheet_size(), SheetSize::new(640, 480).unwrap());
    assert_eq!(font_families(&model), [None]);
}

// 台紙を作ったときに書く設定のファイルにも、覚えたフォントが残る。
#[test]
fn settings_written_for_a_new_sheet_keep_the_font_chosen_last() {
    let mut first = model_with_sheet();
    add_text(&mut first);
    let effects = change_font_family(&mut first, Some("Sample Serif"));
    let mut second = Model::new(Some(&written_settings(&effects)));

    let effects = create_sheet(&mut second, SheetSize::new(640, 480).unwrap());

    let mut third = model_after_launch(&written_settings(&effects));
    add_text(&mut third);
    assert_eq!(third.last_sheet_size(), SheetSize::new(640, 480).unwrap());
    assert_eq!(font_families(&third), [Some("Sample Serif".to_owned())]);
}

// テキストオブジェクトの今のフォントを選んでも、そのフォントを覚え、設定のファイルに書く中身を返す。新しいテキストオブジェクトは、そのフォントで始まる。
#[test]
fn choosing_the_current_font_remembers_it() {
    let mut model = model_with_sheet();
    let serif = add_text(&mut model);
    change_font_family(&mut model, Some("Sample Serif"));
    add_text(&mut model);
    change_font_family(&mut model, Some("Sample Sans"));
    model.handle(Event::ObjectClicked(serif));

    let effects = change_font_family(&mut model, Some("Sample Serif"));
    add_text(&mut model);

    assert_eq!(font_families(&model)[2], Some("Sample Serif".to_owned()));
    let mut next = model_after_launch(&written_settings(&effects));
    add_text(&mut next);
    assert_eq!(font_families(&next), [Some("Sample Serif".to_owned())]);
}

// 設定のファイルのフォントが文字列でないときは、新しいテキストオブジェクトは既定のフォントで始まり、台紙のサイズは読まれる。
#[test]
fn font_that_is_not_a_string_gives_the_default_font_and_keeps_the_size() {
    let mut model =
        model_after_launch(r#"{"sheet_width": 640, "sheet_height": 480, "font_family": 123}"#);

    add_text(&mut model);

    assert_eq!(model.last_sheet_size(), SheetSize::new(640, 480).unwrap());
    assert_eq!(font_families(&model), [None]);
}

// 設定のファイルのフォントが空の文字列のときは、新しいテキストオブジェクトは既定のフォントで始まる。
#[test]
fn empty_font_name_gives_the_default_font() {
    let mut model =
        model_after_launch(r#"{"sheet_width": 640, "sheet_height": 480, "font_family": ""}"#);

    add_text(&mut model);

    assert_eq!(font_families(&model), [None]);
}

// 設定のファイルの台紙のサイズが壊れているときは、台紙は既定のサイズになり、フォントは読まれる。数でない幅、幅がない、範囲の外の幅である。
#[test]
fn broken_sheet_size_gives_the_default_size_and_keeps_the_font() {
    for settings in [
        r#"{"sheet_width": "wide", "sheet_height": 480, "font_family": "Sample Serif"}"#,
        r#"{"sheet_height": 480, "font_family": "Sample Serif"}"#,
        r#"{"sheet_width": 0, "sheet_height": 480, "font_family": "Sample Serif"}"#,
    ] {
        let mut model = model_after_launch(settings);

        add_text(&mut model);

        assert_eq!(model.last_sheet_size(), SheetSize::default(), "{settings}");
        assert_eq!(
            font_families(&model),
            [Some("Sample Serif".to_owned())],
            "{settings}"
        );
    }
}
