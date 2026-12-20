use serde_json::{Value, json};
use sss_zine_core::{Effect, Event, FileEffect, Model, Selection, TextSelectedEvent};
use sss_zine_document::{LetterSpacing, LineHeight, MAX_SAVE_FILE_SIZE, SheetSize, read_zine};

use super::images::{drop_at, images_of, model_with_sheet, png};
use super::reading::file_of;
use super::saving::{manifest, saved, written};
use super::text::{add_text, texts_of};

fn handle(model: &mut Model, event: TextSelectedEvent) -> Vec<Effect> {
    model
        .selected_text_mut()
        .expect("a text object is selected")
        .handle(event)
}

fn set_spacing(model: &mut Model, text: &str) -> Vec<Effect> {
    handle(
        model,
        TextSelectedEvent::LetterSpacingChanged(LetterSpacing::parse(text).unwrap()),
    )
}

fn set_height(model: &mut Model, text: &str) -> Vec<Effect> {
    handle(
        model,
        TextSelectedEvent::LineHeightChanged(LineHeight::parse(text).unwrap()),
    )
}

fn spacings(model: &Model) -> Vec<(i32, Option<u32>)> {
    texts_of(model)
        .iter()
        .map(|text| (text.letter_spacing().get(), text.line_height().get()))
        .collect()
}

fn written_settings(effects: &[Effect]) -> String {
    let [Effect::File(FileEffect::WriteSettings(content))] = effects else {
        panic!("{effects:?}");
    };
    content.clone()
}

fn model_after_launch(settings: &str) -> Model {
    let mut model = Model::new(Some(settings));
    model.handle(Event::SheetSizeChosen(model.last_sheet_size()));
    model
}

const DEFAULT: (i32, Option<u32>) = (0, None);

// 文字の間隔は、入力欄の文字列から作られる。-50と200も、文字の間隔になる。全角の数字と全角のマイナスも読む。
#[test]
fn letter_spacing_is_parsed_from_the_text_of_the_field() {
    for (text, percent) in [
        ("0", 0),
        ("5", 5),
        ("-5", -5),
        ("-50", -50),
        ("200", 200),
        ("１２", 12),
        ("－１２", -12),
        ("-0", 0),
    ] {
        assert_eq!(
            LetterSpacing::parse(text).unwrap().get(),
            percent,
            "{text:?}"
        );
    }
}

// -50から200までの整数でない文字列は、文字の間隔にならない。
#[test]
fn text_that_is_not_a_whole_number_from_minus_50_to_200_is_not_a_letter_spacing() {
    for text in [
        "",
        " ",
        "-",
        "－",
        "-51",
        "201",
        "--5",
        "+5",
        "5-",
        "1.5",
        "12a",
        " 12",
        "12 ",
        "99999999999999999999",
        "-99999999999999999999",
    ] {
        assert!(LetterSpacing::parse(text).is_err(), "{text:?}");
    }
}

// 文字の間隔は、-50から200までの整数から作れる。その外の整数からは作れない。
#[test]
fn letter_spacing_is_made_from_a_whole_number_in_its_range() {
    assert_eq!(LetterSpacing::MIN, -50);
    assert_eq!(LetterSpacing::MAX, 200);
    assert_eq!(LetterSpacing::new(-50).unwrap().get(), -50);
    assert_eq!(LetterSpacing::new(200).unwrap().get(), 200);
    assert!(LetterSpacing::new(-51).is_err());
    assert!(LetterSpacing::new(201).is_err());
    assert_eq!(LetterSpacing::default().get(), 0);
}

// 行の高さは、入力欄の文字列から作られる。50と500も、行の高さになる。全角の数字も読む。空の文字列は「自動」になる。
#[test]
fn line_height_is_parsed_from_the_text_of_the_field() {
    for (text, percent) in [
        ("50", Some(50)),
        ("120", Some(120)),
        ("500", Some(500)),
        ("１２０", Some(120)),
        ("", None),
    ] {
        assert_eq!(LineHeight::parse(text).unwrap().get(), percent, "{text:?}");
    }
}

// 50から500までの整数でも、空でもない文字列は、行の高さにならない。
#[test]
fn text_that_is_not_a_whole_number_from_50_to_500_is_not_a_line_height() {
    for text in [
        " ",
        "0",
        "49",
        "501",
        "-50",
        "+50",
        "1.5",
        "12a",
        " 120",
        "120 ",
        "4294967296",
    ] {
        assert!(LineHeight::parse(text).is_err(), "{text:?}");
    }
}

