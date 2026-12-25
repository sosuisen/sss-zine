use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

use freya::prelude::*;
use freya_testing::prelude::*;
use image::RgbaImage;
use sss_zine_document::{MAX_SAVE_FILE_SIZE, read_zine};
use tempfile::TempDir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::SHORTCUT_KEY;
use super::exporting::{dark_pixels, export, show_exporting};
use super::format_dialog::settings_text;
use super::format_spacing::dialog_area;
use super::leaving::{label_areas, press_discard};
use super::saving::{FakeDialog, press_save, says_that_the_save_failed, show};
use super::selection::{click_item, frame_areas, show_caret};
use super::sheet_size_dialog::group_area;
use super::sheet_view::{
    Area, area_of, drop_files, label_area, plain_png, show_sheet, show_sheet_with_dialogs,
    toolbar_area,
};
use super::text::{add_sample_text, click, items, press_add_text};
use super::text_color_field::{click_events, send_up_with_a_key};
use super::typing::{compose, shown_text_objects, type_characters};
use super::waiting::settle;

const FONT_SIZE: &str = "フォントサイズ";
const OPEN: &str = "開く";
const RED: [u8; 3] = [255, 0, 0];

type Leave = fn(&mut TestingRunner);

pub(super) struct Field {
    pub(super) text: String,
    pub(super) area: Area,
}

pub(super) fn font_size_fields(runner: &TestingRunner) -> Vec<Field> {
    let group = group_area(runner, FONT_SIZE);
    runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        let center = area_of(&node).center();
        let is_in_group = group.is_some_and(|group| {
            (group.left..=group.right()).contains(&center.0)
                && (group.top..=group.bottom()).contains(&center.1)
        });
        (accessibility.builder.role() == AccessibilityRole::TextInput && is_in_group).then(|| {
            Field {
                text: accessibility.builder.label().unwrap_or_default().to_owned(),
                area: area_of(&node),
            }
        })
    })
}

fn named_groups(runner: &TestingRunner, name: &str) -> usize {
    runner
        .find_many(|_, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.label() == Some(name)
                && accessibility.builder.role() == AccessibilityRole::Group)
                .then_some(())
        })
        .len()
}

pub(super) fn field_text(runner: &TestingRunner) -> String {
    let mut fields = font_size_fields(runner).into_iter();
    let field = fields.next().expect("missing the font size field");
    assert!(fields.next().is_none(), "more than one font size field");
    field.text
}

pub(super) fn shown_font_sizes(runner: &TestingRunner) -> Vec<f32> {
    shown_text_objects(runner, |shown| shown.layout().geometry().em())
}

pub(super) fn shown_characters(runner: &TestingRunner) -> Vec<String> {
    shown_text_objects(runner, |shown| shown.text.text().to_owned())
}

fn press(runner: &mut TestingRunner, key: NamedKey) {
    runner.press_key(Key::Named(key));
    runner.sync_and_update();
}

fn leave_field_by(runner: &mut TestingRunner, key: NamedKey) {
    press(runner, key);
    settle(runner);
}

pub(super) fn focus_field(runner: &mut TestingRunner) {
    let (x, y) = font_size_fields(runner)[0].area.center();
    let center = (f64::from(x), f64::from(y));
    runner.press_cursor(center);
    runner.sync_and_update();
    runner.release_cursor(center);
    settle(runner);
}

pub(super) fn replace_field_text(runner: &mut TestingRunner, text: &str) {
    focus_field(runner);
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character("a".to_owned()),
        code: Code::KeyA,
        modifiers: SHORTCUT_KEY,
    });
    runner.sync_and_update();
    if text.is_empty() {
        press(runner, NamedKey::Backspace);
    } else {
        runner.write_text(text);
        runner.sync_and_update();
    }
}

