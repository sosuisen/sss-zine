use std::path::PathBuf;

use serde_json::{Value, json};
use sss_zine_core::{Effect, Event, FileEffect, Model, Selection, TextSelectedEvent};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, RgbColor, SheetSize, TextAlign, read_zine};

use super::creating::{create_sheet, replace_sheet};
use super::font_family::change_font_family;
use super::images::{drop_at, images_of, model_with_sheet, png};
use super::saving::{manifest, saved, written};
use super::support::file_of;
use super::text::{add_text, texts_of};

pub(super) fn handle(model: &mut Model, event: TextSelectedEvent) -> Vec<Effect> {
    model
        .selected_text_mut()
        .expect("a text object is selected")
        .handle(event)
}

fn set_bold(model: &mut Model, bold: bool) -> Vec<Effect> {
    handle(model, TextSelectedEvent::BoldChanged(bold))
}

fn set_italic(model: &mut Model, italic: bool) -> Vec<Effect> {
    handle(model, TextSelectedEvent::ItalicChanged(italic))
}

fn set_align(model: &mut Model, align: TextAlign) -> Vec<Effect> {
    handle(model, TextSelectedEvent::AlignChanged(align))
}

fn formats(model: &Model) -> Vec<(bool, bool, TextAlign)> {
    texts_of(model)
        .iter()
        .map(|text| (text.is_bold(), text.is_italic(), text.align()))
        .collect()
}

pub(super) fn written_settings(effects: &[Effect]) -> String {
    let [Effect::File(FileEffect::WriteSettings(content))] = effects else {
        panic!("{effects:?}");
    };
    content.clone()
}

pub(super) fn model_after_launch(settings: &str) -> Model {
    let mut model = Model::new(Some(settings));
    let size = model.last_sheet_size();
    create_sheet(&mut model, size);
    model
}

const PLAIN: (bool, bool, TextAlign) = (false, false, TextAlign::Left);

// 初めての起動で足したテキストオブジェクトは、太字でも斜体でもなく、左揃えである。
#[test]
fn new_text_object_is_plain_and_left_aligned_on_the_first_launch() {
    let mut model = model_with_sheet();

    add_text(&mut model);

    assert_eq!(formats(&model), [PLAIN]);
}

// 太字、斜体、揃えが変わるのは、選択されているテキストオブジェクトだけである。ほかのオブジェクト、文字、フォント、色、選択は変わらない。
#[test]
fn format_changes_only_on_the_selected_text_object() {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("sample.png", 20, 10), 500., 400.);
    add_text(&mut model);
    let selected = add_text(&mut model);
    let image = images_of(&model)[0].clone();
    let before = texts_of(&model);

    set_bold(&mut model, true);
    set_italic(&mut model, true);
    set_align(&mut model, TextAlign::Center);

    assert_eq!(formats(&model), [PLAIN, (true, true, TextAlign::Center)]);
    let after = texts_of(&model);
    assert_eq!(after[0], before[0]);
    assert_eq!(after[1].text(), before[1].text());
    assert_eq!(after[1].font_size(), before[1].font_size());
    assert_eq!(after[1].color(), before[1].color());
    assert_eq!(images_of(&model), [image]);
    assert_eq!(model.selection(), Selection::TextSelected(selected));
}

// 太字と斜体は、オンにした後で、オフに戻せる。
#[test]
fn bold_and_italic_can_be_turned_off_again() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    set_bold(&mut model, true);
    set_italic(&mut model, true);

    set_bold(&mut model, false);
    set_italic(&mut model, false);

    assert_eq!(formats(&model), [PLAIN]);
}

// 揃えは、左、中央、右、均等配置、両端揃えの5つのどれにもできる。
#[test]
fn align_takes_each_of_the_five_values() {
    for align in [
        TextAlign::Right,
        TextAlign::Justify,
        TextAlign::JustifyAll,
        TextAlign::Center,
        TextAlign::Left,
    ] {
        let mut model = model_with_sheet();
        add_text(&mut model);

        set_align(&mut model, align);

        assert_eq!(formats(&model), [(false, false, align)]);
    }
}

