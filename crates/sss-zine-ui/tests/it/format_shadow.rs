use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

use accesskit::NodeId;
use freya_testing::prelude::*;
use sss_zine_document::{MAX_SAVE_FILE_SIZE, RgbColor, read_zine};
use tempfile::TempDir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::SHORTCUT_KEY;
use super::accessibility::duplicate_children;
use super::format_dialog::{
    choice, click_action, is_dialog_shown, item_named, open_settings, press_choice, press_deselect,
    press_escape, send_up_with_click_on, show_with_text, updates_after,
};
use super::format_spacing::dialog_area;
use super::language::{in_each_language, tr};
use super::leaving::{has_question, label_areas, press_discard, press_new_sheet, press_open};
use super::saving::{FakeDialog, press_save, show};
use super::selection::click_item;
use super::sheet_size_dialog::{backspaces, deletes, group_area, send_in_one_batch};
use super::sheet_view::{Area, area_of};
use super::text::{click, items};
use super::text_color_field::{click_events, delete_events, press_events, send_up_with_a_key};
use super::typing::shown_texts;
use super::waiting::{click_into_field, settle, wait_for_the_text_focus, wait_until};

const SETTINGS_TITLE: &str = "台紙の設定";
const SHADOW: &str = "影";
const X: &str = "影の横のずれ";
const Y: &str = "影の縦のずれ";
const BLUR: &str = "影のぼかし";
const COLOR: &str = "影の色のコード";
const FIELDS: [&str; 4] = [X, Y, BLUR, COLOR];
const X_NAME: &str = "横のずれ";
const Y_NAME: &str = "縦のずれ";
const BLUR_NAME: &str = "ぼかし";
const DESELECT: &str = "選択解除";
const CLOSE: &str = "閉じる";
const NEW_TEXT: &str = "テキスト";

type Shadow = (bool, i32, i32, u32, RgbColor);

const GREY: RgbColor = RgbColor::new(0x99, 0x99, 0x99);
const RED: RgbColor = RgbColor::new(200, 30, 40);
const DEFAULT: Shadow = (false, 5, 5, 5, GREY);
const ON: Shadow = (true, 5, 5, 5, GREY);
const SHADOWED: Shadow = (true, -20, 30, 40, RED);

fn file_with_two_shadows(dir: &Path) -> PathBuf {
    let manifest = r##"{"version": 1, "sheet": {"width": 600, "height": 400}, "objects": [
        {"type": "text", "x": 0, "y": 0, "width": 200, "height": 100, "font_size": 32, "text": "下"},
        {"type": "text", "x": 300, "y": 200, "width": 200, "height": 100, "font_size": 32, "shadow": true, "shadow_x": -20, "shadow_y": 30, "shadow_blur": 40, "shadow_color": "#c81e28", "text": "上"}
    ]}"##;
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    let path = dir.join("shadows.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn opened_with_two(dir: &TempDir) -> TestingRunner {
    let dialog = FakeDialog::default();
    let file = file_with_two_shadows(dir.path());
    dialog.open(Some(file.clone()));
    dialog.answer(file);
    let mut runner = show(dir, &dialog);
    press_open(&mut runner);
    press_discard(&mut runner);
    runner.sync_and_update();
    runner
}

fn select(runner: &mut TestingRunner, name: &str) {
    let index = item_named(runner, name);
    click_item(runner, index);
}

pub(super) struct Input {
    pub(super) area: Area,
    center: (f32, f32),
    pub(super) text: String,
    pub(super) is_disabled: bool,
}

fn holds(outer: Area, inner: Area) -> bool {
    outer.left <= inner.left
        && inner.right() <= outer.right()
        && outer.top <= inner.top
        && inner.bottom() <= outer.bottom()
}