// 書式のダイアログでは、「フォント」の文字の右にフォントのメニューがあり、その下の行に、フォントサイズの入力欄と、その右の「px」の文字がある。「フォントサイズ」の文字は見えず、入力欄を包むグループの名前として、読み上げに伝わる。
#[test]
fn dialog_puts_the_font_label_left_of_the_menu_and_the_unit_right_of_the_size_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);

    let font = label_area(&runner, |text| text == "フォント").expect("missing the font label");
    let dialog = dialog_area(&runner);
    let menu = runner
        .find(|node, element| {
            let area = area_of(&node);
            (element.accessibility().builder.role() == AccessibilityRole::ComboBox
                && dialog.contains(area.center()))
            .then_some(area)
        })
        .expect("missing the font menu");
    let field = &font_size_fields(&runner)[0].area;
    let unit = label_areas(&runner, "px")
        .into_iter()
        .find(|area| dialog.contains(area.center()))
        .expect("missing the unit label");
    assert!(font.right() <= menu.left, "{font:?} {menu:?}");
    assert!(menu.top < font.center().1 && font.center().1 < menu.bottom());
    assert!(menu.bottom() <= field.top, "{menu:?} {field:?}");
    assert!(field.right() <= unit.left, "{field:?} {unit:?}");
    assert!(field.top < unit.center().1 && unit.center().1 < field.bottom());
    assert!(label_area(&runner, |text| text == FONT_SIZE).is_none());
    assert_eq!(named_groups(&runner, FONT_SIZE), 1);
}

// フォントサイズの入力欄は、テキストオブジェクトを選択している間だけ、書式のダイアログに出る。入力欄には、そのテキストオブジェクトのフォントサイズが入っている。
#[test]
fn font_size_field_shows_the_size_of_the_selected_text_object_only() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    assert!(font_size_fields(&runner).is_empty());

    add_sample_text(&mut runner);
    assert_eq!(field_text(&runner), "32");

    drop_files(
        &mut runner,
        &[plain_png(dir.path(), "sample.png", 20, RED)],
        (100., 100.),
    );
    assert!(font_size_fields(&runner).is_empty());
}

// テキストオブジェクトを選択しても、画像を選択しても、ツールバーの位置と高さは、何も選択していないときと同じである。フォントサイズの入力欄は、ツールバーより下の、書式のダイアログにある。
#[test]
fn toolbar_keeps_its_height_when_a_text_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let toolbar = toolbar_area(&runner);

    add_sample_text(&mut runner);
    assert_eq!(toolbar_area(&runner), toolbar);
    let field = font_size_fields(&runner)[0].area;
    assert!(toolbar.bottom() <= field.top, "{field:?} {toolbar:?}");

    drop_files(
        &mut runner,
        &[plain_png(dir.path(), "sample.png", 20, RED)],
        (100., 100.),
    );
    assert!(font_size_fields(&runner).is_empty());
    assert_eq!(toolbar_area(&runner), toolbar);
}

// 入力欄に1から10000までの整数が入るたびに、Enterを押さなくても、すぐに、選択されているテキストオブジェクトのフォントサイズが変わる。入力欄に打った数字は、テキストオブジェクトの文字には入らない。
#[test]
fn typed_size_changes_the_font_size_of_the_selected_text_object_at_once() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);

    replace_field_text(&mut runner, "4");
    assert_eq!(shown_font_sizes(&runner), [4.]);

    runner.write_text("8");
    runner.sync_and_update();

    assert_eq!(field_text(&runner), "48");
    assert_eq!(shown_font_sizes(&runner), [48.]);
    assert_eq!(shown_characters(&runner), ["テキスト"]);
    assert_eq!(items(&runner)[0].name, "テキスト");
}