// 書式を変えると、保存していない変更になる。
#[test]
fn changed_format_is_an_unsaved_change() {
    for change in [
        (|model: &mut Model| set_bold(model, true)) as fn(&mut Model) -> Vec<Effect>,
        |model| set_italic(model, true),
        |model| set_align(model, TextAlign::Right),
    ] {
        let mut model = model_with_sheet();
        add_text(&mut model);
        written(&mut model, true);

        change(&mut model);

        assert!(model.has_unsaved_changes());
    }
}

// テキストオブジェクトが今持っている書式を選んでも、書式を覚えて設定のファイルに書く中身を返す。テキストオブジェクトは変わらず、保存していない変更にも、描き手の操作にも数えないので、保存の失敗は消えない。
#[test]
fn choosing_the_current_format_is_not_an_unsaved_change_and_keeps_the_save_failure() {
    for change in [
        (|model: &mut Model| set_bold(model, false)) as fn(&mut Model) -> Vec<Effect>,
        |model| set_italic(model, false),
        |model| set_align(model, TextAlign::Left),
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
        set_bold(&mut model, true);
        assert!(!model.has_save_failed());
    }
}

// 書式は、テキストオブジェクトの項目に、`bold`、`italic`、`align`として保存される。揃えは、`left`、`center`、`right`、`justify`、`justify-all`である。
#[test]
fn changed_format_is_saved_in_the_manifest() {
    let mut model = model_with_sheet();
    for align in [
        TextAlign::Left,
        TextAlign::Center,
        TextAlign::Right,
        TextAlign::Justify,
        TextAlign::JustifyAll,
    ] {
        add_text(&mut model);
        set_bold(&mut model, align == TextAlign::Center);
        set_italic(&mut model, align == TextAlign::Right);
        set_align(&mut model, align);
    }

    let manifest = manifest(&saved(&mut model));

    let objects = &manifest["objects"];
    assert_eq!(
        [
            &objects[0],
            &objects[1],
            &objects[2],
            &objects[3],
            &objects[4]
        ]
        .map(|object| (
            object["bold"].clone(),
            object["italic"].clone(),
            object["align"].clone()
        )),
        [
            (json!(false), json!(false), json!("left")),
            (json!(true), json!(false), json!("center")),
            (json!(false), json!(true), json!("right")),
            (json!(false), json!(false), json!("justify")),
            (json!(false), json!(false), json!("justify-all")),
        ]
    );
}

// 保存した書式は、読み解いても同じである。
#[test]
fn saved_format_is_read_back_as_it_was() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    add_text(&mut model);
    set_bold(&mut model, true);
    set_italic(&mut model, true);
    set_align(&mut model, TextAlign::Justify);

    let read = read_zine(&saved(&mut model), MAX_SAVE_FILE_SIZE).unwrap();

    let formats: Vec<_> = read
        .objects()
        .iter()
        .map(|object| {
            let text = object.as_text().unwrap();
            (text.is_bold(), text.is_italic(), text.align())
        })
        .collect();
    assert_eq!(formats, [PLAIN, (true, true, TextAlign::Justify)]);
}

// 新しいテキストオブジェクトは、最後に選んだ書式で始まる。
#[test]
fn new_text_object_starts_with_the_format_chosen_last() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    set_bold(&mut model, true);
    set_align(&mut model, TextAlign::Right);
    set_italic(&mut model, true);
    set_bold(&mut model, false);

    add_text(&mut model);

    let last = (false, true, TextAlign::Right);
    assert_eq!(formats(&model), [last, last]);
}

// 書式を選ぶと、モデルは設定のファイルに書く中身をエフェクトで返す。その中身から始めたモデルでは、新しいテキストオブジェクトがその書式で始まり、台紙のサイズ、フォント、文字の色も変わらない。
#[test]
fn chosen_format_is_returned_as_settings_and_used_on_the_next_launch() {
    let mut first = model_with_sheet();
    add_text(&mut first);
    change_font_family(&mut first, Some("Sample Serif"));
    handle(
        &mut first,
        TextSelectedEvent::ColorChanged(RgbColor::new(200, 30, 40)),
    );
    set_bold(&mut first, true);
    set_italic(&mut first, true);

    let effects = set_align(&mut first, TextAlign::Center);

    let mut second = model_after_launch(&written_settings(&effects));
    assert_eq!(second.last_sheet_size(), SheetSize::new(1000, 800).unwrap());
    add_text(&mut second);
    assert_eq!(formats(&second), [(true, true, TextAlign::Center)]);
    assert_eq!(texts_of(&second)[0].font_family(), Some("Sample Serif"));
    assert_eq!(texts_of(&second)[0].color(), texts_of(&first)[0].color());
}