// 行の高さは、50から500までの整数から作れる。その外の整数からは作れない。「自動」は既定である。
#[test]
fn line_height_is_made_from_a_whole_number_in_its_range() {
    assert_eq!(LineHeight::MIN, 50);
    assert_eq!(LineHeight::MAX, 500);
    assert_eq!(LineHeight::new(50).unwrap().get(), Some(50));
    assert_eq!(LineHeight::new(500).unwrap().get(), Some(500));
    assert!(LineHeight::new(49).is_err());
    assert!(LineHeight::new(501).is_err());
    assert_eq!(LineHeight::AUTO.get(), None);
    assert_eq!(LineHeight::default(), LineHeight::AUTO);
}

// 新しいテキストオブジェクトの文字の間隔は0%で、行の高さは「自動」である。
#[test]
fn new_text_object_has_no_extra_spacing_and_an_auto_line_height() {
    let mut model = model_with_sheet();

    add_text(&mut model);

    assert_eq!(spacings(&model), [DEFAULT]);
}

// 文字の間隔と行の高さが変わるのは、選択されているテキストオブジェクトだけである。ほかのオブジェクト、文字、フォントサイズ、色、選択は変わらない。
#[test]
fn spacing_changes_only_on_the_selected_text_object() {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("sample.png", 20, 10), 500., 400.);
    add_text(&mut model);
    let selected = add_text(&mut model);
    let image = images_of(&model)[0].clone();
    let before = texts_of(&model);

    set_spacing(&mut model, "30");
    set_height(&mut model, "150");

    assert_eq!(spacings(&model), [DEFAULT, (30, Some(150))]);
    let after = texts_of(&model);
    assert_eq!(after[0], before[0]);
    assert_eq!(after[1].text(), before[1].text());
    assert_eq!(after[1].font_size(), before[1].font_size());
    assert_eq!(after[1].color(), before[1].color());
    assert_eq!(after[1].is_bold(), before[1].is_bold());
    assert_eq!(images_of(&model), [image]);
    assert_eq!(model.selection(), Selection::TextSelected(selected));
}

// 文字の間隔を変えても行の高さは変わらず、行の高さを変えても文字の間隔は変わらない。「自動」に戻せる。
#[test]
fn one_spacing_event_does_not_overwrite_the_other_field() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    set_spacing(&mut model, "-20");
    set_height(&mut model, "300");

    set_spacing(&mut model, "40");
    assert_eq!(spacings(&model), [(40, Some(300))]);

    set_height(&mut model, "");
    assert_eq!(spacings(&model), [(40, None)]);
}

// 文字の間隔と行の高さを変えると、保存していない変更になる。
#[test]
fn changed_spacing_is_an_unsaved_change() {
    for change in [
        (|model: &mut Model| set_spacing(model, "10")) as fn(&mut Model) -> Vec<Effect>,
        |model| set_height(model, "100"),
    ] {
        let mut model = model_with_sheet();
        add_text(&mut model);
        written(&mut model, true);

        change(&mut model);

        assert!(model.has_unsaved_changes());
    }
}

// テキストオブジェクトが今持っている値を選んでも、覚えて設定のファイルに書く中身を返す。テキストオブジェクトは変わらず、保存していない変更にも、描き手の操作にも数えないので、保存の失敗は消えない。
#[test]
fn choosing_the_current_spacing_is_not_an_unsaved_change_and_keeps_the_save_failure() {
    for change in [
        (|model: &mut Model| set_spacing(model, "0")) as fn(&mut Model) -> Vec<Effect>,
        |model| set_height(model, ""),
    ] {
        let mut model = model_with_sheet();
        add_text(&mut model);
        written(&mut model, true);
        let saved_sheet = model.sheet().cloned();
        written(&mut model, false);

        let effects = change(&mut model);

        written_settings(&effects);
        assert_eq!(model.sheet().cloned(), saved_sheet);
        assert!(!model.has_unsaved_changes());
        assert!(model.has_save_failed());
        set_spacing(&mut model, "1");
        assert!(!model.has_save_failed());
    }
}

