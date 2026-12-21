use std::{
    fs,
    path::{Path, PathBuf},
};

use freya::prelude::AccessibilityRole;
use freya_testing::prelude::*;
use image::{Rgb, RgbImage};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, read_zine};
use tempfile::TempDir;

use super::drawing_menu::role_areas;
use super::exporting::{export, show_exporting};
use super::saving::{FakeDialog, press_save, show};
use super::selection::frame_areas;
use super::sheet_size_dialog::{mouse_at, press_down, send_in_one_batch};
use super::sheet_view::has_sheet_size;
use super::sheet_view::{
    area_of, cancelled_dialogs, drop_files, label_area, painted_color, plain_png, sheet_area,
    show_sheet_with_dialogs, start_new_sheet,
};
use super::text::{add_sample_text, items};
use super::typing::type_characters;
use super::waiting::{settle, wait_until};

const WINDOW: (f32, f32) = (1024., 768.);
const SHEET: (u32, u32) = (600, 400);
const SETTINGS: &str = "設定";
const TITLE: &str = "台紙の設定";
pub(super) const CLOSE: &str = "閉じる";
const SELECT: &str = "選択";
const REMOVE: &str = "外す";
const ACTUAL: &str = "等倍で置く";
pub(super) const FIT: &str = "フィット";
const SHEET_TO_IMAGE: &str = "台紙を画像に合わせる";
const CANCEL: &str = "キャンセル";
const FAILED: &str = "背景画像のファイルを読めませんでした。";
const WHITE: [u8; 3] = [255, 255, 255];
const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];

fn image_file(dir: &Path, name: &str, size: (u32, u32), color: [u8; 3]) -> PathBuf {
    let path = dir.join(name);
    RgbImage::from_pixel(size.0, size.1, Rgb(color))
        .save(&path)
        .unwrap();
    path
}

pub(super) fn click_label(runner: &mut TestingRunner, text: &str) {
    let (x, y) = label_area(runner, |label| label == text)
        .unwrap_or_else(|| panic!("missing label: {text}"))
        .center();
    runner.click_cursor((f64::from(x), f64::from(y)));
    settle(runner);
}

fn has_label(runner: &TestingRunner, text: &str) -> bool {
    label_area(runner, |label| label == text).is_some()
}

pub(super) fn is_disabled(runner: &TestingRunner, text: &str) -> bool {
    let (x, y) = label_area(runner, |label| label == text)
        .unwrap_or_else(|| panic!("missing label: {text}"))
        .center();
    !runner
        .find_many(|node, element| {
            let area = area_of(&node);
            let is_over = area.contains((x, y));
            (is_over && element.accessibility().builder.is_disabled()).then_some(())
        })
        .is_empty()
}

fn show_settings(dir: &TempDir, dialog: &FakeDialog) -> TestingRunner {
    let mut runner = show_sheet_with_dialogs(dir.path(), WINDOW, SHEET, 1., dialog.dialogs());
    click_label(&mut runner, SETTINGS);
    runner
}

fn choose_file(dir: &TempDir, size: (u32, u32), color: [u8; 3]) -> (FakeDialog, TestingRunner) {
    let file = image_file(dir.path(), "sample.png", size, color);
    let dialog = FakeDialog::choosing_background(file);
    let mut runner = show_settings(dir, &dialog);
    click_label(&mut runner, SELECT);
    (dialog, runner)
}

pub(super) fn place(
    dir: &TempDir,
    size: (u32, u32),
    color: [u8; 3],
    choice: &str,
) -> (FakeDialog, TestingRunner) {
    let (dialog, mut runner) = choose_file(dir, size, color);
    click_label(&mut runner, choice);
    (dialog, runner)
}

fn color_at(runner: &mut TestingRunner, dx: f32, dy: f32) -> [u8; 3] {
    let sheet = sheet_area(runner);
    painted_color(runner, (sheet.left + dx, sheet.top + dy))
}

