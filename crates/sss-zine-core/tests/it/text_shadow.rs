use std::path::PathBuf;

use serde_json::{Value, json};
use sss_zine_core::{
    Effect, Event, MAX_SAVE_FILE_SIZE, Model, RgbColor, Selection, ShadowBlur, ShadowOffset,
    SheetSize, TextSelectedEvent, read_zine,
};

use super::font_family::change_font_family;
use super::images::{drop_at, images_of, model_with_sheet, png};
use super::saving::{manifest, saved, written};
use super::text::{add_text, texts_of};
use super::text_format::{handle, manifest_with, model_after_launch, written_settings};

type Shadow = (bool, i32, i32, u32, RgbColor);

const GREY: RgbColor = RgbColor::new(0x99, 0x99, 0x99);
const DEFAULT: Shadow = (false, 5, 5, 5, GREY);
const RED: RgbColor = RgbColor::new(200, 30, 40);

fn shadows(model: &Model) -> Vec<Shadow> {
    texts_of(model)
        .iter()
        .map(|text| {
            let shadow = text.shadow();
            (
                shadow.is_on(),
                shadow.x().get(),
                shadow.y().get(),
                shadow.blur().get(),
                shadow.color(),
            )
        })
        .collect()
}

fn set_on(model: &mut Model, on: bool) -> Vec<Effect> {
    handle(model, TextSelectedEvent::ShadowChanged(on))
}

fn set_x(model: &mut Model, x: i32) -> Vec<Effect> {
    handle(
        model,
        TextSelectedEvent::ShadowXChanged(ShadowOffset::new(x).unwrap()),
    )
}

fn set_y(model: &mut Model, y: i32) -> Vec<Effect> {
    handle(
        model,
        TextSelectedEvent::ShadowYChanged(ShadowOffset::new(y).unwrap()),
    )
}

fn set_blur(model: &mut Model, blur: u32) -> Vec<Effect> {
    handle(
        model,
        TextSelectedEvent::ShadowBlurChanged(ShadowBlur::new(blur).unwrap()),
    )
}

fn set_color(model: &mut Model, color: RgbColor) -> Vec<Effect> {
    handle(model, TextSelectedEvent::ShadowColorChanged(color))
}

fn shadowed(model: &mut Model) {
    set_on(model, true);
    set_x(model, -20);
    set_y(model, 30);
    set_blur(model, 40);
    set_color(model, RED);
}

const SHADOWED: Shadow = (true, -20, 30, 40, RED);

// 初めての起動で足したテキストオブジェクトの影は、オフで、横と縦のずれとぼかしが5%、色が明るい灰色（#999999）である。
#[test]
fn new_text_object_has_the_default_shadow_on_the_first_launch() {
    let mut model = model_with_sheet();

    add_text(&mut model);

    assert_eq!(shadows(&model), [DEFAULT]);
}

// 影のオンとオフ、ずれ、ぼかし、色が変わるのは、選択されているテキストオブジェクトだけである。ほかのオブジェクト、文字、書式、選択は変わらない。
#[test]
fn shadow_changes_only_on_the_selected_text_object() {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("sample.png", 20, 10), 500., 400.);
    add_text(&mut model);
    let selected = add_text(&mut model);
    let image = images_of(&model)[0].clone();
    let before = texts_of(&model);

    shadowed(&mut model);

    assert_eq!(shadows(&model), [DEFAULT, SHADOWED]);
    let after = texts_of(&model);
    assert_eq!(after[0], before[0]);
    assert_eq!(after[1].text(), before[1].text());
    assert_eq!(after[1].font_size(), before[1].font_size());
    assert_eq!(after[1].color(), before[1].color());
    assert_eq!(after[1].is_bold(), before[1].is_bold());
    assert_eq!(after[1].align(), before[1].align());
    assert_eq!(images_of(&model), [image]);
    assert_eq!(model.selection(), Selection::TextSelected(selected));
}

// 影は、オンにした後で、オフに戻せる。オフにしても、ずれ、ぼかし、色は残る。
#[test]
fn shadow_can_be_turned_off_again_and_keeps_its_values() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    shadowed(&mut model);

    set_on(&mut model, false);

    assert_eq!(shadows(&model), [(false, -20, 30, 40, RED)]);
}

// ずれは-100%から100%まで、ぼかしは0%から100%までである。端の値は、そのまま受け取る。
#[test]
fn shadow_takes_the_ends_of_its_ranges() {
    let mut model = model_with_sheet();
    add_text(&mut model);

    set_x(&mut model, -100);
    set_y(&mut model, 100);
    set_blur(&mut model, 0);
    assert_eq!(shadows(&model), [(false, -100, 100, 0, GREY)]);

    set_x(&mut model, 100);
    set_y(&mut model, -100);
    set_blur(&mut model, 100);
    assert_eq!(shadows(&model), [(false, 100, -100, 100, GREY)]);
}

