use std::{fs, path::Path};

use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::SHORTCUT_KEY;
use super::sheet_view::has_sheet_size;
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, label_area, painted_color, start_new_sheet,
};
use super::waiting::settle;

const OPACITY: &str = "不透明度";
const ANGLE: &str = "角度";
const OBJECT_WIDTH: &str = "幅";
const OBJECT_HEIGHT: &str = "高さ";
const DIALOG_TITLE: &str = "台紙サイズ";
const CREATE: &str = "作成";
const PRIMARY: [u8; 3] = [103, 80, 164];
const CANCEL: &str = "キャンセル";
const NEW_SHEET: &str = "新規作成";
const A4: &str = "A4(144dpi) - 1192x1684";
const POSTCARD: &str = "はがき(288dpi) - 1134x1678";
const THREE_TO_FOUR: &str = "3:4 - 1200x1600";
const SQUARE: &str = "1:1 - 1000x1000";
const NO_PRESET: &str = "ユーザー指定値";
const INVALID: &str = "横と縦は、1pxから16384pxまでの整数で入力してください。";

pub(super) fn launch(settings_dir: &Path) -> TestingRunner {
    start_new_sheet(settings_dir, (1024., 768.), 1., cancelled_dialogs())
}

fn label_center(runner: &TestingRunner, text: &str) -> Option<(f64, f64)> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        let is_icon = accessibility.builder.role() == AccessibilityRole::SvgRoot
            && accessibility.builder.label() == Some(text);
        let is_label = Label::try_downcast(element).is_some_and(|label| label.text == text);
        (is_icon || is_label).then(|| {
            let center = node.layout().area.center();
            (center.x as f64, center.y as f64)
        })
    })
}

fn has_label(runner: &TestingRunner, text: &str) -> bool {
    label_center(runner, text).is_some()
}

fn count_labels(runner: &TestingRunner, text: &str) -> usize {
    runner
        .find_many(|_, element| Label::try_downcast(element).filter(|label| label.text == text))
        .len()
}

fn click_label(runner: &mut TestingRunner, text: &str) {
    let point = label_center(runner, text).unwrap_or_else(|| panic!("missing label: {text}"));
    runner.click_cursor(point);
    settle(runner);
}

pub(super) struct Field {
    pub(super) center: (f64, f64),
    pub(super) text: String,
}

pub(super) const COLOR_CODE: &str = "色のコード";

pub(super) fn color_code_area(runner: &TestingRunner) -> Option<Area> {
    group_area(runner, COLOR_CODE)
}

pub(super) fn group_area(runner: &TestingRunner, name: &str) -> Option<Area> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.label() == Some(name)
            && accessibility.builder.role() == AccessibilityRole::Group)
            .then(|| area_of(&node))
    })
}

fn is_inside(area: Option<Area>, center: (f64, f64)) -> bool {
    area.is_some_and(|area| {
        let (x, y) = (center.0 as f32, center.1 as f32);
        (area.left..=area.right()).contains(&x) && (area.top..=area.bottom()).contains(&y)
    })
}

pub(super) fn color_code_field(runner: &TestingRunner) -> Field {
    field_in(runner, COLOR_CODE).expect("missing the color code field")
}

pub(super) fn field_in(runner: &TestingRunner, name: &str) -> Option<Field> {
    let area = group_area(runner, name);
    text_inputs(runner)
        .into_iter()
        .find(|field| is_inside(area, field.center))
}

pub(super) fn fields(runner: &TestingRunner) -> Vec<Field> {
    let others = [
        color_code_area(runner),
        group_area(runner, OPACITY),
        group_area(runner, ANGLE),
        group_area(runner, OBJECT_WIDTH),
        group_area(runner, OBJECT_HEIGHT),
    ];
    text_inputs(runner)
        .into_iter()
        .filter(|field| !others.iter().any(|area| is_inside(*area, field.center)))
        .collect()
}

pub(super) fn type_color_code(runner: &mut TestingRunner, text: &str) {
    runner.click_cursor(color_code_field(runner).center);
    runner.sync_and_update();
    let mut clearing = deletes(12);
    clearing.extend(backspaces(12));
    send_in_one_batch(runner, clearing);
    runner.write_text(text);
    runner.sync_and_update();
}

fn text_inputs(runner: &TestingRunner) -> Vec<Field> {
    runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::TextInput).then(|| {
            let center = node.layout().area.center();
            Field {
                center: (center.x as f64, center.y as f64),
                text: accessibility
                    .builder
                    .label()
                    .unwrap_or_default()
                    .to_string(),
            }
        })
    })
}