fn painted_closed(runner: &mut TestingRunner, dx: f32, dy: f32) -> [u8; 3] {
    click_label(runner, CLOSE);
    color_at(runner, dx, dy)
}

// 台紙の設定のダイアログに、背景画像の欄がある。「選択」と「外す」のボタンがあり、背景画像がないので「外す」は押せない。
#[test]
fn dialog_has_the_background_image_row_with_the_remove_button_disabled() {
    let dir = TempDir::new().unwrap();

    let runner = show_settings(&dir, &FakeDialog::default());

    assert!(has_label(&runner, TITLE));
    assert!(has_label(&runner, "背景画像"));
    assert!(has_label(&runner, SELECT));
    assert!(has_label(&runner, REMOVE));
    assert!(!is_disabled(&runner, SELECT));
    assert!(is_disabled(&runner, REMOVE));
}

// 「選択」を押すと、OSのファイルのダイアログで背景画像を尋ねる。
#[test]
fn select_asks_for_the_background_image_once() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show_settings(&dir, &dialog);

    click_label(&mut runner, SELECT);

    assert_eq!(dialog.background_asked(), 1);
}

// ファイルを選ぶと、3つの置き方と「キャンセル」が出る。
#[test]
fn chosen_file_shows_the_three_placements_and_cancel() {
    let dir = TempDir::new().unwrap();

    let (_, runner) = choose_file(&dir, (100, 50), RED);

    for text in [ACTUAL, FIT, SHEET_TO_IMAGE, CANCEL, "sample.png"] {
        assert!(has_label(&runner, text), "{text}");
    }
}

// ファイルを選んだだけでは、台紙は変わらない。「外す」は押せないままで、ダイアログの横に見える台紙に、画像の色は付かない。
#[test]
fn choosing_a_file_alone_puts_no_image_on_the_sheet() {
    let dir = TempDir::new().unwrap();

    let (_, mut runner) = choose_file(&dir, (100, 50), RED);

    assert!(is_disabled(&runner, REMOVE));
    let [red, green, blue] = color_at(&mut runner, 20., 200.);
    assert!(red == green && green == blue, "({red}, {green}, {blue})");
}

fn assert_background_is_not_drawn(runner: &mut TestingRunner, text: &str) {
    let label = label_area(runner, |label| label == text).unwrap();
    let button = role_areas(runner, AccessibilityRole::Button)
        .into_iter()
        .find(|button| button.contains(label.center()))
        .unwrap_or_else(|| panic!("missing the button: {text}"));

    let inside = painted_color(runner, (label.left - 4., label.center().1));
    let outside = painted_color(runner, (button.left - 4., button.center().1));

    assert!(button.left < label.left - 4., "{button:?} {label:?}");
    assert_eq!(inside, outside);
}

// 「キャンセル」の背景は塗られず、ダイアログの背景が見える。ボタンの中の色は、ボタンのすぐ外のダイアログの色と同じである。
#[test]
fn cancel_background_is_not_drawn() {
    let dir = TempDir::new().unwrap();
    let (_, mut runner) = choose_file(&dir, (100, 50), RED);

    assert_background_is_not_drawn(&mut runner, CANCEL);
}

// 台紙の設定のダイアログの「閉じる」の背景は塗られず、ダイアログの背景が見える。ボタンの中の色は、ボタンのすぐ外のダイアログの色と同じである。
#[test]
fn close_background_is_not_drawn() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir, &FakeDialog::choosing_background(PathBuf::new()));

    assert_background_is_not_drawn(&mut runner, CLOSE);
}

// ファイルのダイアログが取り消されると、置き方のダイアログは出ない。
#[test]
fn cancelled_file_dialog_shows_no_placements() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir, &FakeDialog::default());

    click_label(&mut runner, SELECT);

    assert!(!has_label(&runner, ACTUAL));
    assert!(has_label(&runner, TITLE));
}