// 影のずれは、入力欄の文字列から作られる。-100と100も、ずれになる。全角の数字と全角のマイナスも読む。
#[test]
fn shadow_offset_is_parsed_from_the_text_of_the_field() {
    for (text, percent) in [
        ("0", 0),
        ("5", 5),
        ("-5", -5),
        ("-100", -100),
        ("100", 100),
        ("２０", 20),
        ("－２０", -20),
        ("-0", 0),
    ] {
        assert_eq!(
            ShadowOffset::parse(text).unwrap().get(),
            percent,
            "{text:?}"
        );
    }
}

// -100から100までの整数でない文字列は、影のずれにならない。
#[test]
fn text_that_is_not_a_whole_number_from_minus_100_to_100_is_not_a_shadow_offset() {
    for text in [
        "",
        " ",
        "-",
        "－",
        "-101",
        "101",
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
        assert!(ShadowOffset::parse(text).is_err(), "{text:?}");
    }
}

// 影のずれは、-100から100までの整数から作れる。その外の整数からは作れない。既定は5である。
#[test]
fn shadow_offset_is_made_from_a_whole_number_in_its_range() {
    assert_eq!(ShadowOffset::MIN, -100);
    assert_eq!(ShadowOffset::MAX, 100);
    assert_eq!(ShadowOffset::new(-100).unwrap().get(), -100);
    assert_eq!(ShadowOffset::new(100).unwrap().get(), 100);
    assert!(ShadowOffset::new(-101).is_err());
    assert!(ShadowOffset::new(101).is_err());
    assert_eq!(ShadowOffset::default().get(), 5);
}

// 影のぼかしは、入力欄の文字列から作られる。0と100も、ぼかしになる。全角の数字も読む。
#[test]
fn shadow_blur_is_parsed_from_the_text_of_the_field() {
    for (text, percent) in [("0", 0), ("5", 5), ("100", 100), ("４０", 40)] {
        assert_eq!(ShadowBlur::parse(text).unwrap().get(), percent, "{text:?}");
    }
}

// 0から100までの整数でない文字列は、影のぼかしにならない。
#[test]
fn text_that_is_not_a_whole_number_from_0_to_100_is_not_a_shadow_blur() {
    for text in [
        "",
        " ",
        "-",
        "-1",
        "-0",
        "101",
        "+5",
        "1.5",
        "12a",
        " 12",
        "12 ",
        "4294967296",
    ] {
        assert!(ShadowBlur::parse(text).is_err(), "{text:?}");
    }
}

// 影のぼかしは、0から100までの整数から作れる。その外の整数からは作れない。既定は5である。
#[test]
fn shadow_blur_is_made_from_a_whole_number_in_its_range() {
    assert_eq!(ShadowBlur::MIN, 0);
    assert_eq!(ShadowBlur::MAX, 100);
    assert_eq!(ShadowBlur::new(0).unwrap().get(), 0);
    assert_eq!(ShadowBlur::new(100).unwrap().get(), 100);
    assert!(ShadowBlur::new(101).is_err());
    assert_eq!(ShadowBlur::default().get(), 5);
}

fn changes() -> [fn(&mut Model) -> Vec<Effect>; 5] {
    [
        |model| set_on(model, true),
        |model| set_x(model, 6),
        |model| set_y(model, 4),
        |model| set_blur(model, 0),
        |model| set_color(model, RED),
    ]
}

// 影を変えると、保存していない変更になる。
#[test]
fn changed_shadow_is_an_unsaved_change() {
    for change in changes() {
        let mut model = model_with_sheet();
        add_text(&mut model);
        written(&mut model, true);

        change(&mut model);

        assert!(model.has_unsaved_changes());
    }
}

// テキストオブジェクトが今持っている影の値を選んでも、影を覚えて設定のファイルに書く中身を返す。テキストオブジェクトは変わらず、保存していない変更にも、描き手の操作にも数えないので、保存の失敗は消えない。範囲の外の値が、端に寄せて今の値と同じになるときも同じである。
#[test]
fn choosing_the_current_shadow_is_not_an_unsaved_change_and_keeps_the_save_failure() {
    for change in [
        (|model: &mut Model| set_on(model, false)) as fn(&mut Model) -> Vec<Effect>,
        |model| set_x(model, 5),
        |model| set_y(model, 5),
        |model| set_blur(model, 5),
        |model| set_color(model, GREY),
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
        set_on(&mut model, true);
        assert!(!model.has_save_failed());
    }
}