pub(super) fn field_texts(runner: &TestingRunner) -> (String, String) {
    let mut fields = fields(runner).into_iter();
    let width = fields.next().expect("missing the width field");
    let height = fields.next().expect("missing the height field");
    assert!(
        fields.next().is_none(),
        "the dialog has more than two size fields"
    );
    (width.text, height.text)
}

pub(super) fn type_into_width(runner: &mut TestingRunner, text: &str) {
    let width = fields(runner)
        .into_iter()
        .next()
        .expect("missing the width field");
    runner.click_cursor(width.center);
    runner.sync_and_update();
    runner.write_text(text);
    runner.sync_and_update();
}

fn save_last_size(settings_dir: &Path, width: u32, height: u32) {
    fs::write(
        settings_dir.join("settings.json"),
        format!(r#"{{"sheet_width": {width}, "sheet_height": {height}}}"#),
    )
    .unwrap();
}

// スタートアップダイアログで「新規作成」を押すと、台紙サイズのダイアログが出る。台紙は、まだ表示されない。スタートアップダイアログのボタンは、もう表示されない。
#[test]
fn sheet_size_dialog_is_shown_after_new_sheet_is_pressed() {
    let dir = TempDir::new().unwrap();

    let runner = launch(dir.path());

    assert!(has_label(&runner, DIALOG_TITLE));
    assert!(has_label(&runner, CREATE));
    assert!(!has_sheet_size(&runner, 1192, 1684));
    assert!(!has_label(&runner, "新規作成"));
    assert!(!has_label(&runner, "保存したファイルを開く"));
}

// 「作成」は、テーマの強調の色で塗られる。
#[test]
fn create_background_is_the_primary_color() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    let label = label_area(&runner, |label| label == CREATE).unwrap();

    let color = painted_color(&mut runner, (label.left - 4., label.center().1));

    assert_eq!(color, PRIMARY);
}

// 台紙サイズのダイアログには、「開く」のボタンがない。
#[test]
fn sheet_size_dialog_has_no_open_button() {
    let dir = TempDir::new().unwrap();

    let runner = launch(dir.path());

    assert!(!has_label(&runner, "開く"));
}

// 「作成」を押すと、ダイアログが閉じ、入力されていたサイズの台紙が表示される。初めての起動では、A4(144dpi)の1192px×1684pxが入力されている。
#[test]
fn create_button_closes_the_dialog_and_shows_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());

    click_label(&mut runner, CREATE);

    assert!(!has_label(&runner, DIALOG_TITLE));
    assert!(has_sheet_size(&runner, 1192, 1684));
}

// ダイアログには、前回のサイズが入力されている。
#[test]
fn dialog_starts_with_the_last_sheet_size() {
    let dir = TempDir::new().unwrap();
    save_last_size(dir.path(), 640, 480);
    let mut runner = launch(dir.path());

    click_label(&mut runner, CREATE);

    assert!(has_sheet_size(&runner, 640, 480));
}

// 台紙を作ると、そのサイズが設定のフォルダーに保存される。次の起動では、ダイアログにそのサイズが入力されている。
#[test]
fn created_sheet_size_is_in_the_dialog_at_the_next_launch() {
    let dir = TempDir::new().unwrap();
    let mut first = launch(dir.path());
    type_into_width(&mut first, "0");
    click_label(&mut first, CREATE);

    let second = launch(dir.path());

    assert_eq!(
        field_texts(&second),
        ("11920".to_owned(), "1684".to_owned())
    );
}

// 設定を保存できなくても、台紙は作られる。前回のサイズは、入力の手間を省くだけのものだからである。
#[test]
fn sheet_is_shown_even_when_the_settings_cannot_be_saved() {
    let dir = TempDir::new().unwrap();
    let blocked = dir.path().join("blocked");
    fs::write(&blocked, "").unwrap();
    let mut runner = launch(&blocked);

    click_label(&mut runner, CREATE);

    assert!(has_sheet_size(&runner, 1192, 1684));
}

// 入力欄に打った数が、台紙のサイズになる。1192の後ろに0を打つと、横は11920pxになる。
#[test]
fn typed_width_becomes_the_width_of_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());

    type_into_width(&mut runner, "0");
    click_label(&mut runner, CREATE);

    assert!(has_sheet_size(&runner, 11920, 1684));
}