// 等倍を選ぶと、置き方のダイアログが閉じ、画像が台紙の中央に等倍で描かれる。外側は背景色のままである。
#[test]
fn actual_draws_the_image_in_the_center_at_its_size() {
    let dir = TempDir::new().unwrap();
    let (_, mut runner) = place(&dir, (100, 50), RED, ACTUAL);

    assert!(!has_label(&runner, ACTUAL));
    assert!(has_label(&runner, TITLE));
    assert_eq!(painted_closed(&mut runner, 300., 200.), RED);
    assert_eq!(color_at(&mut runner, 252., 180.), RED);
    assert_eq!(color_at(&mut runner, 240., 200.), WHITE);
    assert_eq!(color_at(&mut runner, 300., 100.), WHITE);
}

// フィットを選ぶと、画像は縦横の比を保ったまま、全体が台紙に収まる大きさで描かれる。
#[test]
fn fit_draws_the_whole_image_inside_the_sheet() {
    let dir = TempDir::new().unwrap();
    let (_, mut runner) = place(&dir, (100, 50), RED, FIT);

    assert_eq!(painted_closed(&mut runner, 300., 200.), RED);
    assert_eq!(color_at(&mut runner, 5., 60.), RED);
    assert_eq!(color_at(&mut runner, 595., 340.), RED);
    assert_eq!(color_at(&mut runner, 300., 20.), WHITE);
    assert_eq!(color_at(&mut runner, 300., 380.), WHITE);
}

// 台紙サイズを画像に合わせると、台紙のサイズが画像のピクセルの大きさになる。画像は台紙いっぱいに描かれる。
#[test]
fn sheet_to_image_resizes_the_sheet_and_fills_it() {
    let dir = TempDir::new().unwrap();
    let (_, mut runner) = place(&dir, (100, 50), RED, SHEET_TO_IMAGE);

    assert!(has_sheet_size(&runner, 100, 50));
    assert_eq!(painted_closed(&mut runner, 2., 2.), RED);
    assert_eq!(color_at(&mut runner, 98., 48.), RED);
}

// 置き方のダイアログの「キャンセル」を押すと、ダイアログが閉じ、背景はそのままである。
#[test]
fn cancel_keeps_the_background_as_it_was() {
    let dir = TempDir::new().unwrap();
    let (_, mut runner) = choose_file(&dir, (100, 50), RED);

    click_label(&mut runner, CANCEL);

    assert!(!has_label(&runner, ACTUAL));
    assert!(has_label(&runner, TITLE));
    assert!(is_disabled(&runner, REMOVE));
    assert_eq!(painted_closed(&mut runner, 300., 200.), WHITE);
}

// 背景画像があると「外す」が押せる。押すと、背景画像がなくなり、「外す」は押せなくなる。
#[test]
fn remove_takes_the_image_off() {
    let dir = TempDir::new().unwrap();
    let (_, mut runner) = place(&dir, (100, 50), RED, FIT);
    assert!(!is_disabled(&runner, REMOVE));

    click_label(&mut runner, REMOVE);

    assert!(is_disabled(&runner, REMOVE));
    assert_eq!(painted_closed(&mut runner, 300., 200.), WHITE);
}

// 読めないファイルを選ぶと、理由が表示され、置き方のダイアログは出ない。前の背景画像は残る。
#[test]
fn unreadable_file_shows_a_message_and_keeps_the_image() {
    let dir = TempDir::new().unwrap();
    let (dialog, mut runner) = place(&dir, (100, 50), RED, FIT);
    let broken = dir.path().join("broken.png");
    fs::write(&broken, b"not an image").unwrap();
    dialog.background(Some(broken));

    click_label(&mut runner, SELECT);

    assert!(has_label(&runner, FAILED));
    assert!(!has_label(&runner, ACTUAL));
    assert_eq!(painted_closed(&mut runner, 300., 200.), RED);
}

