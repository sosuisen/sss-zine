use freya_testing::prelude::*;
use tempfile::TempDir;

use super::leaving::{Launched, launch, press_answer, press_new_sheet};
use super::saving::FakeDialog;
use super::sheet_settings::{click_label, show_settings};
use super::sheet_size_dialog::{
    color_code_field, fields, focus_width, mouse_at, press_down, send_in_one_batch,
};
use super::sheet_view::has_sheet_size;
use super::sheet_view::{
    cancelled_dialogs, label_area, plain_png, show_sheet, show_sheet_with_dialogs, start_new_sheet,
};
use super::text::{add_sample_text, items};
use super::typing::type_characters;
use super::waiting::settle;

const SETTINGS: &str = "設定";
const SETTINGS_TITLE: &str = "台紙の設定";
const CREATE: &str = "作成";
const DISCARD: &str = "保存しない";
const QUESTION: &str = "保存していない変更があります。保存しますか？";
const START_SIZE: (u32, u32) = (1192, 1684);
const CLOSE: &str = "閉じる";
const DIALOG_TITLE: &str = "台紙サイズ";
const NEW_SHEET: &str = "新規作成";

fn has_label(runner: &TestingRunner, text: &str) -> bool {
    label_area(runner, |label| label == text).is_some()
}

fn press_escape(runner: &mut TestingRunner) {
    runner.press_key(Key::Named(NamedKey::Escape));
    runner.sync_and_update();
}

fn show_size_dialog_at_start(dir: &TempDir) -> TestingRunner {
    start_new_sheet(dir.path(), (1024., 768.), 1., cancelled_dialogs())
}

// 起動のときの台紙サイズのダイアログでEscを押すと、ダイアログが閉じ、スタートアップダイアログに戻る。
#[test]
fn escape_in_the_size_dialog_at_start_goes_back_to_the_start_up_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_size_dialog_at_start(&dir);

    press_escape(&mut runner);

    assert!(!has_label(&runner, DIALOG_TITLE));
    assert!(has_label(&runner, NEW_SHEET));
}

pub(super) fn escape_down() -> PlatformEvent {
    PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::Escape),
        code: Code::Unidentified,
        modifiers: Modifiers::default(),
    }
}

// 台紙の設定のダイアログでEscを押すと、ダイアログが閉じる。
#[test]
fn escape_closes_the_settings_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);

    press_escape(&mut runner);

    assert!(!has_label(&runner, SETTINGS_TITLE));
}

// 台紙の設定のダイアログで、規定値の一覧を開いたままEscを押すと、一覧が閉じ、ダイアログも閉じる。
#[test]
fn escape_with_the_preset_list_open_closes_the_list_and_the_settings_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    click_label(&mut runner, "ユーザー指定値");
    assert!(has_label(&runner, "1:1 - 1000x1000"));

    press_escape(&mut runner);

    assert!(!has_label(&runner, "1:1 - 1000x1000"));
    assert!(!has_label(&runner, SETTINGS_TITLE));
}

// テキストオブジェクトを選んだまま台紙の設定のダイアログをEscで閉じると、選択は残り、次に打った文字がテキストオブジェクトに入る。
#[test]
fn selected_text_takes_the_typing_after_escape_closes_the_settings_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let text = items(&runner)[0].name.clone();
    let button = label_area(&runner, |label| label == SETTINGS).expect("missing the button");
    runner.click_cursor((f64::from(button.center().0), f64::from(button.center().1)));
    runner.sync_and_update();

    press_escape(&mut runner);
    settle(&mut runner);
    type_characters(&mut runner, "x");

    assert!(!has_label(&runner, SETTINGS_TITLE));
    let items = items(&runner);
    assert_eq!(items.len(), 1);
    assert!(items[0].is_selected);
    assert_eq!(items[0].name, format!("{text}x"));
}