// 入力が台紙サイズとして正しくないとき、その理由が表示され、「作成」を押しても台紙は作られず、その大きさは設定に書かれない。1192の後ろに00を打つと、横は上限を超える。
#[test]
fn create_button_does_nothing_while_the_input_is_not_a_sheet_size() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());

    type_into_width(&mut runner, "00");
    assert!(has_label(&runner, INVALID));
    click_label(&mut runner, CREATE);

    assert!(has_label(&runner, DIALOG_TITLE));
    let settings = std::fs::read_to_string(dir.path().join("settings.json")).unwrap_or_default();
    assert!(!settings.contains("119200"), "{settings}");
}

// 入力が正しい間は、正しくない理由は表示されない。
#[test]
fn no_reason_is_shown_while_the_input_is_a_sheet_size() {
    let dir = TempDir::new().unwrap();

    let runner = launch(dir.path());

    assert!(!has_label(&runner, INVALID));
}

// 初めての起動では、メニューでA4(144dpi)が選ばれている。
#[test]
fn a4_is_selected_in_the_menu_on_the_first_launch() {
    let dir = TempDir::new().unwrap();

    let runner = launch(dir.path());

    assert!(has_label(&runner, A4));
    assert!(!has_label(&runner, NO_PRESET));
}

// メニューで規定値を選ぶと、その値が入力欄に入り、メニューはその規定値を選んだ状態になる。
#[test]
fn choosing_a_preset_fills_the_fields() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());

    click_label(&mut runner, A4);
    click_label(&mut runner, SQUARE);
    assert_eq!(count_labels(&runner, SQUARE), 1);
    assert!(!has_label(&runner, A4));

    assert_eq!(field_texts(&runner), ("1000".into(), "1000".into()));
}

// 入力欄の値がどの規定値とも違うとき、メニューはどの規定値も選んでいない。
#[test]
fn no_preset_is_selected_while_the_fields_differ_from_every_preset() {
    let dir = TempDir::new().unwrap();
    save_last_size(dir.path(), 640, 480);

    let runner = launch(dir.path());

    assert!(has_label(&runner, NO_PRESET));
    assert!(!has_label(&runner, A4));
}

// 入力欄を書き換えて規定値と違う値にすると、メニューの選択が外れる。
#[test]
fn typing_a_different_size_clears_the_selected_preset() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());

    type_into_width(&mut runner, "0");

    assert!(has_label(&runner, NO_PRESET));
    assert!(!has_label(&runner, A4));
}

// メニューで別の規定値を選んでも、ダイアログの幅は変わらない。ダイアログは画面の中央にあるので、幅が変わると見出しの位置が動く。
#[test]
fn dialog_keeps_its_width_when_another_preset_is_chosen() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    let before = label_center(&runner, DIALOG_TITLE).unwrap();

    click_label(&mut runner, A4);
    click_label(&mut runner, SQUARE);

    assert_eq!(label_center(&runner, DIALOG_TITLE).unwrap(), before);
}

// 前回のサイズが規定値と同じとき、メニューはその規定値を選んでいる。
#[test]
fn preset_of_the_last_sheet_size_is_selected_in_the_menu() {
    let dir = TempDir::new().unwrap();
    save_last_size(dir.path(), 1200, 1600);

    let runner = launch(dir.path());

    assert!(has_label(&runner, THREE_TO_FOUR));
    assert!(!has_label(&runner, A4));
}

// 入力が正しくないときにメニューで規定値を選ぶと、入力欄が規定値で置き換わり、台紙を作れる。
#[test]
fn choosing_a_preset_replaces_an_input_that_is_not_a_sheet_size() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    type_into_width(&mut runner, "00");

    click_label(&mut runner, NO_PRESET);
    click_label(&mut runner, SQUARE);
    assert!(!has_label(&runner, INVALID));
    click_label(&mut runner, CREATE);

    assert!(has_sheet_size(&runner, 1000, 1000));
}

// 台紙の画面では、台紙のサイズの表示が、ウィンドウの中に見えている。台紙がウィンドウより大きくても、見えている。
#[test]
fn size_of_the_sheet_is_visible_in_the_window() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());

    click_label(&mut runner, CREATE);

    let (x, y) = label_center(&runner, "1192px").unwrap();
    assert!((0. ..1024.).contains(&x), "x = {x}");
    assert!((0. ..768.).contains(&y), "y = {y}");
}

// 数字でない文字は、入力欄に入らない。abcと打っても、横は1192のままである。
#[test]
fn characters_that_are_not_digits_do_not_enter_the_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());

    type_into_width(&mut runner, "abc");

    assert_eq!(field_texts(&runner), ("1192".into(), "1684".into()));
}