// 影は、テキストオブジェクトの項目に、`shadow`、`shadow_x`、`shadow_y`、`shadow_blur`、`shadow_color`として保存される。
#[test]
fn changed_shadow_is_saved_in_the_manifest() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    add_text(&mut model);
    shadowed(&mut model);

    let manifest = manifest(&saved(&mut model));

    let objects = &manifest["objects"];
    let entries = |object: &Value| {
        [
            "shadow",
            "shadow_x",
            "shadow_y",
            "shadow_blur",
            "shadow_color",
        ]
        .map(|name| object[name].clone())
    };
    assert_eq!(
        entries(&objects[0]),
        [json!(false), json!(5), json!(5), json!(5), json!("#999999")]
    );
    assert_eq!(
        entries(&objects[1]),
        [
            json!(true),
            json!(-20),
            json!(30),
            json!(40),
            json!("#c81e28")
        ]
    );
}

// 保存した影は、読み解いても同じである。
#[test]
fn saved_shadow_is_read_back_as_it_was() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    add_text(&mut model);
    shadowed(&mut model);

    let read = read_zine(&saved(&mut model), MAX_SAVE_FILE_SIZE).unwrap();

    let read: Vec<Shadow> = read
        .objects()
        .iter()
        .map(|object| {
            let shadow = object.as_text().unwrap().shadow();
            (
                shadow.is_on(),
                shadow.x(),
                shadow.y(),
                shadow.blur(),
                shadow.color(),
            )
        })
        .collect();
    assert_eq!(read, [DEFAULT, SHADOWED]);
}

// 新しいテキストオブジェクトは、最後に選んだ影で始まる。
#[test]
fn new_text_object_starts_with_the_shadow_chosen_last() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    shadowed(&mut model);
    set_on(&mut model, false);
    set_on(&mut model, true);

    add_text(&mut model);

    assert_eq!(shadows(&model), [SHADOWED, SHADOWED]);
}

// 影を選ぶと、モデルは設定のファイルに書く中身をエフェクトで返す。その中身から始めたモデルでは、新しいテキストオブジェクトがその影で始まり、台紙のサイズ、フォント、文字の色、書式も変わらない。
#[test]
fn chosen_shadow_is_returned_as_settings_and_used_on_the_next_launch() {
    let mut first = model_with_sheet();
    add_text(&mut first);
    change_font_family(&mut first, Some("Sample Serif"));
    handle(&mut first, TextSelectedEvent::BoldChanged(true));
    shadowed(&mut first);

    let effects = set_on(&mut first, true);

    let mut second = model_after_launch(&written_settings(&effects));
    assert_eq!(second.last_sheet_size(), SheetSize::new(1000, 800).unwrap());
    add_text(&mut second);
    assert_eq!(shadows(&second), [SHADOWED]);
    assert_eq!(texts_of(&second)[0].font_family(), Some("Sample Serif"));
    assert!(texts_of(&second)[0].is_bold());
}

// フォントを選んだときに書く設定のファイルにも、覚えた影が残る。
#[test]
fn settings_written_for_a_font_keep_the_shadow_chosen_last() {
    let mut first = model_with_sheet();
    add_text(&mut first);
    shadowed(&mut first);

    let effects = change_font_family(&mut first, Some("Sample Serif"));

    let mut second = model_after_launch(&written_settings(&effects));
    add_text(&mut second);
    assert_eq!(shadows(&second), [SHADOWED]);
}

// 保存のファイルを開いても、別の影のテキストオブジェクトを選択しても、新しい台紙にしても、覚えた影は変わらない。
#[test]
fn opening_selecting_and_a_new_sheet_do_not_change_the_shadow_chosen_last() {
    let mut source = model_with_sheet();
    add_text(&mut source);
    set_x(&mut source, 50);
    let mut model = model_with_sheet();
    let plain = add_text(&mut model);
    add_text(&mut model);
    shadowed(&mut model);

    model.handle(Event::ObjectClicked(plain));
    model.handle(Event::NewSheetSizeChosen(SheetSize::new(640, 480).unwrap()));
    model.handle(Event::SaveFileRead {
        path: PathBuf::from("sample.zine"),
        bytes: Some(saved(&mut source)),
    });
    add_text(&mut model);

    assert_eq!(shadows(&model), [(false, 50, 5, 5, GREY), SHADOWED]);
}