// Escを2回、描き直す前にまとめて押しても、止まらずに台紙の設定のダイアログが閉じる。
#[test]
fn escape_twice_in_one_batch_closes_the_settings_dialog_without_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);

    send_in_one_batch(&mut runner, vec![escape_down(), escape_down()]);

    assert!(!has_label(&runner, SETTINGS_TITLE));
}

// Escと「閉じる」の押下が、描き直す前にまとめて届いても、止まらずに台紙の設定のダイアログが閉じる。
#[test]
fn escape_in_the_same_batch_as_close_closes_the_settings_dialog_without_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    press_down(&mut runner, CLOSE);
    let events = vec![
        escape_down(),
        mouse_at(&runner, MouseEventName::MouseUp, CLOSE),
    ];

    send_in_one_batch(&mut runner, events);

    assert!(!has_label(&runner, SETTINGS_TITLE));
}

fn click_at(runner: &mut TestingRunner, center: (f64, f64)) {
    runner.click_cursor(center);
    runner.sync_and_update();
}

fn size_dialog_over_the_sheet(dir: &TempDir) -> Launched {
    let mut launched = launch(dir, &FakeDialog::default());
    add_sample_text(&mut launched.runner);
    press_new_sheet(&mut launched.runner);
    press_answer(&mut launched.runner, DISCARD);
    assert!(has_label(&launched.runner, DIALOG_TITLE));
    launched
}

fn settings_width_center(runner: &TestingRunner) -> (f64, f64) {
    let mut fields = fields(runner);
    fields.swap_remove(fields.len() - 2).center
}

// 台紙の上の台紙サイズのダイアログでEscを押すと、ダイアログが閉じ、元の台紙がそのまま残る。
#[test]
fn escape_in_the_size_dialog_over_the_sheet_goes_back_to_the_old_sheet() {
    let dir = TempDir::new().unwrap();
    let mut launched = size_dialog_over_the_sheet(&dir);

    press_escape(&mut launched.runner);

    assert!(!has_label(&launched.runner, DIALOG_TITLE));
    assert_eq!(items(&launched.runner).len(), 1);
}

// 「新規...」から開いた台紙サイズのダイアログでEscを押すと、ダイアログが閉じ、元の台紙がそのまま残る。
#[test]
fn escape_in_the_size_dialog_from_the_new_item_goes_back_to_the_old_sheet() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());
    add_sample_text(&mut launched.runner);
    let file = label_area(&launched.runner, |label| label == "ファイル").expect("missing menu");
    click_at(
        &mut launched.runner,
        (f64::from(file.center().0), f64::from(file.center().1)),
    );
    let item = label_area(&launched.runner, |label| label == "新規...").expect("missing item");
    click_at(
        &mut launched.runner,
        (f64::from(item.center().0), f64::from(item.center().1)),
    );
    press_answer(&mut launched.runner, DISCARD);
    assert!(has_label(&launched.runner, DIALOG_TITLE));

    press_escape(&mut launched.runner);

    assert!(!has_label(&launched.runner, DIALOG_TITLE));
    assert_eq!(items(&launched.runner).len(), 1);
}

// 横の欄にフォーカスがあるときにEscを押すと、台紙サイズのダイアログは閉じない。
#[test]
fn escape_with_the_width_focused_keeps_the_size_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_size_dialog_at_start(&dir);
    focus_width(&mut runner);

    press_escape(&mut runner);

    assert!(has_label(&runner, DIALOG_TITLE));
}

// 色のコードの欄にフォーカスがあるときにEscを押すと、台紙サイズのダイアログは閉じない。
#[test]
fn escape_with_the_color_code_focused_keeps_the_size_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_size_dialog_at_start(&dir);
    let center = color_code_field(&runner).center;
    click_at(&mut runner, center);

    press_escape(&mut runner);

    assert!(has_label(&runner, DIALOG_TITLE));
}