pub(super) fn input(runner: &TestingRunner, name: &str) -> Input {
    let area = group_area(runner, name).unwrap_or_else(|| panic!("missing the field: {name}"));
    runner
        .find_many(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::TextInput).then(|| {
                let center = node.layout().area.center();
                Input {
                    area: area_of(&node),
                    center: (center.x, center.y),
                    text: accessibility
                        .builder
                        .label()
                        .unwrap_or_default()
                        .to_string(),
                    is_disabled: accessibility.builder.is_disabled(),
                }
            })
        })
        .into_iter()
        .find(|input| holds(area, input.area))
        .unwrap_or_else(|| panic!("missing the input of: {name}"))
}

fn focus(runner: &mut TestingRunner, name: &str) {
    let at = input(runner, name).center;
    click_into_field(runner, at);
}

pub(super) fn type_into(runner: &mut TestingRunner, name: &str, text: &str) {
    focus(runner, name);
    send_in_one_batch(runner, deletes(12));
    send_in_one_batch(runner, backspaces(12));
    runner.write_text(text);
    let shown = text.trim_start_matches('#');
    wait_until(runner, &format!("{name} shows {shown}"), |runner| {
        input(runner, name).text == shown
    });
}

fn shown_values(runner: &TestingRunner) -> (bool, [String; 4]) {
    (
        choice(runner, SHADOW)
            .expect("missing the shadow check box")
            .is_selected,
        FIELDS.map(|name| input(runner, name).text),
    )
}

fn values(on: bool, texts: [&str; 4]) -> (bool, [String; 4]) {
    (on, texts.map(str::to_owned))
}