// 失敗の理由は、次に「選択」を押すと消える。
#[test]
fn next_select_clears_the_message() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::choosing_background(dir.path().join("missing.png"));
    let mut runner = show_settings(&dir, &dialog);
    click_label(&mut runner, SELECT);
    assert!(has_label(&runner, FAILED));
    dialog.background(None);

    click_label(&mut runner, SELECT);

    assert!(!has_label(&runner, FAILED));
}

// 背景画像は、オブジェクトパネルの項目にならず、選択の枠も出ない。画像を押しても選択されない。
#[test]
fn background_image_is_not_an_object() {
    let dir = TempDir::new().unwrap();
    let (_, mut runner) = place(&dir, (100, 50), RED, FIT);
    click_label(&mut runner, CLOSE);
    let (x, y) = sheet_area(&runner).center();

    runner.click_cursor((f64::from(x), f64::from(y)));
    runner.sync_and_update();

    assert_eq!(items(&runner).len(), 0);
    assert_eq!(frame_areas(&runner).len(), 0);
}

// 背景画像は、画像のオブジェクトの下に描かれる。
#[test]
fn objects_are_drawn_over_the_background_image() {
    let dir = TempDir::new().unwrap();
    let (_, mut runner) = place(&dir, (100, 50), RED, FIT);
    click_label(&mut runner, CLOSE);
    let sheet = sheet_area(&runner);
    let object = plain_png(dir.path(), "object.png", 20, GREEN);

    drop_files(&mut runner, &[object], sheet.center());

    assert_eq!(color_at(&mut runner, 300., 200.), GREEN);
    assert_eq!(color_at(&mut runner, 300., 100.), RED);
}

// 「選択」を、描き直す前に2回まとめて押しても、止まらず、ファイルのダイアログは1回だけ出る。
#[test]
fn pressing_select_twice_before_a_redraw_asks_once() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show_settings(&dir, &dialog);
    press_down(&mut runner, SELECT);
    let up = (0..2)
        .map(|_| mouse_at(&runner, MouseEventName::MouseUp, SELECT))
        .collect();

    send_in_one_batch(&mut runner, up);

    assert_eq!(dialog.background_asked(), 1);
}

// 置き方のダイアログが出ている間に、「選択」の位置を押しても、止まらず、ファイルのダイアログは開き直されない。
#[test]
fn pressing_select_while_the_placements_are_shown_does_not_panic() {
    let dir = TempDir::new().unwrap();
    let (dialog, mut runner) = choose_file(&dir, (100, 50), RED);

    click_label(&mut runner, SELECT);

    assert_eq!(dialog.background_asked(), 1);
}

// 「外す」を、描き直す前に2回まとめて押しても、止まらず、背景画像が外れる。
#[test]
fn pressing_remove_twice_before_a_redraw_does_not_panic() {
    let dir = TempDir::new().unwrap();
    let (_, mut runner) = place(&dir, (100, 50), RED, FIT);
    press_down(&mut runner, REMOVE);
    let up = (0..2)
        .map(|_| mouse_at(&runner, MouseEventName::MouseUp, REMOVE))
        .collect();

    send_in_one_batch(&mut runner, up);

    assert!(is_disabled(&runner, REMOVE));
}

// 置き方を、描き直す前に2回まとめて押しても、止まらず、画像は1回だけ置かれる。
#[test]
fn pressing_a_placement_twice_before_a_redraw_does_not_panic() {
    let dir = TempDir::new().unwrap();
    for choice in [ACTUAL, FIT, SHEET_TO_IMAGE, CANCEL] {
        let (_, mut runner) = choose_file(&dir, (100, 50), RED);
        press_down(&mut runner, choice);
        let up = (0..2)
            .map(|_| mouse_at(&runner, MouseEventName::MouseUp, choice))
            .collect();

        send_in_one_batch(&mut runner, up);

        assert!(!has_label(&runner, ACTUAL), "{choice}");
    }
}