// 全角の数字は、半角の数字として入力欄に入る。1192の後ろに全角の０を打つと、横の入力欄は11920になる。
#[test]
fn full_width_digit_enters_the_field_as_a_half_width_digit() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());

    type_into_width(&mut runner, "０");

    assert_eq!(field_texts(&runner), ("11920".into(), "1684".into()));
}

// 横の欄にフォーカスがあるときに、ショートカットのキーと「0」を押しても、欄の文字は変わらない。
#[test]
fn shortcut_key_and_zero_type_nothing_into_the_width_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    focus_width(&mut runner);

    runner.send_event(shortcut_key_and_zero());
    runner.sync_and_update();

    assert_eq!(field_texts(&runner), ("1192".into(), "1684".into()));
}

pub(super) fn shortcut_key_and_zero() -> PlatformEvent {
    PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character("0".to_owned()),
        code: Code::Digit0,
        modifiers: SHORTCUT_KEY,
    }
}

fn preset_labels_from_top(runner: &TestingRunner) -> Vec<String> {
    let presets = [A4, POSTCARD, THREE_TO_FOUR, SQUARE];
    let mut labels: Vec<(f32, String)> = runner.find_many(|node, element| {
        Label::try_downcast(element)
            .filter(|label| presets.contains(&label.text.as_ref()))
            .map(|label| (node.layout().area.center().y, label.text.to_string()))
    });
    labels.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut texts: Vec<String> = labels.into_iter().map(|(_, text)| text).collect();
    texts.dedup();
    texts
}

// メニューを開くと、規定値が、A4(144dpi)、はがき(288dpi)、3:4、1:1の順に、上から並ぶ。
#[test]
fn opened_menu_lists_a4_then_postcard_then_three_to_four_then_square() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());

    click_label(&mut runner, A4);

    assert_eq!(
        preset_labels_from_top(&runner),
        [A4, POSTCARD, THREE_TO_FOUR, SQUARE]
    );
}

// メニューで「はがき(288dpi)」を選ぶと、入力欄に1134と1678が入る。
#[test]
fn choosing_the_postcard_preset_fills_its_size() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());

    click_label(&mut runner, A4);
    click_label(&mut runner, POSTCARD);

    assert_eq!(field_texts(&runner), ("1134".into(), "1678".into()));
    assert!(has_label(&runner, POSTCARD));
}

// 「作成」を2回、描き直す前にまとめて押しても、止まらずに台紙が1枚作られる。
#[test]
fn pressing_create_twice_before_a_redraw_does_not_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    let cursor = label_center(&runner, CREATE).expect("missing the create button");
    runner.press_cursor(cursor);
    runner.sync_and_update();
    for _ in 0..2 {
        runner.send_event(PlatformEvent::Mouse {
            name: MouseEventName::MouseUp,
            cursor: cursor.into(),
            button: Some(MouseButton::Left),
        });
    }
    settle(&mut runner);

    assert!(!has_label(&runner, DIALOG_TITLE));
    assert!(has_sheet_size(&runner, 1192, 1684));
}

// 台紙サイズのダイアログには、「作成」の下に「キャンセル」のボタンがある。
#[test]
fn cancel_button_is_below_the_create_button() {
    let dir = TempDir::new().unwrap();

    let runner = launch(dir.path());

    let create = label_area(&runner, |text| text == CREATE).expect("missing the create button");
    let cancel = label_area(&runner, |text| text == CANCEL).expect("missing the cancel button");
    assert!(create.bottom() < cancel.top, "{create:?} {cancel:?}");
}

// 「キャンセル」を押すと、台紙サイズのダイアログが閉じ、スタートアップダイアログに戻る。台紙は作られない。
#[test]
fn cancel_goes_back_to_the_start_up_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());

    click_label(&mut runner, CANCEL);

    assert!(has_label(&runner, NEW_SHEET));
    assert!(has_label(&runner, "保存したファイルを開く"));
    assert!(!has_label(&runner, DIALOG_TITLE));
}

// 「キャンセル」で戻ると、入力欄に打った値は捨てられる。もう一度「新規作成」を押すと、前回の台紙のサイズが入っている。
#[test]
fn cancel_drops_the_typed_values() {
    let dir = TempDir::new().unwrap();
    save_last_size(dir.path(), 640, 480);
    let mut runner = launch(dir.path());
    type_into_width(&mut runner, "9");

    click_label(&mut runner, CANCEL);
    click_label(&mut runner, NEW_SHEET);

    assert_eq!(field_texts(&runner), ("640".into(), "480".into()));
}