// 入力欄にフォーカスがあるときに、ショートカットのキーと「0」「-」「=」「;」を押しても、入力欄の文字もフォントサイズも変わらない。
#[test]
fn shortcut_keys_for_the_scale_type_nothing_into_the_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    replace_field_text(&mut runner, "16");

    for key in ["0", "-", "=", ";"] {
        runner.send_event(PlatformEvent::Keyboard {
            name: KeyboardEventName::KeyDown,
            key: Key::Character(key.to_owned()),
            code: Code::Digit0,
            modifiers: SHORTCUT_KEY,
        });
        runner.sync_and_update();

        assert_eq!(field_text(&runner), "16", "{key}");
        assert_eq!(shown_font_sizes(&runner), [16.], "{key}");
    }
}

// 入力欄で変えたフォントサイズは、設定のファイルに書かれ、次に足すテキストオブジェクトのフォントサイズになる。
#[test]
fn typed_size_is_written_to_the_settings_file_and_used_for_the_next_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);

    replace_field_text(&mut runner, "48");
    add_sample_text(&mut runner);

    let settings = settings_text(&dir);
    assert!(settings.contains(r#""font_size": 48"#), "{settings}");
    assert_eq!(field_text(&runner), "48");
    assert_eq!(shown_font_sizes(&runner), [48., 48.]);
}

// 入力欄が空のとき、0のとき、10000を超えるとき、整数でない文字があるときは、フォントサイズは変わらず、最後の正しい値のままである。入力欄には、打った文字列がそのまま出る。
#[test]
fn invalid_text_in_the_field_keeps_the_last_valid_size() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    replace_field_text(&mut runner, "48");

    for text in ["", "0", "10001", "12a", "-3", "1.5", " 12"] {
        replace_field_text(&mut runner, text);

        assert_eq!(field_text(&runner), text);
        assert_eq!(shown_font_sizes(&runner), [48.], "{text:?}");
    }
}

// 入力欄にフォーカスがある間は、日本語入力の変換中の文字は、入力欄に出る。テキストオブジェクトの文字には出ない。
#[test]
fn composing_characters_go_to_the_field_while_it_has_the_focus() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    focus_field(&mut runner);

    compose(&mut runner, "よん");

    assert_eq!(shown_characters(&runner), ["テキスト"]);
    assert_eq!(shown_font_sizes(&runner), [32.]);
}

// テキストオブジェクトの変換中に入力欄をクリックすると、変換中の文字は、確定されずに消える。戻ってBackspaceを押すと、確定してある末尾の1文字が消える。
#[test]
fn clicking_the_field_drops_the_composition_in_the_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    compose(&mut runner, "あい");

    focus_field(&mut runner);
    assert_eq!(shown_characters(&runner), ["テキスト"]);

    leave_field_by(&mut runner, NamedKey::Enter);
    press(&mut runner, NamedKey::Backspace);
    assert_eq!(shown_characters(&runner), ["テキス"]);
}

// 入力欄をクリックしても、テキストオブジェクトの選択は外れない。パネルの項目は選択されたままで、選択の枠も出たままである。
#[test]
fn clicking_the_field_keeps_the_text_object_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);

    focus_field(&mut runner);

    assert!(items(&runner)[0].is_selected);
    assert_eq!(frame_areas(&runner).len(), 1);
    assert_eq!(field_text(&runner), "32");
}

// 正しくない文字列のまま、入力欄からフォーカスが外れると、入力欄は、テキストオブジェクトの今のフォントサイズの表示に戻る。
#[test]
fn field_shows_the_real_size_again_when_it_loses_the_focus() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    replace_field_text(&mut runner, "48");
    replace_field_text(&mut runner, "12a");

    leave_field_by(&mut runner, NamedKey::Escape);

    assert_eq!(field_text(&runner), "48");
    assert_eq!(shown_font_sizes(&runner), [48.]);
}