// 画像が大きすぎて、台紙のサイズを画像に合わせられないとき、そのボタンは押せない。ほかの置き方は選べる。
#[test]
fn sheet_to_image_is_disabled_for_an_image_larger_than_a_sheet() {
    let dir = TempDir::new().unwrap();
    let (_, mut runner) = choose_file(&dir, (16385, 1), RED);

    assert!(is_disabled(&runner, SHEET_TO_IMAGE));
    assert!(!is_disabled(&runner, FIT));
    click_label(&mut runner, SHEET_TO_IMAGE);
    assert!(has_label(&runner, ACTUAL));
    click_label(&mut runner, FIT);
    assert!(!has_label(&runner, ACTUAL));
}

// 台紙が縮小して表示されているときも、背景画像は、台紙の中の位置と大きさの割合のまま描かれる。
#[test]
fn background_image_keeps_its_share_of_a_shrunk_sheet() {
    let dir = TempDir::new().unwrap();
    let file = image_file(dir.path(), "sample.png", (1000, 500), RED);
    let dialog = FakeDialog::choosing_background(file);
    let mut runner =
        show_sheet_with_dialogs(dir.path(), WINDOW, (2000, 1000), 1., dialog.dialogs());
    click_label(&mut runner, SETTINGS);
    click_label(&mut runner, SELECT);
    click_label(&mut runner, ACTUAL);
    click_label(&mut runner, CLOSE);
    let sheet = sheet_area(&runner);
    assert!(sheet.width < 1500.);

    let at = |runner: &mut TestingRunner, x: f32, y: f32| {
        color_at(runner, sheet.width * x, sheet.height * y)
    };

    assert_eq!(at(&mut runner, 0.5, 0.5), RED);
    assert_eq!(at(&mut runner, 0.28, 0.5), RED);
    assert_eq!(at(&mut runner, 0.72, 0.5), RED);
    assert_eq!(at(&mut runner, 0.5, 0.28), RED);
    assert_eq!(at(&mut runner, 0.5, 0.72), RED);
    assert_eq!(at(&mut runner, 0.22, 0.5), WHITE);
    assert_eq!(at(&mut runner, 0.78, 0.5), WHITE);
    assert_eq!(at(&mut runner, 0.5, 0.22), WHITE);
    assert_eq!(at(&mut runner, 0.5, 0.78), WHITE);
}

// ファイルのダイアログの答えを待つ間は、「閉じる」は押せず、押しても設定のダイアログは閉じない。答えが届くと、置き方のダイアログが出て、「閉じる」が押せる。
#[test]
fn close_is_disabled_while_the_file_dialog_is_open() {
    let dir = TempDir::new().unwrap();
    let file = image_file(dir.path(), "sample.png", (100, 50), RED);
    let dialog = FakeDialog::choosing_background(file);
    dialog.hold_background(true);
    let mut runner = show_settings(&dir, &dialog);
    assert!(!is_disabled(&runner, CLOSE));
    click_label(&mut runner, SELECT);

    assert!(is_disabled(&runner, CLOSE));
    click_label(&mut runner, CLOSE);
    assert!(has_label(&runner, TITLE));
    dialog.hold_background(false);
    wait_until(&mut runner, "the picture chosen", |runner| {
        has_label(runner, ACTUAL)
    });
    assert!(has_label(&runner, ACTUAL));
    click_label(&mut runner, FIT);
    assert!(!is_disabled(&runner, CLOSE));
    assert_eq!(painted_closed(&mut runner, 300., 200.), RED);
}