pub(super) fn focus_width(runner: &mut TestingRunner) {
    let width = fields(runner)
        .into_iter()
        .next()
        .expect("missing the width field");
    runner.click_cursor(width.center);
    runner.sync_and_update();
}

pub(super) fn mouse_at(runner: &TestingRunner, name: MouseEventName, text: &str) -> PlatformEvent {
    let cursor = label_center(runner, text).unwrap_or_else(|| panic!("missing label: {text}"));
    PlatformEvent::Mouse {
        name,
        cursor: cursor.into(),
        button: Some(MouseButton::Left),
    }
}

pub(super) fn press_down(runner: &mut TestingRunner, text: &str) {
    let down = mouse_at(runner, MouseEventName::MouseDown, text);
    runner.send_event(down);
    runner.sync_and_update();
}

pub(super) fn backspaces(count: usize) -> Vec<PlatformEvent> {
    (0..count)
        .map(|_| PlatformEvent::Keyboard {
            name: KeyboardEventName::KeyDown,
            key: Key::Named(NamedKey::Backspace),
            code: Code::Unidentified,
            modifiers: Modifiers::default(),
        })
        .collect()
}

pub(super) fn deletes(count: usize) -> Vec<PlatformEvent> {
    (0..count)
        .map(|_| PlatformEvent::Keyboard {
            name: KeyboardEventName::KeyDown,
            key: Key::Named(NamedKey::Delete),
            code: Code::Unidentified,
            modifiers: Modifiers::default(),
        })
        .collect()
}

pub(super) fn typed_character(character: &str) -> PlatformEvent {
    PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character(character.to_owned()),
        code: Code::Unidentified,
        modifiers: Modifiers::default(),
    }
}

pub(super) fn send_in_one_batch(runner: &mut TestingRunner, events: Vec<PlatformEvent>) {
    for event in events {
        runner.send_event(event);
    }
    settle(runner);
}

// 幅の欄を空にする打鍵と「作成」の押下が、描き直す前にまとめて届いても、止まらない。押下は捨てられ、台紙は作られない。
#[test]
fn create_press_in_the_same_batch_as_emptying_a_field_is_dropped() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    focus_width(&mut runner);
    press_down(&mut runner, CREATE);
    let mut events = backspaces(4);
    events.push(mouse_at(&runner, MouseEventName::MouseUp, CREATE));

    send_in_one_batch(&mut runner, events);

    assert!(has_label(&runner, DIALOG_TITLE));
    assert_eq!(field_texts(&runner).0, "");
}

fn open_menu_away_from_the_items(runner: &mut TestingRunner, shown: &str) {
    click_label(runner, shown);
    runner.move_cursor((1., 1.));
    runner.sync_and_update();
}

fn marked_presets(runner: &TestingRunner) -> Vec<String> {
    let items: Vec<(Area, Fill)> = runner.find_many(|node, element| {
        (element.accessibility().builder.role() == AccessibilityRole::ListBoxOption)
            .then(|| {
                Rect::try_downcast(element).map(|rect| (area_of(&node), rect.style.background))
            })
            .flatten()
    });
    assert_eq!(items.len(), 4, "the menu is not open");
    let marked: Vec<Area> = items
        .into_iter()
        .filter(|(_, background)| *background != Fill::from(Color::TRANSPARENT))
        .map(|(area, _)| area)
        .collect();
    [A4, POSTCARD, THREE_TO_FOUR, SQUARE]
        .into_iter()
        .filter(|text| {
            label_areas(runner, text)
                .into_iter()
                .any(|label| marked.iter().any(|item| item.contains(label.center())))
        })
        .map(str::to_owned)
        .collect()
}

fn label_areas(runner: &TestingRunner, text: &str) -> Vec<Area> {
    runner.find_many(|node, element| {
        Label::try_downcast(element)
            .filter(|label| label.text == text)
            .map(|_| area_of(&node))
    })
}

// 開いたメニューでは、今の規定値の項目だけが、背景の色で選ばれた印を持つ。初めての起動では、A4(144dpi)である。
#[test]
fn only_the_current_preset_is_marked_in_the_opened_menu() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());

    open_menu_away_from_the_items(&mut runner, A4);

    assert_eq!(marked_presets(&runner), [A4]);
}