fn saved_shadows(path: &Path) -> Vec<Shadow> {
    let sheet = read_zine(&fs::read(path).unwrap(), MAX_SAVE_FILE_SIZE).unwrap();
    sheet
        .objects()
        .iter()
        .map(|object| {
            let shadow = object.as_text().unwrap().shadow();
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

fn saved_after(runner: &mut TestingRunner, dir: &TempDir) -> Vec<Shadow> {
    press_save(runner);
    saved_shadows(&dir.path().join("shadows.zine"))
}

pub(super) fn show_one(dir: &TempDir) -> (TestingRunner, PathBuf) {
    let saved = dir.path().join("sample.zine");
    let runner = show_with_text(dir, &FakeDialog::answering(saved.clone()));
    (runner, saved)
}

pub(super) fn show_one_with_shadow(dir: &TempDir) -> (TestingRunner, PathBuf) {
    let (mut runner, saved) = show_one(dir);
    press_choice(&mut runner, SHADOW);
    (runner, saved)
}

pub(super) fn saved_one(runner: &mut TestingRunner, saved: &Path) -> Shadow {
    press_save(runner);
    saved_shadows(saved)[0]
}

fn shown_characters(runner: &TestingRunner) -> Vec<String> {
    shown_texts(runner)
        .into_iter()
        .map(|text| text.characters)
        .collect()
}

// 書式のダイアログには、影のチェックボックスと、影の横のずれ、縦のずれ、ぼかし、色のコードの欄がある。欄は、選んでいるテキストオブジェクトの影を示し、別のテキストオブジェクトを選ぶと、その影に変わる。
#[test]
fn shadow_controls_show_the_shadow_of_the_selected_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with_two(&dir);
    select(&mut runner, "下");
    assert_eq!(
        shown_values(&runner),
        values(false, ["5", "5", "5", "#999999"])
    );

    select(&mut runner, "上");

    assert_eq!(
        shown_values(&runner),
        values(true, ["-20", "30", "40", "#c81e28"])
    );
}

// 影がオンのテキストオブジェクトの選択を外して選び直すと、影のチェックボックスと欄は、また使える。影は、変わっていない。
#[test]
fn shadow_controls_are_usable_again_after_selecting_the_shadowed_text_object_again() {
    let dir = TempDir::new().unwrap();
    let (mut runner, saved) = show_one_with_shadow(&dir);

    press_deselect(&mut runner);

    assert!(choice(&runner, SHADOW).is_none());
    click_item(&mut runner, 0);
    assert!(!choice(&runner, SHADOW).unwrap().is_disabled);
    for name in FIELDS {
        assert!(!input(&runner, name).is_disabled, "{name}");
    }
    assert_eq!(saved_one(&mut runner, &saved), ON);
}

// 影のチェックボックスを押すと、その場で、選んでいるテキストオブジェクトの影がオンになる。もう一度押すと、オフになる。
#[test]
fn shadow_check_box_turns_the_shadow_on_and_off_at_once() {
    let dir = TempDir::new().unwrap();
    let (mut runner, saved) = show_one(&dir);

    press_choice(&mut runner, SHADOW);

    assert!(choice(&runner, SHADOW).unwrap().is_selected);
    assert_eq!(saved_one(&mut runner, &saved), ON);
    press_choice(&mut runner, SHADOW);
    assert_eq!(saved_one(&mut runner, &saved), DEFAULT);
}

fn disabled_fields(runner: &TestingRunner) -> [bool; 4] {
    FIELDS.map(|name| input(runner, name).is_disabled)
}

fn lightest_in(runner: &mut TestingRunner, area: Area) -> u8 {
    let picture = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_luma8();
    (area.top as u32..area.bottom() as u32)
        .flat_map(|y| (area.left as u32..area.right() as u32).map(move |x| (x, y)))
        .map(|(x, y)| picture.get_pixel(x, y).0[0])
        .max()
        .expect("an empty area")
}

fn lightest_of_the_x_name(runner: &mut TestingRunner) -> u8 {
    let name = label_areas(runner, X_NAME)[0];
    lightest_in(runner, name)
}

// 影がオフの間、影の横のずれ、縦のずれ、ぼかし、色のコードの欄は使えず、欄の名前は暗い灰色で描かれる。影をオンにすると、欄は使えるようになり、名前は明るい色で描かれる。オフに戻すと、また使えなくなる。
#[test]
fn shadow_fields_are_usable_only_while_the_shadow_is_on() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_one(&dir);
    assert_eq!(disabled_fields(&runner), [true; 4]);
    let grey = lightest_of_the_x_name(&mut runner);
    assert!(grey < 180, "{grey}");

    press_choice(&mut runner, SHADOW);

    assert_eq!(disabled_fields(&runner), [false; 4]);
    let light = lightest_of_the_x_name(&mut runner);
    assert!(light > 180, "{light}");
    press_choice(&mut runner, SHADOW);
    assert_eq!(disabled_fields(&runner), [true; 4]);
}

// 影がオフの間、影の欄を押して、中の文字を消すキーを押し、正しい値を打っても、欄の文字も影も変わらない。
#[test]
fn typing_into_a_shadow_field_changes_nothing_while_the_shadow_is_off() {
    for (name, typed) in [(X, "1"), (Y, "1"), (BLUR, "1"), (COLOR, "c81e28")] {
        let dir = TempDir::new().unwrap();
        let (mut runner, saved) = show_one(&dir);
        let at = input(&runner, name).center;

        click(&mut runner, at);
        send_in_one_batch(&mut runner, deletes(12));
        send_in_one_batch(&mut runner, backspaces(12));
        runner.write_text(typed);
        settle(&mut runner);

        assert_eq!(
            shown_values(&runner),
            values(false, ["5", "5", "5", "#999999"]),
            "{name}"
        );
        assert_eq!(saved_one(&mut runner, &saved), DEFAULT, "{name}");
    }
}

// 影のチェックボックスは、影の4つの欄の左にある。4つの欄は、上から、横のずれ、縦のずれ、ぼかし、色のコードの順に、縦に並ぶ。ずれとぼかしの入力欄の左の端は、そろっている。
#[test]
fn shadow_check_box_is_left_of_the_four_shadow_fields_in_a_column() {
    let dir = TempDir::new().unwrap();
    let (runner, _) = show_one(&dir);

    let check_box = choice(&runner, SHADOW).unwrap().area;
    let names = [X_NAME, Y_NAME, BLUR_NAME].map(|name| label_areas(&runner, name)[0]);
    let fields = FIELDS.map(|name| input(&runner, name).area);

    for name in names {
        assert!(check_box.right() <= name.left, "{check_box:?} {name:?}");
    }
    assert!(
        check_box.top < fields[0].bottom(),
        "{check_box:?} {fields:?}"
    );
    for pair in fields.windows(2) {
        assert!(pair[0].bottom() <= pair[1].top, "{pair:?}");
    }
    for (name, field) in names.into_iter().zip(fields) {
        assert!(name.right() <= field.left, "{name:?} {field:?}");
        assert_eq!(field.left, fields[0].left, "{fields:?}");
    }
}

// ずれ、ぼかし、色のコードの欄に正しい値を打つと、Enterを押さなくても、その場で選んでいるテキストオブジェクトの影になる。
#[test]
fn typed_values_change_the_shadow_at_once() {
    let dir = TempDir::new().unwrap();
    let (mut runner, saved) = show_one(&dir);

    press_choice(&mut runner, SHADOW);
    type_into(&mut runner, X, "-20");
    type_into(&mut runner, Y, "30");
    type_into(&mut runner, BLUR, "40");
    type_into(&mut runner, COLOR, "c81e28");

    assert_eq!(saved_one(&mut runner, &saved), SHADOWED);
}

// 影のずれとぼかしの欄にフォーカスがあるときに、ショートカットのキーと「0」を押しても、欄の文字も影も変わらない。
#[test]
fn shortcut_key_and_zero_type_nothing_into_a_shadow_field() {
    let dir = TempDir::new().unwrap();
    let (mut runner, saved) = show_one(&dir);
    press_choice(&mut runner, SHADOW);

    for name in [X, Y, BLUR] {
        focus(&mut runner, name);
        runner.send_event(PlatformEvent::Keyboard {
            name: KeyboardEventName::KeyDown,
            key: Key::Character("0".to_owned()),
            code: Code::Digit0,
            modifiers: SHORTCUT_KEY,
        });
        runner.sync_and_update();

        assert_eq!(input(&runner, name).text, "5", "{name}");
    }
    assert_eq!(saved_one(&mut runner, &saved), ON);
}

// ずれとぼかしの欄は、文字の間隔の欄と同じく、全角の数字と全角のマイナスも読む。
#[test]
fn fields_read_full_width_digits_and_minus() {
    let dir = TempDir::new().unwrap();
    let (mut runner, saved) = show_one_with_shadow(&dir);

    type_into(&mut runner, X, "－２０");
    type_into(&mut runner, Y, "３０");
    type_into(&mut runner, BLUR, "４０");

    assert_eq!(saved_one(&mut runner, &saved), (true, -20, 30, 40, GREY));
}

// ずれの欄は-100と100を、ぼかしの欄は0と100を受け取る。
#[test]
fn fields_take_the_ends_of_their_ranges() {
    for (typed, expected) in [
        (["-100", "100", "0"], (true, -100, 100, 0, GREY)),
        (["100", "-100", "100"], (true, 100, -100, 100, GREY)),
    ] {
        let dir = TempDir::new().unwrap();
        let (mut runner, saved) = show_one_with_shadow(&dir);

        for (name, typed) in [X, Y, BLUR].into_iter().zip(typed) {
            type_into(&mut runner, name, typed);
        }

        assert_eq!(saved_one(&mut runner, &saved), expected);
    }
}

// 範囲の外の値や、整数でない値や、正しくない色のコードを打っても、影は変わらない。欄から離れると、欄は今の値に戻る。
#[test]
fn values_outside_the_ranges_change_nothing_and_go_back_when_the_field_is_left() {
    for (name, typed) in [
        (X, "101"),
        (X, "-101"),
        (X, "1.5"),
        (Y, "101"),
        (Y, "-101"),
        (Y, "x"),
        (BLUR, "-1"),
        (BLUR, "101"),
        (COLOR, "c81e2"),
    ] {
        let dir = TempDir::new().unwrap();
        let (mut runner, saved) = show_one_with_shadow(&dir);

        type_into(&mut runner, name, typed);
        assert_eq!(
            input(&runner, name).text,
            typed.trim_start_matches('#'),
            "{name}"
        );
        let other = if name == X { Y } else { X };
        focus(&mut runner, other);
        wait_until(&mut runner, &format!("{name} goes back"), |runner| {
            shown_values(runner) == values(true, ["5", "5", "5", "#999999"])
        });

        assert_eq!(
            shown_values(&runner),
            values(true, ["5", "5", "5", "#999999"]),
            "{name} {typed}"
        );
        assert_eq!(saved_one(&mut runner, &saved), ON, "{name} {typed}");
    }
}

// 影を選ぶと、設定のファイルに、前に選んだ影が書かれる。新しく足したテキストオブジェクトは、その影で始まる。
#[test]
fn chosen_shadow_is_written_to_the_settings_and_used_for_a_new_text_object() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_one(&dir);

    press_choice(&mut runner, SHADOW);
    type_into(&mut runner, X, "-20");

    let settings = fs::read_to_string(dir.path().join("settings.json")).unwrap();
    assert!(settings.contains(r#""text_shadow": true"#), "{settings}");
    assert!(settings.contains(r#""text_shadow_x": -20"#), "{settings}");
    super::text::add_sample_text(&mut runner);
    assert_eq!(
        shown_values(&runner),
        values(true, ["-20", "5", "5", "#999999"])
    );
}

// 影の欄（ずれ、ぼかし、色のコード）にフォーカスがあるときに打った文字は、選んでいるテキストオブジェクトに入らない。Enterを押すと、フォーカスはテキストオブジェクトに戻り、その後に打った文字は、テキストオブジェクトに足される。
#[test]
fn keys_in_a_shadow_field_stay_there_and_enter_returns_the_focus() {
    for (name, typed, shown) in [
        (X, "-12", "-12"),
        (BLUR, "12", "12"),
        (COLOR, "c81e28", "#c81e28"),
    ] {
        let dir = TempDir::new().unwrap();
        let (mut runner, _) = show_one_with_shadow(&dir);

        type_into(&mut runner, name, typed);
        assert_eq!(shown_characters(&runner), [NEW_TEXT], "{name}");
        runner.press_key(Key::Named(NamedKey::Enter));
        wait_for_the_text_focus(&mut runner);
        runner.write_text("x");
        wait_until(
            &mut runner,
            &format!("x in the text after {name}"),
            |runner| shown_characters(runner) == [format!("{NEW_TEXT}x")],
        );

        assert_eq!(
            shown_characters(&runner),
            [format!("{NEW_TEXT}x")],
            "{name}"
        );
        assert_eq!(input(&runner, name).text, shown, "{name}");
    }
}

// 影のチェックボックスを押した後に打った文字は、選んでいるテキストオブジェクトに入らない。
#[test]
fn keys_typed_after_pressing_the_shadow_check_box_do_not_reach_the_text_object() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_one(&dir);
    press_choice(&mut runner, SHADOW);

    runner.write_text("x");
    settle(&mut runner);

    assert_eq!(shown_characters(&runner), [NEW_TEXT]);
}

// 影の欄にフォーカスがあるときにEscを押しても、書式のダイアログは閉じない。次のEscでも閉じない。
#[test]
fn escape_with_a_shadow_field_focused_keeps_the_dialog() {
    for name in FIELDS {
        let dir = TempDir::new().unwrap();
        let (mut runner, _) = show_one_with_shadow(&dir);
        focus(&mut runner, name);

        press_escape(&mut runner);
        assert!(is_dialog_shown(&runner), "{name}");
        press_escape(&mut runner);

        assert!(is_dialog_shown(&runner), "{name}");
    }
}

// 「選択解除」の押下と、影の欄のキーが、描き直す前にまとめて届いても、止まらない。選択は外れ、まとめて届いたキーは影を変えない。その前に打った値は残る。
#[test]
fn shadow_key_in_the_same_batch_as_deselect_is_dropped() {
    for name in [X, COLOR] {
        let dir = TempDir::new().unwrap();
        let (mut runner, saved) = show_one_with_shadow(&dir);
        type_into(&mut runner, name, if name == X { "1" } else { "00ff0" });
        let events = press_events(&runner, DESELECT);

        send_up_with_a_key(&mut runner, events);

        assert!(choice(&runner, SHADOW).is_none(), "{name}");
        click_item(&mut runner, 0);
        assert_eq!(
            saved_one(&mut runner, &saved),
            (true, if name == X { 1 } else { 5 }, 5, 5, GREY),
            "{name}"
        );
    }
}

// テキストオブジェクトの「削除」の押下と、影の欄のキーが、描き直す前にまとめて届いても、止まらない。テキストオブジェクトは消える。
#[test]
fn shadow_key_in_the_same_batch_as_delete_is_dropped() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_one_with_shadow(&dir);
    type_into(&mut runner, Y, "1");
    let events = delete_events(&runner);

    send_up_with_a_key(&mut runner, events);

    assert!(shown_characters(&runner).is_empty());
    assert!(choice(&runner, SHADOW).is_none());
}

// 影の欄にフォーカスがあるまま、別のテキストオブジェクトを選ぶ押下と、欄のキーが、描き直す前にまとめて届いても、キーは、どちらのテキストオブジェクトの影も変えない。
#[test]
fn shadow_key_in_the_same_batch_as_selecting_another_text_object_changes_no_shadow() {
    for (name, typed) in [(X, "1"), (Y, "1"), (BLUR, "1"), (COLOR, "00ff0")] {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with_two(&dir);
        select(&mut runner, "下");
        press_choice(&mut runner, SHADOW);
        type_into(&mut runner, name, typed);
        let after_typing = saved_after(&mut runner, &dir);
        let other = items(&runner)[item_named(&runner, "上")].area.center();

        send_up_with_a_key(&mut runner, click_events(other));

        assert_eq!(saved_after(&mut runner, &dir), after_typing, "{name}");
        assert_eq!(after_typing[1], SHADOWED, "{name}");
    }
}

// 別のテキストオブジェクトを選ぶ押下と、影のチェックボックスへの補助技術の押下が、描き直す前にまとめて届いても、新しく選んだテキストオブジェクトの影は変わらない。
#[test]
fn click_on_the_shadow_check_box_in_the_same_batch_as_selecting_another_text_object_changes_nothing()
 {
    let dir = TempDir::new().unwrap();
    let mut runner = opened_with_two(&dir);
    select(&mut runner, "下");
    press_choice(&mut runner, SHADOW);
    let other = items(&runner)[item_named(&runner, "上")].area.center();
    let shadow = choice(&runner, SHADOW).unwrap().id;

    send_up_with_click_on(&mut runner, click_events(other), shadow);

    assert_eq!(
        saved_after(&mut runner, &dir),
        [(true, 5, 5, 5, GREY), SHADOWED]
    );
}

// 保存を確かめるダイアログが出ている間、影がオンでも、影のチェックボックスは補助技術の押下も受けず、欄は使えない。
#[test]
fn shadow_controls_refuse_an_accessibility_click_while_the_question_is_shown() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_one_with_shadow(&dir);
    press_new_sheet(&mut runner);
    assert!(has_question(&runner));

    assert!(!runner.send_accessibility_action(click_action(choice(&runner, SHADOW).unwrap().id)));
    for name in FIELDS {
        assert!(input(&runner, name).is_disabled, "{name}");
    }
}

fn close_settings_with_escape(runner: &mut TestingRunner) {
    for _ in 0..2 {
        if !label_areas(runner, SETTINGS_TITLE).is_empty() {
            press_escape(runner);
        }
    }
    assert!(label_areas(runner, SETTINGS_TITLE).is_empty());
    assert!(is_dialog_shown(runner));
}

// 影がオンのとき、台紙の設定のダイアログが出ている間に、影のチェックボックスと欄の位置を押しても、影は変わらない。設定のダイアログを閉じた後に打った文字も、影の欄に入らない。押した位置に設定のダイアログの入力欄があると、最初のEscはその欄のフォーカスを外すだけなので、設定のダイアログが閉じるまでEscを押す。
#[test]
fn pressing_the_shadow_controls_under_the_settings_dialog_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let (mut runner, saved) = show_one_with_shadow(&dir);
    let check_box = choice(&runner, SHADOW).unwrap().area.center();
    let x = input(&runner, X).center;
    open_settings(&mut runner);

    click(&mut runner, check_box);
    click(&mut runner, x);
    close_settings_with_escape(&mut runner);
    runner.write_text("9");
    runner.sync_and_update();

    assert_eq!(input(&runner, X).text, "5");
    assert_eq!(saved_one(&mut runner, &saved), ON);
}