// 横の欄からフォーカスを外すEscの後、もう一度Escを押すと、台紙サイズのダイアログが閉じる。
#[test]
fn second_escape_closes_the_size_dialog_after_the_field_lost_the_focus() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_size_dialog_at_start(&dir);
    focus_width(&mut runner);
    press_escape(&mut runner);

    press_escape(&mut runner);

    assert!(!has_label(&runner, DIALOG_TITLE));
    assert!(has_label(&runner, NEW_SHEET));
}

// 横の欄にフォーカスがあるときにEscを押すと、台紙の設定のダイアログは閉じない。
#[test]
fn escape_with_the_width_focused_keeps_the_settings_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    let center = settings_width_center(&runner);
    click_at(&mut runner, center);

    press_escape(&mut runner);

    assert!(has_label(&runner, SETTINGS_TITLE));
}

// 色のコードの欄にフォーカスがあるときにEscを押すと、台紙の設定のダイアログは閉じない。
#[test]
fn escape_with_the_color_code_focused_keeps_the_settings_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    let center = color_code_field(&runner).center;
    click_at(&mut runner, center);

    press_escape(&mut runner);

    assert!(has_label(&runner, SETTINGS_TITLE));
}

// 横の欄に打って最初のEscを押すと、欄がフォーカスを失い、打ったサイズが台紙に入る。ダイアログは開いたままである。次のEscで、ダイアログが閉じる。
#[test]
fn first_escape_applies_the_typed_size_and_second_escape_closes_the_settings_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    let center = settings_width_center(&runner);
    click_at(&mut runner, center);
    runner.write_text("0");
    runner.sync_and_update();

    press_escape(&mut runner);
    settle(&mut runner);

    assert!(has_label(&runner, SETTINGS_TITLE));
    assert!(has_sheet_size(&runner, 6000, 400));
    press_escape(&mut runner);
    assert!(!has_label(&runner, SETTINGS_TITLE));
    assert!(has_sheet_size(&runner, 6000, 400));
}

// フォーカスのある欄でEscを2回、描き直す前にまとめて押しても、止まらない。フォーカスを外すだけで、ダイアログは閉じない。
#[test]
fn escape_twice_in_one_batch_with_a_focused_field_does_not_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    let center = settings_width_center(&runner);
    click_at(&mut runner, center);

    send_in_one_batch(&mut runner, vec![escape_down(), escape_down()]);

    assert!(has_label(&runner, SETTINGS_TITLE));
}

// Escを2回、描き直す前にまとめて押しても、止まらずに台紙サイズのダイアログが閉じる。
#[test]
fn escape_twice_in_one_batch_closes_the_size_dialog_without_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_size_dialog_at_start(&dir);

    send_in_one_batch(&mut runner, vec![escape_down(), escape_down()]);

    assert!(!has_label(&runner, DIALOG_TITLE));
    assert!(has_label(&runner, NEW_SHEET));
}

// Escの後に「作成」の押下が、描き直す前にまとめて届いても、止まらない。台紙は作られず、スタートアップダイアログに戻る。
#[test]
fn create_press_after_escape_in_one_batch_is_dropped() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_size_dialog_at_start(&dir);
    press_down(&mut runner, CREATE);
    let events = vec![
        escape_down(),
        mouse_at(&runner, MouseEventName::MouseUp, CREATE),
    ];

    send_in_one_batch(&mut runner, events);

    assert!(has_label(&runner, NEW_SHEET));
    assert!(!has_sheet_size(&runner, START_SIZE.0, START_SIZE.1));
}

// 「作成」の押下の後にEscが、描き直す前にまとめて届いても、止まらない。台紙は作られる。
#[test]
fn escape_after_create_press_in_one_batch_keeps_the_new_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_size_dialog_at_start(&dir);
    press_down(&mut runner, CREATE);
    let events = vec![
        mouse_at(&runner, MouseEventName::MouseUp, CREATE),
        escape_down(),
    ];

    send_in_one_batch(&mut runner, events);

    assert!(!has_label(&runner, DIALOG_TITLE));
    assert!(has_sheet_size(&runner, START_SIZE.0, START_SIZE.1));
}