// 別の規定値を選んでからメニューを開くと、選ばれた印は、その規定値の項目に移っている。
#[test]
fn mark_in_the_opened_menu_moves_to_the_chosen_preset() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    click_label(&mut runner, A4);
    click_label(&mut runner, SQUARE);

    open_menu_away_from_the_items(&mut runner, SQUARE);

    assert_eq!(marked_presets(&runner), [SQUARE]);
}

// 入力欄の値がどの規定値とも違うとき、開いたメニューでは、フォーカスが先頭の項目から始まるので、先頭のA4(144dpi)だけが塗られる。
#[test]
fn first_item_is_marked_in_the_opened_menu_while_the_fields_differ_from_every_preset() {
    let dir = TempDir::new().unwrap();
    save_last_size(dir.path(), 640, 480);
    let mut runner = launch(dir.path());

    open_menu_away_from_the_items(&mut runner, NO_PRESET);

    assert_eq!(marked_presets(&runner), [A4]);
}

fn list_around_the_presets(runner: &TestingRunner) -> Area {
    let centers: Vec<(f32, f32)> = [A4, POSTCARD, THREE_TO_FOUR, SQUARE]
        .into_iter()
        .flat_map(|text| label_areas(runner, text))
        .map(|area| area.center())
        .collect();
    assert_eq!(centers.len(), 4, "the list is not open");
    let lists: Vec<Area> = runner.find_many(|node, element| {
        Rect::try_downcast(element)
            .map(|_| area_of(&node))
            .filter(|area| centers.iter().all(|center| area.contains(*center)))
    });
    lists
        .into_iter()
        .min_by(|a, b| (a.width * a.height).total_cmp(&(b.width * b.height)))
        .expect("missing the list")
}

// 規定値のプルダウンを開くと、一覧の外枠は角が丸くない。どの規定値とも違う大きさで開き、一覧の四隅の内側が、その隅の行の中ほどと同じ色であることと、一覧の角の丸みが0であることを確かめる。先頭の行は、フォーカスがあるので青く塗られている。
#[test]
fn opened_preset_list_has_square_corners() {
    let dir = TempDir::new().unwrap();
    save_last_size(dir.path(), 640, 480);
    let mut runner = launch(dir.path());

    open_menu_away_from_the_items(&mut runner, NO_PRESET);

    let list = list_around_the_presets(&runner);
    let top_row = painted_color(&mut runner, (list.center().0, list.top + 4.));
    let bottom_row = painted_color(&mut runner, (list.center().0, list.bottom() - 4.));
    let inside = [
        ((list.left + 1.5, list.top + 1.5), top_row),
        ((list.right() - 2.5, list.top + 1.5), top_row),
        ((list.left + 1.5, list.bottom() - 2.5), bottom_row),
        ((list.right() - 2.5, list.bottom() - 2.5), bottom_row),
    ];
    for (corner, color) in inside {
        assert_eq!(
            painted_color(&mut runner, corner),
            color,
            "{corner:?} of {list:?}"
        );
    }
    let radii: Vec<CornerRadius> = runner.find_many(|_, element| {
        (element.accessibility().builder.role() == AccessibilityRole::ListBox)
            .then(|| Rect::try_downcast(element).map(|rect| rect.style.corner_radius))
            .flatten()
    });
    assert_eq!(radii, [CornerRadius::new_all(0.)]);
}

// 規定値の一覧を開いて、一覧の外のダイアログの見出しを押すと、一覧が閉じ、入力欄の値は変わらない。
#[test]
fn pressing_outside_the_preset_list_closes_it_without_choosing() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    click_label(&mut runner, A4);
    assert!(has_label(&runner, SQUARE));

    click_label(&mut runner, DIALOG_TITLE);

    assert!(!has_label(&runner, SQUARE));
    assert_eq!(field_texts(&runner), ("1192".into(), "1684".into()));
}

const FOCUS_RING: [u8; 3] = [0, 120, 255];

fn press(runner: &mut TestingRunner, key: Key) {
    runner.press_key(key);
    settle(runner);
}

fn space() -> Key {
    Key::Character(" ".into())
}

fn focused_role(runner: &mut TestingRunner) -> Option<AccessibilityRole> {
    let focus = runner.sync_and_update().focus;
    runner.find(|_, element| {
        let accessibility = element.accessibility();
        (accessibility.a11y_id == Some(focus)).then(|| accessibility.builder.role())
    })
}