// フォントを選んだときに書く設定のファイルにも、覚えた書式が残る。
#[test]
fn settings_written_for_a_font_keep_the_format_chosen_last() {
    let mut first = model_with_sheet();
    add_text(&mut first);
    set_bold(&mut first, true);
    set_align(&mut first, TextAlign::Right);

    let effects = change_font_family(&mut first, Some("Sample Serif"));

    let mut second = model_after_launch(&written_settings(&effects));
    add_text(&mut second);
    assert_eq!(formats(&second), [(true, false, TextAlign::Right)]);
}

// 保存のファイルを開いても、覚えた書式は変わらない。ファイルのテキストオブジェクトが別の書式を持っていても同じである。
#[test]
fn opening_a_file_does_not_change_the_format_chosen_last() {
    let mut source = model_with_sheet();
    add_text(&mut source);
    set_italic(&mut source, true);
    let mut model = model_with_sheet();
    add_text(&mut model);
    set_bold(&mut model, true);

    model.handle(Event::SaveFileRead {
        path: PathBuf::from("sample.zine"),
        bytes: Some(saved(&mut source)),
    });
    add_text(&mut model);

    assert_eq!(
        formats(&model),
        [
            (false, true, TextAlign::Left),
            (true, false, TextAlign::Left)
        ]
    );
}

// 別の書式のテキストオブジェクトを選択しても、覚えた書式は変わらない。
#[test]
fn selecting_a_text_object_does_not_change_the_format_chosen_last() {
    let mut model = model_with_sheet();
    let plain = add_text(&mut model);
    set_bold(&mut model, true);
    set_bold(&mut model, false);
    add_text(&mut model);
    set_italic(&mut model, true);

    model.handle(Event::ObjectClicked(plain));
    add_text(&mut model);

    assert_eq!(formats(&model)[2], (false, true, TextAlign::Left));
}

// 新しい台紙にしても、覚えた書式は変わらない。新しい台紙に足すテキストオブジェクトは、その書式で始まる。
#[test]
fn new_sheet_keeps_the_format_chosen_last() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    set_align(&mut model, TextAlign::Justify);

    replace_sheet(&mut model, SheetSize::new(640, 480).unwrap());
    add_text(&mut model);

    assert_eq!(formats(&model), [(false, false, TextAlign::Justify)]);
}

// 設定のファイルの揃えは、`left`、`center`、`right`、`justify`、`justify-all`のどれでも読まれ、新しいテキストオブジェクトは、その揃えで始まる。
#[test]
fn each_align_in_the_settings_is_read() {
    for align in [
        TextAlign::Left,
        TextAlign::Center,
        TextAlign::Right,
        TextAlign::Justify,
        TextAlign::JustifyAll,
    ] {
        let settings = format!(
            r#"{{"sheet_width": 640, "sheet_height": 480, "text_align": "{}"}}"#,
            align.name()
        );
        let mut model = model_after_launch(&settings);

        add_text(&mut model);

        assert_eq!(formats(&model), [(false, false, align)]);
    }
}