// 置き方のダイアログが出ている間に打った文字は、選択されているテキストオブジェクトには入らない。
#[test]
fn typing_under_the_placement_dialog_does_not_reach_the_selected_text_object() {
    let dir = TempDir::new().unwrap();
    let file = image_file(dir.path(), "sample.png", (100, 50), RED);
    let dialog = FakeDialog::choosing_background(file);
    let mut runner = show_sheet_with_dialogs(dir.path(), WINDOW, SHEET, 1., dialog.dialogs());
    add_sample_text(&mut runner);
    let text = items(&runner)[0].name.clone();
    click_label(&mut runner, SETTINGS);
    click_label(&mut runner, SELECT);
    assert!(has_label(&runner, ACTUAL));

    type_characters(&mut runner, "x");

    assert_eq!(items(&runner)[0].name, text);
}

// 台紙のサイズを変えると、背景画像は、覚えている置き方で置き直される。
#[test]
fn resizing_the_sheet_places_the_image_again() {
    let dir = TempDir::new().unwrap();
    let (_, mut runner) = place(&dir, (100, 50), RED, FIT);

    click_label(&mut runner, "ユーザー指定値");
    click_label(&mut runner, "1:1 - 1000x1000");

    assert_eq!(painted_closed(&mut runner, 300., 200.), RED);
    assert_eq!(color_at(&mut runner, 20., 450.), RED);
    assert_eq!(color_at(&mut runner, 500., 100.), WHITE);
}

// 背景画像は、書き出したPNGに、背景色の上、オブジェクトの下で描かれる。
#[test]
fn exported_png_has_the_background_image_under_the_objects() {
    let dir = TempDir::new().unwrap();
    let background = image_file(dir.path(), "background.png", (100, 50), RED);
    let dialog = FakeDialog::exporting(dir.path().join("sample.png"));
    dialog.background(Some(background));
    let mut runner = show_sheet_with_dialogs(dir.path(), WINDOW, (60, 40), 1., dialog.dialogs());
    click_label(&mut runner, SETTINGS);
    click_label(&mut runner, SELECT);
    click_label(&mut runner, FIT);
    click_label(&mut runner, CLOSE);
    let object = plain_png(dir.path(), "object.png", 10, GREEN);
    drop_files(&mut runner, &[object], (500., 5.));

    let picture = export(&mut runner, &dir);

    assert_eq!(picture.get_pixel(30, 20).0[..3], GREEN);
    assert_eq!(picture.get_pixel(30, 5).0[..3], RED);
    assert_eq!(picture.get_pixel(2, 2).0[..3], WHITE);
}

// 背景画像がない台紙を書き出したPNGは、背景色だけである。
#[test]
fn exported_png_without_a_background_image_is_only_the_color() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_exporting(&dir, (60, 40), 1.);

    let picture = export(&mut runner, &dir);

    assert!(picture.pixels().all(|pixel| pixel.0[..3] == WHITE));
}

// 保存したファイルに、背景画像が入る。
#[test]
fn saved_file_has_the_background_image() {
    let dir = TempDir::new().unwrap();
    let file = image_file(dir.path(), "sample.png", (100, 50), RED);
    let target = dir.path().join("out.zine");
    let dialog = FakeDialog::answering(target.clone());
    dialog.background(Some(file));
    let mut runner = show(&dir, &dialog);
    click_label(&mut runner, SETTINGS);
    click_label(&mut runner, SELECT);
    click_label(&mut runner, FIT);
    click_label(&mut runner, CLOSE);

    press_save(&mut runner);

    let sheet = read_zine(&fs::read(target).unwrap(), MAX_SAVE_FILE_SIZE).unwrap();
    assert_eq!(sheet.background_image().unwrap().file_name(), "sample.png");
}

// 新しい台紙には、前の台紙の背景画像は引き継がれない。
#[test]
fn next_new_sheet_has_no_background_image() {
    let dir = TempDir::new().unwrap();
    let (_, runner) = place(&dir, (100, 50), RED, FIT);
    drop(runner);

    let mut next = start_new_sheet(dir.path(), WINDOW, 1., cancelled_dialogs());
    click_label(&mut next, "作成");

    assert_eq!(color_at(&mut next, 300., 200.), WHITE);
}