fn focused_name(runner: &mut TestingRunner) -> Option<String> {
    let focus = runner.sync_and_update().focus;
    runner.find(|_, element| {
        let accessibility = element.accessibility();
        (accessibility.a11y_id == Some(focus))
            .then(|| accessibility.builder.label().map(str::to_owned))
            .flatten()
    })
}

fn has_focus_ring(runner: &mut TestingRunner) -> bool {
    let ring = Border::new()
        .fill(Color::from_rgb(FOCUS_RING[0], FOCUS_RING[1], FOCUS_RING[2]))
        .width(2.)
        .alignment(BorderAlignment::Inner);
    let focus = runner.sync_and_update().focus;
    runner
        .find(|_, element| {
            (element.accessibility().a11y_id == Some(focus))
                .then(|| Rect::try_downcast(element).map(|rect| rect.style.borders.contains(&ring)))
                .flatten()
        })
        .unwrap_or(false)
}

fn open_rows(runner: &TestingRunner) -> usize {
    runner
        .find_many(|_, element| {
            (element.accessibility().builder.role() == AccessibilityRole::ListBoxOption)
                .then_some(())
        })
        .len()
}

pub(super) fn navigate_with_the_keyboard(runner: &TestingRunner) {
    runner.run_in(|| {
        let mut mode = Platform::get().current_window().navigation_mode;
        mode.set(NavigationMode::Keyboard);
    });
}

pub(super) fn tab_to_the_presets(runner: &mut TestingRunner) {
    for _ in 0..20 {
        if focused_role(runner) == Some(AccessibilityRole::ComboBox) {
            return;
        }
        press(runner, Key::Named(NamedKey::Tab));
    }
    panic!("Tab does not reach the preset button");
}

// キーボードで操作しているときに、Tabで規定値のボタンにフォーカスが来ても、一覧は開かず、ボタンにフォーカスの枠が出る。
#[test]
fn tab_to_the_preset_button_shows_the_focus_ring_without_opening_the_list() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    navigate_with_the_keyboard(&runner);

    tab_to_the_presets(&mut runner);

    assert_eq!(open_rows(&runner), 0);
    assert!(has_focus_ring(&mut runner));
}

// Tabでフォーカスを移した規定値のボタンでEnterかスペースを押すと、一覧が開く。
#[test]
fn enter_or_space_on_the_preset_button_opens_the_list() {
    for key in [Key::Named(NamedKey::Enter), space()] {
        let dir = TempDir::new().unwrap();
        let mut runner = launch(dir.path());
        tab_to_the_presets(&mut runner);

        press(&mut runner, key);

        assert_eq!(open_rows(&runner), 4);
    }
}

// キーボードで操作しているときに、A4(144dpi)の規定値の一覧をキーで開き、↓で次の行にフォーカスを移すと、その行だけが青く塗られ、今の規定値の行は塗られず、行に枠は出ない。
#[test]
fn arrow_down_moves_the_focus_to_a_row_filled_with_blue() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    navigate_with_the_keyboard(&runner);
    tab_to_the_presets(&mut runner);
    press(&mut runner, Key::Named(NamedKey::Enter));

    press(&mut runner, Key::Named(NamedKey::ArrowDown));

    assert_eq!(
        focused_role(&mut runner),
        Some(AccessibilityRole::ListBoxOption)
    );
    assert_eq!(focused_name(&mut runner).as_deref(), Some(POSTCARD));
    assert_eq!(super::keyboard::filled_rows(&mut runner), [POSTCARD]);
    assert!(!has_focus_ring(&mut runner));
}

// 規定値の一覧の行に↑と↓でフォーカスを移し、Enterかスペースを押すと、その規定値が横と縦の欄に入り、一覧が閉じ、フォーカスはボタンに戻る。
#[test]
fn keys_choose_a_preset_and_bring_the_focus_back_to_the_button() {
    for key in [Key::Named(NamedKey::Enter), space()] {
        let dir = TempDir::new().unwrap();
        let mut runner = launch(dir.path());
        tab_to_the_presets(&mut runner);
        press(&mut runner, Key::Named(NamedKey::Enter));
        for _ in 0..4 {
            press(&mut runner, Key::Named(NamedKey::ArrowDown));
        }
        press(&mut runner, Key::Named(NamedKey::ArrowUp));
        assert_eq!(focused_name(&mut runner).as_deref(), Some(SQUARE));

        press(&mut runner, key);

        assert_eq!(field_texts(&runner), ("1000".into(), "1000".into()));
        assert_eq!(open_rows(&runner), 0);
        assert_eq!(focused_role(&mut runner), Some(AccessibilityRole::ComboBox));
    }
}