// Enterを押すか、Escを押すか、テキストオブジェクトの文字の右をクリックすると、フォーカスは、選択されているテキストオブジェクトに戻る。その後に打った文字は、テキストオブジェクトの文字に足される。
#[test]
fn focus_returns_to_the_text_object_when_the_field_is_left() {
    let leave: [(&str, Leave); 3] = [
        ("enter", |runner| leave_field_by(runner, NamedKey::Enter)),
        ("escape", |runner| leave_field_by(runner, NamedKey::Escape)),
        ("click", |runner| {
            let frame = frame_areas(runner)[0];
            click(runner, (frame.right() - frame.width / 4., frame.top + 15.));
        }),
    ];
    for (name, leave) in leave {
        let dir = TempDir::new().unwrap();
        let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
        add_sample_text(&mut runner);
        replace_field_text(&mut runner, "48");

        leave(&mut runner);
        runner.write_text("a");
        runner.sync_and_update();

        assert_eq!(shown_characters(&runner), ["テキストa"], "{name}");
        assert_eq!(field_text(&runner), "48", "{name}");
        assert!(items(&runner)[0].is_selected, "{name}");
    }
}

// 別のテキストオブジェクトを選択すると、入力欄は、そのテキストオブジェクトのフォントサイズになる。上の項目が、後から足したテキストオブジェクトである。
#[test]
fn field_follows_the_text_object_selected_in_the_panel() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    add_sample_text(&mut runner);
    replace_field_text(&mut runner, "48");
    leave_field_by(&mut runner, NamedKey::Enter);

    click_item(&mut runner, 1);
    assert_eq!(field_text(&runner), "32");

    click_item(&mut runner, 0);
    assert_eq!(field_text(&runner), "48");
    assert_eq!(shown_font_sizes(&runner), [32., 48.]);
}

// 入力欄の文字列を変えないキーでは、「保存できませんでした」の表示は消えない。入力欄で←を押して確かめる。
#[test]
fn arrow_key_in_the_field_keeps_the_save_failure_message() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("missing").join("sample.zine"));
    let mut runner =
        show_sheet_with_dialogs(dir.path(), (1020., 768.), (600, 400), 1., dialog.dialogs());
    add_sample_text(&mut runner);
    press_save(&mut runner);
    focus_field(&mut runner);
    assert!(says_that_the_save_failed(&runner));

    press(&mut runner, NamedKey::ArrowLeft);

    assert!(says_that_the_save_failed(&runner));
    assert_eq!(field_text(&runner), "32");
}

// 入力欄にフォーカスがある間に、パネルで別のテキストオブジェクトを選択すると、入力欄は、そのテキストオブジェクトのフォントサイズになる。ハンドルをクリックしてから打った文字は、新しく選択したテキストオブジェクトに足される。
#[test]
fn field_follows_the_text_object_selected_while_the_field_has_the_focus() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    add_sample_text(&mut runner);
    replace_field_text(&mut runner, "48");

    click_item(&mut runner, 1);
    assert_eq!(field_text(&runner), "32");
    show_caret(&mut runner);
    runner.write_text("a");
    runner.sync_and_update();

    assert_eq!(field_text(&runner), "32");
    assert_eq!(shown_characters(&runner), ["テキストa", "テキスト"]);
    assert_eq!(shown_font_sizes(&runner), [32., 48.]);
    assert!(items(&runner)[1].is_selected);
}

fn file_with_a_text_object(dir: &Path, font_size: u32) -> PathBuf {
    file_with_objects(
        dir,
        &format!(
            r#"{{"type": "text", "x": 0, "y": 0, "width": 400, "height": 100, "font_size": {font_size}, "text": "大"}}"#
        ),
    )
}