// 書式のダイアログの影を押し、欄に打ち、選択を外し、また選び、閉じても、1回の更新に同じ子が2回出ない。
#[test]
fn the_shadow_controls_list_no_child_twice() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let mut updates = Vec::new();
    let press = click_events(choice(&runner, SHADOW).unwrap().area.center());
    updates.extend(updates_after(&mut runner, press));
    focus(&mut runner, X);
    updates.extend(updates_after(
        &mut runner,
        vec![super::sheet_size_dialog::typed_character("1")],
    ));
    let deselect = press_events(&runner, DESELECT);
    updates.extend(updates_after(&mut runner, deselect));
    let select = click_events(items(&runner)[0].area.center());
    updates.extend(updates_after(&mut runner, select));
    let close = press_events(&runner, CLOSE);
    updates.extend(updates_after(&mut runner, close));

    for update in &updates {
        assert_eq!(duplicate_children(update), Vec::<NodeId>::new());
    }
}

// ずれとぼかしの欄の右に、受け入れる範囲が、欄と同じ行に、ダイアログの中に収まって、1行で出る。ずれは「(-100%-100%)」、ぼかしは「(0%-100%)」である。日本語でも英語でも同じである。
#[test]
fn offset_and_blur_fields_show_their_ranges_on_their_right_in_each_language() {
    in_each_language(check_the_ranges_of_the_shadow_fields);
}

fn check_the_ranges_of_the_shadow_fields() {
    let dir = TempDir::new().unwrap();
    let (runner, _) = show_one(&dir);
    let dialog = dialog_area(&runner);

    for (name, text) in [
        (tr(X, "Shadow X offset"), "(-100%-100%)"),
        (tr(Y, "Shadow Y offset"), "(-100%-100%)"),
        (tr(BLUR, "Shadow blur"), "(0%-100%)"),
    ] {
        let field = input(&runner, name).area;
        let range = label_areas(&runner, text)
            .into_iter()
            .find(|range| (field.top..=field.bottom()).contains(&range.center().1))
            .unwrap_or_else(|| panic!("missing the range of {name}"));

        assert!(range.left >= field.right(), "{name}: {range:?} {field:?}");
        assert!(
            range.right() <= dialog.right(),
            "{name}: {range:?} {dialog:?}"
        );
        assert!(range.height <= field.height, "{name}: {range:?} {field:?}");
    }
}