// 文字の間隔と行の高さは、テキストオブジェクトの項目に、`letter_spacing`と`line_height`として保存される。「自動」は`null`である。
#[test]
fn changed_spacing_is_saved_in_the_manifest() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    set_spacing(&mut model, "-50");
    set_height(&mut model, "500");
    add_text(&mut model);
    set_spacing(&mut model, "200");
    set_height(&mut model, "");

    let manifest = manifest(&saved(&mut model));

    let objects = &manifest["objects"];
    assert_eq!(
        [&objects[0], &objects[1]].map(|object| (
            object["letter_spacing"].clone(),
            object["line_height"].clone()
        )),
        [(json!(-50), json!(500)), (json!(200), Value::Null)]
    );
}

// 保存した文字の間隔と行の高さは、読み解いても同じである。
#[test]
fn saved_spacing_is_read_back_as_it_was() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    add_text(&mut model);
    set_spacing(&mut model, "-7");
    set_height(&mut model, "50");

    let read = read_zine(&saved(&mut model), MAX_SAVE_FILE_SIZE).unwrap();

    let values: Vec<_> = read
        .objects()
        .iter()
        .map(|object| {
            let text = object.as_text().unwrap();
            (text.letter_spacing().get(), text.line_height().get())
        })
        .collect();
    assert_eq!(values, [DEFAULT, (-7, Some(50))]);
}

// 新しいテキストオブジェクトは、最後に選んだ文字の間隔と行の高さで始まる。
#[test]
fn new_text_object_starts_with_the_spacing_chosen_last() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    set_spacing(&mut model, "25");
    set_height(&mut model, "200");
    set_height(&mut model, "250");

    add_text(&mut model);

    assert_eq!(spacings(&model), [(25, Some(250)), (25, Some(250))]);
}

// 文字の間隔と行の高さを選ぶと、モデルは設定のファイルに書く中身をエフェクトで返す。その中身から始めたモデルでは、新しいテキストオブジェクトがその値で始まり、台紙のサイズも変わらない。
#[test]
fn chosen_spacing_is_returned_as_settings_and_used_on_the_next_launch() {
    let mut first = model_with_sheet();
    add_text(&mut first);
    set_spacing(&mut first, "-10");

    let effects = set_height(&mut first, "175");

    let mut second = model_after_launch(&written_settings(&effects));
    assert_eq!(second.last_sheet_size(), SheetSize::new(1000, 800).unwrap());
    add_text(&mut second);
    assert_eq!(spacings(&second), [(-10, Some(175))]);
}

// 「自動」に戻した行の高さも、設定のファイルに書かれ、次の起動で使う。
#[test]
fn auto_line_height_is_written_to_the_settings_and_used_on_the_next_launch() {
    let mut first = model_with_sheet();
    add_text(&mut first);
    set_height(&mut first, "175");

    let effects = set_height(&mut first, "");

    let mut second = model_after_launch(&written_settings(&effects));
    add_text(&mut second);
    assert_eq!(spacings(&second), [DEFAULT]);
}

// 保存のファイルを開いても、覚えた文字の間隔と行の高さは変わらない。ファイルのテキストオブジェクトが別の値を持っていても同じである。
#[test]
fn opening_a_file_does_not_change_the_spacing_chosen_last() {
    let mut source = model_with_sheet();
    add_text(&mut source);
    set_spacing(&mut source, "90");
    let mut model = model_with_sheet();
    add_text(&mut model);
    set_height(&mut model, "300");

    model.handle(Event::SaveFileRead {
        path: "sample.zine".into(),
        bytes: Some(saved(&mut source)),
    });
    add_text(&mut model);

    assert_eq!(spacings(&model), [(90, None), (0, Some(300))]);
}