pub(super) fn file_with_objects(dir: &Path, objects: &str) -> PathBuf {
    let manifest = format!(
        r#"{{"version": 1, "sheet": {{"width": 600, "height": 400}}, "objects": [{objects}]}}"#
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    let path = dir.join("large.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

// 保存したファイルのフォントサイズが10000pxを超えていても、開いたテキストオブジェクトは、そのフォントサイズのまま表示される。入力欄にも、その値が出る。
#[test]
fn font_size_above_10000_from_a_file_is_shown_as_it_is() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(file_with_a_text_object(dir.path(), 15000));
    let mut runner = show(&dir, &dialog);

    let open = label_area(&runner, |text| text == OPEN).expect("missing the open button");
    click(&mut runner, open.center());
    press_discard(&mut runner);
    runner.sync_and_update();
    click_item(&mut runner, 0);

    assert_eq!(field_text(&runner), "15000");
    assert_eq!(shown_font_sizes(&runner), [15000.]);
}

// 書き出したPNGの文字も、新しいフォントサイズで描かれる。フォントサイズ32pxの「I」は、高さが40pxより低い。200pxにすると、100pxより高くなる。
#[test]
fn exported_png_draws_the_characters_at_the_new_font_size() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (600, 400), 1.);
    press_add_text(&mut runner);
    type_characters(&mut runner, "I");
    let small = character_height(&export(&mut runner, &dir));
    assert!(small < 40, "{small}");

    replace_field_text(&mut runner, "200");
    leave_field_by(&mut runner, NamedKey::Enter);
    let large = character_height(&export(&mut runner, &dir));

    assert!(large > 100, "{large}");
}

fn character_height(picture: &RgbaImage) -> u32 {
    let rows: Vec<u32> = dark_pixels(picture).iter().map(|(_, y)| *y).collect();
    rows.iter().max().unwrap() - rows.iter().min().unwrap() + 1
}

// 入力欄にフォーカスがあるときに、テキストオブジェクトの文字をクリックすると、フォーカスはテキストオブジェクトに移る。打った文字は、テキストオブジェクトに入る。
#[test]
fn clicking_the_characters_moves_the_focus_from_the_field_to_the_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    focus_field(&mut runner);

    let frame = frame_areas(&runner)[0];
    let at = (f64::from(frame.left + 2.), f64::from(frame.top + 10.));
    runner.press_cursor(at);
    runner.sync_and_update();
    runner.release_cursor(at);
    settle(&mut runner);
    type_characters(&mut runner, "a");

    assert_eq!(shown_characters(&runner), ["aテキスト"]);
    assert_eq!(field_text(&runner), "32");
}

fn file_with_font_sizes(dir: &Path, sizes: [u32; 2]) -> PathBuf {
    let [bottom, top] = sizes;
    let manifest = format!(
        r#"{{"version": 1, "sheet": {{"width": 600, "height": 400}}, "objects": [
            {{"type": "text", "x": 0, "y": 0, "width": 200, "height": 100, "font_size": {bottom}, "text": "下"}},
            {{"type": "text", "x": 300, "y": 200, "width": 200, "height": 100, "font_size": {top}, "text": "上"}}
        ]}}"#
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    let path = dir.join("sizes.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn saved_font_sizes(path: &Path) -> Vec<u32> {
    let sheet = read_zine(&fs::read(path).unwrap(), MAX_SAVE_FILE_SIZE).unwrap();
    sheet
        .objects()
        .iter()
        .map(|object| object.as_text().unwrap().font_size())
        .collect()
}

// フォントサイズの欄にフォーカスがあるまま、別のテキストオブジェクトを選ぶ押下と、欄のキーが、描き直す前にまとめて届いても、キーは、新しく選んだテキストオブジェクトのフォントサイズを変えない。前のテキストオブジェクトのフォントサイズも変えない。
#[test]
fn size_key_in_the_same_batch_as_selecting_another_text_object_changes_no_font_size() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let file = file_with_font_sizes(dir.path(), [20, 30]);
    dialog.open(Some(file.clone()));
    dialog.answer(file.clone());
    let mut runner = show(&dir, &dialog);
    let open = label_area(&runner, |text| text == OPEN).expect("missing the open button");
    click(&mut runner, open.center());
    press_discard(&mut runner);
    click_item(&mut runner, 0);
    replace_field_text(&mut runner, "4");
    let other = items(&runner)[1].area.center();

    send_up_with_a_key(&mut runner, click_events(other));
    press_save(&mut runner);

    assert_eq!(saved_font_sizes(&file), [20, 4]);
}