// 台紙サイズのダイアログの上に保存を確かめるダイアログが出ているときにEscを1回押すと、確かめるダイアログだけが閉じる。台紙サイズのダイアログは残る。
#[test]
fn escape_closes_only_the_question_over_the_size_dialog() {
    let dir = TempDir::new().unwrap();
    let mut launched = size_dialog_over_the_sheet(&dir);
    launched.exit.on_close();
    launched.runner.sync_and_update();
    assert!(has_label(&launched.runner, QUESTION));

    press_escape(&mut launched.runner);

    assert!(!has_label(&launched.runner, QUESTION));
    assert!(has_label(&launched.runner, DIALOG_TITLE));
}

// 確かめるダイアログを閉じたEscの次のEscで、台紙サイズのダイアログが閉じる。
#[test]
fn second_escape_closes_the_size_dialog_after_the_question() {
    let dir = TempDir::new().unwrap();
    let mut launched = size_dialog_over_the_sheet(&dir);
    launched.exit.on_close();
    launched.runner.sync_and_update();
    press_escape(&mut launched.runner);

    press_escape(&mut launched.runner);

    assert!(!has_label(&launched.runner, DIALOG_TITLE));
}

fn settings_asking_for_a_background_image(dir: &TempDir, is_held: bool) -> TestingRunner {
    let file = plain_png(dir.path(), "sample.png", 20, [255, 0, 0]);
    let dialog = FakeDialog::choosing_background(file);
    dialog.hold_background(is_held);
    let mut runner =
        show_sheet_with_dialogs(dir.path(), (1024., 768.), (600, 400), 1., dialog.dialogs());
    let settings = label_area(&runner, |label| label == SETTINGS).expect("missing the button");
    click_at(
        &mut runner,
        (
            f64::from(settings.center().0),
            f64::from(settings.center().1),
        ),
    );
    let select = label_area(&runner, |label| label == "選択").expect("missing the button");
    click_at(
        &mut runner,
        (f64::from(select.center().0), f64::from(select.center().1)),
    );
    runner
}

// 背景画像のファイルを尋ねている間にEscを押しても、台紙の設定のダイアログは閉じない。
#[test]
fn escape_while_the_background_image_is_asked_keeps_the_settings_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = settings_asking_for_a_background_image(&dir, true);

    press_escape(&mut runner);

    assert!(has_label(&runner, SETTINGS_TITLE));
}

// 背景画像の置き方を選ぶダイアログが出ている間にEscを押しても、台紙の設定のダイアログは閉じない。
#[test]
fn escape_while_the_placement_is_chosen_keeps_the_settings_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = settings_asking_for_a_background_image(&dir, false);
    runner.sync_and_update();
    assert!(has_label(&runner, "等倍で置く"));

    press_escape(&mut runner);

    assert!(has_label(&runner, SETTINGS_TITLE));
}

// 台紙の設定のダイアログの上に保存を確かめるダイアログが出ているときにEscを1回押すと、確かめるダイアログだけが閉じる。台紙の設定のダイアログは残る。
#[test]
fn escape_closes_only_the_question_over_the_settings_dialog() {
    let dir = TempDir::new().unwrap();
    let mut launched = launch(&dir, &FakeDialog::default());
    let settings = label_area(&launched.runner, |label| label == SETTINGS).expect("missing");
    click_at(
        &mut launched.runner,
        (
            f64::from(settings.center().0),
            f64::from(settings.center().1),
        ),
    );
    launched.exit.on_close();
    launched.runner.sync_and_update();
    assert!(has_label(&launched.runner, QUESTION));

    press_escape(&mut launched.runner);

    assert!(!has_label(&launched.runner, QUESTION));
    assert!(has_label(&launched.runner, SETTINGS_TITLE));
}