// 設定のファイルの文字の間隔と行の高さの項目がないときは、既定の値で始まる。
#[test]
fn settings_without_spacing_give_the_default_spacing() {
    let mut model = model_after_launch(r#"{"sheet_width": 640, "sheet_height": 480}"#);

    add_text(&mut model);

    assert_eq!(spacings(&model), [DEFAULT]);
}

// 設定のファイルの値が正しくないときは、その項目だけが既定になる。台紙のサイズと、ほかの項目は読まれる。
#[test]
fn a_bad_spacing_value_in_the_settings_gives_the_default_for_that_item_only() {
    for (name, value) in [
        ("text_letter_spacing", r#""5""#),
        ("text_letter_spacing", "1.5"),
        ("text_letter_spacing", "201"),
        ("text_letter_spacing", "-51"),
        ("text_letter_spacing", "true"),
        ("text_letter_spacing", "null"),
        ("text_line_height", r#""100""#),
        ("text_line_height", "1.5"),
        ("text_line_height", "49"),
        ("text_line_height", "501"),
        ("text_line_height", "0"),
        ("text_line_height", "-60"),
        ("text_line_height", "true"),
        ("text_line_height", "null"),
    ] {
        let settings = format!(
            r#"{{"sheet_width": 640, "sheet_height": 480, "text_bold": true, "text_letter_spacing": 20, "text_line_height": 150, "{name}": {value}}}"#
        );
        let mut model = model_after_launch(&settings);

        add_text(&mut model);

        let expected = (
            if name == "text_letter_spacing" { 0 } else { 20 },
            if name == "text_line_height" {
                None
            } else {
                Some(150)
            },
        );
        assert_eq!(spacings(&model), [expected], "{settings}");
        assert!(texts_of(&model)[0].is_bold());
        assert_eq!(model.last_sheet_size(), SheetSize::new(640, 480).unwrap());
    }
}

// 設定のファイルの文字の間隔と行の高さは、範囲の端の値も読まれる。
#[test]
fn spacing_at_the_ends_of_the_range_is_read_from_the_settings() {
    for (spacing, height) in [(-50, 50), (200, 500)] {
        let settings = format!(
            r#"{{"sheet_width": 640, "sheet_height": 480, "text_letter_spacing": {spacing}, "text_line_height": {height}}}"#
        );
        let mut model = model_after_launch(&settings);

        add_text(&mut model);

        assert_eq!(spacings(&model), [(spacing, Some(height as u32))]);
    }
}

fn manifest_with(entries: [(&str, Value); 1]) -> Vec<u8> {
    let mut model = model_with_sheet();
    add_text(&mut model);
    let mut manifest = manifest(&saved(&mut model));
    for (name, value) in entries {
        manifest["objects"][0][name] = value;
    }
    file_of(&manifest)
}

fn spacing_read_from(entry: (&str, Value)) -> Result<(i32, Option<u32>), ()> {
    let sheet = read_zine(&manifest_with([entry]), MAX_SAVE_FILE_SIZE).map_err(|_| ())?;
    let text = sheet.objects()[0].as_text().unwrap().clone();
    Ok((text.letter_spacing().get(), text.line_height().get()))
}

// 文字の間隔と行の高さは、なくてもよい。ないときと、nullのときは、既定の値として読む。
#[test]
fn spacing_is_read_as_the_default_when_it_is_missing_or_null() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    set_spacing(&mut model, "10");
    set_height(&mut model, "100");
    let mut manifest = manifest(&saved(&mut model));
    for name in ["letter_spacing", "line_height"] {
        manifest["objects"][0].as_object_mut().unwrap().remove(name);
    }
    let read = read_zine(&file_of(&manifest), MAX_SAVE_FILE_SIZE).unwrap();
    let text = read.objects()[0].as_text().unwrap();
    assert_eq!(
        (text.letter_spacing().get(), text.line_height().get()),
        DEFAULT
    );

    for name in ["letter_spacing", "line_height"] {
        assert_eq!(
            spacing_read_from((name, Value::Null)),
            Ok(DEFAULT),
            "{name}"
        );
    }
}

// 文字の間隔と行の高さが範囲の中の整数のファイルは、その値で読む。範囲の端も読む。
#[test]
fn spacing_is_read_from_its_entries() {
    for value in [-50, -1, 0, 1, 200] {
        assert_eq!(
            spacing_read_from(("letter_spacing", json!(value))),
            Ok((value, None))
        );
    }
    for value in [50, 51, 499, 500] {
        assert_eq!(
            spacing_read_from(("line_height", json!(value))),
            Ok((0, Some(value as u32)))
        );
    }
}

// 文字の間隔と行の高さが正しい値でないファイルは、読み解けない。
#[test]
fn file_with_a_bad_spacing_value_is_refused() {
    for (name, value) in [
        ("letter_spacing", json!("5")),
        ("letter_spacing", json!(1.5)),
        ("letter_spacing", json!(201)),
        ("letter_spacing", json!(-51)),
        ("letter_spacing", json!(true)),
        ("letter_spacing", json!(4_294_967_296_i64)),
        ("line_height", json!("100")),
        ("line_height", json!(1.5)),
        ("line_height", json!(49)),
        ("line_height", json!(501)),
        ("line_height", json!(0)),
        ("line_height", json!(-100)),
        ("line_height", json!(true)),
    ] {
        assert_eq!(
            spacing_read_from((name, value.clone())),
            Err(()),
            "{name} {value}"
        );
    }
}