// 影の項目がない前の版の設定のファイルでは、新しいテキストオブジェクトは既定の影で始まる。
#[test]
fn settings_without_a_shadow_give_the_default_shadow() {
    let mut model = model_after_launch(r#"{"sheet_width": 640, "sheet_height": 480}"#);

    add_text(&mut model);

    assert_eq!(shadows(&model), [DEFAULT]);
}

// 設定のファイルの影の項目が正しくない値か、範囲の外のときは、その項目だけが既定になる。台紙のサイズと、ほかの影の項目は読まれる。
#[test]
fn a_bad_shadow_value_in_the_settings_gives_the_default_for_that_item_only() {
    for (name, value) in [
        ("text_shadow", "1"),
        ("text_shadow", "null"),
        ("text_shadow_x", "101"),
        ("text_shadow_x", "-101"),
        ("text_shadow_x", "1.5"),
        ("text_shadow_x", r#""3""#),
        ("text_shadow_y", "101"),
        ("text_shadow_y", "-101"),
        ("text_shadow_y", "null"),
        ("text_shadow_blur", "-1"),
        ("text_shadow_blur", "101"),
        ("text_shadow_blur", "true"),
        ("text_shadow_color", r##""#12345""##),
        ("text_shadow_color", r##""red""##),
        ("text_shadow_color", "0"),
    ] {
        let settings = format!(
            r##"{{"sheet_width": 640, "sheet_height": 480, "text_shadow": true, "text_shadow_x": -100, "text_shadow_y": 100, "text_shadow_blur": 100, "text_shadow_color": "#c81e28", "{name}": {value}}}"##
        );
        let mut model = model_after_launch(&settings);

        add_text(&mut model);

        let expected = (
            name != "text_shadow",
            if name == "text_shadow_x" { 5 } else { -100 },
            if name == "text_shadow_y" { 5 } else { 100 },
            if name == "text_shadow_blur" { 5 } else { 100 },
            if name == "text_shadow_color" {
                GREY
            } else {
                RED
            },
        );
        assert_eq!(shadows(&model), [expected], "{settings}");
        assert_eq!(model.last_sheet_size(), SheetSize::new(640, 480).unwrap());
    }
}

fn shadow_read_from(entry: (&str, Value)) -> Result<Shadow, ()> {
    let sheet = read_zine(&manifest_with([entry]), MAX_SAVE_FILE_SIZE).map_err(|_| ())?;
    let shadow = sheet.objects()[0].as_text().unwrap().shadow();
    Ok((
        shadow.is_on(),
        shadow.x(),
        shadow.y(),
        shadow.blur(),
        shadow.color(),
    ))
}

const NAMES: [&str; 5] = [
    "shadow",
    "shadow_x",
    "shadow_y",
    "shadow_blur",
    "shadow_color",
];

// テキストオブジェクトの影の項目は、なくてもよい。ないときと、nullのときは、既定の値として読む。
#[test]
fn shadow_is_read_as_the_default_when_it_is_missing_or_null() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    let mut manifest = manifest(&saved(&mut model));
    for name in NAMES {
        manifest["objects"][0].as_object_mut().unwrap().remove(name);
    }
    let read = read_zine(&super::reading::file_of(&manifest), MAX_SAVE_FILE_SIZE).unwrap();
    let shadow = read.objects()[0].as_text().unwrap().shadow();
    assert_eq!(
        (
            shadow.is_on(),
            shadow.x(),
            shadow.y(),
            shadow.blur(),
            shadow.color()
        ),
        DEFAULT
    );

    for name in NAMES {
        assert_eq!(shadow_read_from((name, Value::Null)), Ok(DEFAULT), "{name}");
    }
}

// テキストオブジェクトの影の項目が、範囲の端を含む正しい値のファイルは、その値で読む。
#[test]
fn shadow_is_read_from_its_entries() {
    for (entry, expected) in [
        (("shadow", json!(true)), (true, 5, 5, 5, GREY)),
        (("shadow_x", json!(-100)), (false, -100, 5, 5, GREY)),
        (("shadow_x", json!(100)), (false, 100, 5, 5, GREY)),
        (("shadow_y", json!(-100)), (false, 5, -100, 5, GREY)),
        (("shadow_y", json!(100)), (false, 5, 100, 5, GREY)),
        (("shadow_blur", json!(0)), (false, 5, 5, 0, GREY)),
        (("shadow_blur", json!(100)), (false, 5, 5, 100, GREY)),
        (("shadow_color", json!("#c81e28")), (false, 5, 5, 5, RED)),
    ] {
        assert_eq!(shadow_read_from(entry.clone()), Ok(expected), "{entry:?}");
    }
}

// 影の項目が正しい値でないか、範囲の外のファイルは、読み解けない。
#[test]
fn file_with_a_bad_shadow_value_is_refused() {
    for (name, value) in [
        ("shadow", json!("true")),
        ("shadow", json!(1)),
        ("shadow_x", json!(101)),
        ("shadow_x", json!(-101)),
        ("shadow_x", json!(1.5)),
        ("shadow_x", json!("5")),
        ("shadow_y", json!(101)),
        ("shadow_y", json!(-101)),
        ("shadow_blur", json!(-1)),
        ("shadow_blur", json!(101)),
        ("shadow_color", json!("#12345")),
        ("shadow_color", json!("red")),
        ("shadow_color", json!(0)),
    ] {
        assert_eq!(
            shadow_read_from((name, value.clone())),
            Err(()),
            "{name} {value}"
        );
    }
}