fn press_shift_tab(runner: &mut TestingRunner) {
    for name in [KeyboardEventName::KeyDown, KeyboardEventName::KeyUp] {
        runner.send_event(PlatformEvent::Keyboard {
            name,
            key: Key::Named(NamedKey::Tab),
            code: Code::Tab,
            modifiers: Modifiers::SHIFT,
        });
    }
    settle(runner);
}

// 規定値の一覧をEnterで開いたあと、行でTabを押してボタンに戻り、もう一度Tabでボタンから離れ、Shift+Tabでボタンに戻っても、一覧は開かない。
#[test]
fn list_stays_closed_after_tabbing_away_and_back() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    tab_to_the_presets(&mut runner);
    press(&mut runner, Key::Named(NamedKey::Enter));
    assert_eq!(open_rows(&runner), 4);

    press(&mut runner, Key::Named(NamedKey::Tab));
    press(&mut runner, Key::Named(NamedKey::Tab));
    press_shift_tab(&mut runner);

    assert_eq!(focused_role(&mut runner), Some(AccessibilityRole::ComboBox));
    assert_eq!(open_rows(&runner), 0);
}

// 規定値の一覧の行にフォーカスがあるときにTabを押すと、一覧が閉じ、フォーカスは規定値のボタンに戻る。
#[test]
fn tab_on_a_row_closes_the_list_and_focuses_the_button() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    tab_to_the_presets(&mut runner);
    press(&mut runner, Key::Named(NamedKey::Enter));
    press(&mut runner, Key::Named(NamedKey::ArrowDown));

    press(&mut runner, Key::Named(NamedKey::Tab));

    assert_eq!(open_rows(&runner), 0);
    assert_eq!(focused_role(&mut runner), Some(AccessibilityRole::ComboBox));
}

// 規定値の一覧の行にキーボードでフォーカスを移したあと、規定値のボタンを押すと、一覧が閉じる。
#[test]
fn pressing_the_button_while_a_row_has_the_focus_closes_the_list() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    tab_to_the_presets(&mut runner);
    press(&mut runner, Key::Named(NamedKey::Enter));
    press(&mut runner, Key::Named(NamedKey::ArrowDown));

    click_label(&mut runner, A4);

    assert_eq!(open_rows(&runner), 0);
}

// キーで開いた規定値の一覧では、今の規定値の行にフォーカスがあり、青く塗られるのはその行だけである。
#[test]
fn enter_opens_the_preset_list_with_the_focus_on_the_current_preset() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    click_label(&mut runner, A4);
    click_label(&mut runner, SQUARE);
    navigate_with_the_keyboard(&runner);
    tab_to_the_presets(&mut runner);

    press(&mut runner, Key::Named(NamedKey::Enter));

    assert_eq!(
        focused_role(&mut runner),
        Some(AccessibilityRole::ListBoxOption)
    );
    assert_eq!(focused_name(&mut runner).as_deref(), Some(SQUARE));
    assert_eq!(super::keyboard::filled_rows(&mut runner), [SQUARE]);
}

// 入力欄の値がどの規定値とも違うとき、キーで開いた規定値の一覧では、先頭の行にフォーカスがある。
#[test]
fn enter_opens_the_preset_list_on_the_first_row_while_the_fields_differ_from_every_preset() {
    let dir = TempDir::new().unwrap();
    save_last_size(dir.path(), 640, 480);
    let mut runner = launch(dir.path());
    navigate_with_the_keyboard(&runner);
    tab_to_the_presets(&mut runner);

    press(&mut runner, Key::Named(NamedKey::Enter));

    assert_eq!(focused_name(&mut runner).as_deref(), Some(A4));
    assert_eq!(super::keyboard::filled_rows(&mut runner), [A4]);
}

// マウスで開いた規定値の一覧の外で、ダイアログの「台紙サイズ」の文字を押すと、一覧が閉じ、フォーカスは規定値のボタンにある。一覧の行にフォーカスが残らない。
#[test]
fn press_beside_the_preset_list_closes_it_and_focuses_the_button() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch(dir.path());
    click_label(&mut runner, A4);
    assert_eq!(open_rows(&runner), 4);

    click_label(&mut runner, DIALOG_TITLE);
    settle(&mut runner);

    assert_eq!(open_rows(&runner), 0);
    assert_eq!(focused_role(&mut runner), Some(AccessibilityRole::ComboBox));
}