// 書式の項目がない前の版の設定のファイルでは、台紙のサイズは読まれ、新しいテキストオブジェクトは既定の書式で始まる。
#[test]
fn settings_without_a_format_give_the_default_format() {
    let mut model = model_after_launch(r#"{"sheet_width": 640, "sheet_height": 480}"#);

    add_text(&mut model);

    assert_eq!(model.last_sheet_size(), SheetSize::new(640, 480).unwrap());
    assert_eq!(formats(&model), [PLAIN]);
}

// 設定のファイルの書式が正しくない値のときは、その項目だけが既定になる。台紙のサイズ、フォント、ほかの書式の項目は読まれる。
#[test]
fn a_bad_format_value_in_the_settings_gives_the_default_for_that_item_only() {
    for (name, value) in [
        ("text_bold", "1"),
        ("text_bold", r#""yes""#),
        ("text_bold", "null"),
        ("text_italic", "0"),
        ("text_italic", "null"),
        ("text_align", r#""middle""#),
        ("text_align", r#""Center""#),
        ("text_align", "2"),
        ("text_align", "null"),
    ] {
        let settings = format!(
            r#"{{"sheet_width": 640, "sheet_height": 480, "font_family": "Sample Serif", "text_bold": true, "text_italic": true, "text_align": "right", "{name}": {value}}}"#
        );
        let mut model = model_after_launch(&settings);

        add_text(&mut model);

        let expected = (
            name != "text_bold",
            name != "text_italic",
            if name == "text_align" {
                TextAlign::Left
            } else {
                TextAlign::Right
            },
        );
        assert_eq!(formats(&model), [expected], "{settings}");
        assert_eq!(model.last_sheet_size(), SheetSize::new(640, 480).unwrap());
        assert_eq!(texts_of(&model)[0].font_family(), Some("Sample Serif"));
    }
}

pub(super) fn manifest_with(entries: [(&str, Value); 1]) -> Vec<u8> {
    let mut model = model_with_sheet();
    add_text(&mut model);
    let mut manifest = manifest(&saved(&mut model));
    for (name, value) in entries {
        manifest["objects"][0][name] = value;
    }
    file_of(&manifest)
}

fn format_read_from(entry: (&str, Value)) -> Result<(bool, bool, TextAlign), ()> {
    let sheet = read_zine(&manifest_with([entry]), MAX_SAVE_FILE_SIZE).map_err(|_| ())?;
    let text = sheet.objects()[0].as_text().unwrap().clone();
    Ok((text.is_bold(), text.is_italic(), text.align()))
}

// テキストオブジェクトの書式は、なくてもよい。ないときと、nullのときは、既定の書式として読む。
#[test]
fn format_is_read_as_the_default_when_it_is_missing_or_null() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    let mut manifest = manifest(&saved(&mut model));
    for name in ["bold", "italic", "align"] {
        manifest["objects"][0].as_object_mut().unwrap().remove(name);
    }
    let read = read_zine(&file_of(&manifest), MAX_SAVE_FILE_SIZE).unwrap();
    let text = read.objects()[0].as_text().unwrap();
    assert_eq!((text.is_bold(), text.is_italic(), text.align()), PLAIN);

    for name in ["bold", "italic", "align"] {
        assert_eq!(format_read_from((name, Value::Null)), Ok(PLAIN), "{name}");
    }
}

// テキストオブジェクトの書式が正しい値のファイルは、その値で読む。
#[test]
fn format_is_read_from_its_entries() {
    assert_eq!(
        format_read_from(("bold", json!(true))),
        Ok((true, false, TextAlign::Left))
    );
    assert_eq!(
        format_read_from(("italic", json!(true))),
        Ok((false, true, TextAlign::Left))
    );
    for (name, align) in [
        ("left", TextAlign::Left),
        ("center", TextAlign::Center),
        ("right", TextAlign::Right),
        ("justify", TextAlign::Justify),
        ("justify-all", TextAlign::JustifyAll),
    ] {
        assert_eq!(
            format_read_from(("align", json!(name))),
            Ok((false, false, align))
        );
    }
}

// 太字、斜体、揃えが正しい値でないファイルは、読み解けない。
#[test]
fn file_with_a_bad_format_value_is_refused() {
    for (name, value) in [
        ("bold", json!("true")),
        ("bold", json!(1)),
        ("italic", json!("false")),
        ("italic", json!(0)),
        ("align", json!("middle")),
        ("align", json!("Center")),
        ("align", json!("")),
        ("align", json!(2)),
        ("align", json!(true)),
    ] {
        assert_eq!(
            format_read_from((name, value.clone())),
            Err(()),
            "{name} {value}"
        );
    }
}
