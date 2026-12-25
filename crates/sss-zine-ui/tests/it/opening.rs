use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

use freya_testing::prelude::*;
use tempfile::TempDir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::font_size::file_with_objects;
use super::leaving::{has_question, press_discard};
use super::saving::{FakeDialog, press_save, says_that_the_save_failed, show};
use super::selection::{click_item, frame_areas};
use super::sheet_view::has_sheet_size;
use super::sheet_view::{
    Area, NEW_SHEET, drop_files, image_areas, label_area, plain_png, sheet_area,
    show_sheet_with_dialogs, start_opening, start_with_dialogs, toolbar_area, wait_for_color,
};
use super::text::{add_sample_text, click, items, press_add_text, text_areas};
use super::waiting::{settle, wait_until};

const OPEN: &str = "開く";
const OPEN_SAVED: &str = "保存したファイルを開く";
const SAVE: &str = "保存";
const CREATE: &str = "作成";
const CANCEL: &str = "キャンセル";
const DIALOG_TITLE: &str = "台紙サイズ";
const OPEN_FAILED: &str = "ファイルを開けませんでした。";
const NEWER_VERSION: &str =
    "新しい版のsss-zineで保存されたファイルです。sss-zineを新しくしてください。";
const BLUE: [u8; 3] = [0, 0, 255];
const RED: [u8; 3] = [255, 0, 0];
const WINDOW: (f32, f32) = (1024., 768.);
const DIALOG_WIDTH: f32 = 360.;

fn has_label(runner: &TestingRunner, text: &str) -> bool {
    label_area(runner, |label| label == text).is_some()
}

fn area(runner: &TestingRunner, text: &str) -> Area {
    label_area(runner, |label| label == text).unwrap_or_else(|| panic!("missing label: {text}"))
}

fn press(runner: &mut TestingRunner, text: &str) {
    let button = area(runner, text);
    click(runner, button.center());
    runner.sync_and_update();
    runner.sync_and_update();
}

pub(super) fn press_open(runner: &mut TestingRunner) {
    press(runner, OPEN);
    press_discard(runner);
}

pub(super) fn saved_file(dir: &Path) -> PathBuf {
    let settings = TempDir::new().unwrap();
    let path = dir.join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let mut runner =
        show_sheet_with_dialogs(settings.path(), WINDOW, (300, 200), 1., dialog.dialogs());
    let image = plain_png(dir, "blue.png", 100, BLUE);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[image], center);
    press_save(&mut runner);
    assert!(path.exists());
    path
}

fn newer_file(dir: &Path) -> PathBuf {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(br#"{"version": 2}"#).unwrap();
    let path = dir.join("newer.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn file_with_a_drawing(dir: &Path) -> PathBuf {
    let manifest = r#"{
        "version": 1,
        "sheet": { "width": 300, "height": 200 },
        "objects": [{
            "type": "drawing",
            "x": 10, "y": 20, "width": 40, "height": 30,
            "plugin": "shapes/star.wasm",
            "plugin_version": 1,
            "arguments": [{ "name": "seed", "type": "seed", "value": 7 }],
            "file": "drawings/1.svg"
        }]
    }"#;
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="30"></svg>"#;
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    zip.start_file("drawings/1.svg", options).unwrap();
    zip.write_all(svg.as_bytes()).unwrap();
    let path = dir.join("drawing.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn launch(settings_dir: &Path, dialog: &FakeDialog) -> TestingRunner {
    let mut runner = start_with_dialogs(settings_dir, WINDOW, 1., dialog.dialogs());
    runner.sync_and_update();
    runner
}

fn item_names(runner: &TestingRunner) -> Vec<String> {
    items(runner).into_iter().map(|item| item.name).collect()
}

fn assert_shows_the_saved_sheet(runner: &mut TestingRunner) {
    assert!(has_sheet_size(runner, 300, 200));
    assert_eq!(item_names(runner), ["blue.png"]);
    assert_eq!(image_areas(runner).len(), 1);
    assert_eq!(text_areas(runner).len(), 0);
    assert_eq!(frame_areas(runner).len(), 0);
    let sheet = sheet_area(runner);
    assert_eq!((sheet.width, sheet.height), (300., 200.));
    wait_for_color(runner, sheet.center(), BLUE);
}

fn assert_is_inside_the_dialog(message: Area, below: Area) {
    let left = (WINDOW.0 - DIALOG_WIDTH) / 2.;
    assert!(message.left >= left, "{message:?}");
    assert!(message.right() <= left + DIALOG_WIDTH, "{message:?}");
    assert!(message.top >= below.bottom(), "{message:?} {below:?}");
}

// 起動のときに渡したファイルが開けると、起動のダイアログも、開けなかった知らせも出さずに、その台紙を表示する。
#[test]
fn file_given_at_start_up_is_shown_without_the_start_up_dialog_or_a_failure() {
    let dir = TempDir::new().unwrap();
    let file = saved_file(dir.path());
    let settings = TempDir::new().unwrap();

    let mut runner = start_opening(settings.path(), WINDOW, file);

    assert_shows_the_saved_sheet(&mut runner);
    assert!(!has_label(&runner, OPEN_SAVED));
    assert!(!has_label(&runner, OPEN_FAILED));
}

// 起動のときに開けないファイルを渡すと、起動のダイアログに、開けなかった知らせが出る。
#[test]
fn file_given_at_start_up_that_cannot_be_opened_shows_the_failure_in_the_start_up_dialog() {
    let dir = TempDir::new().unwrap();

    let runner = start_opening(dir.path(), WINDOW, dir.path().join("missing.zine"));

    assert!(has_label(&runner, NEW_SHEET));
    assert_is_inside_the_dialog(area(&runner, OPEN_FAILED), area(&runner, OPEN_SAVED));
}

// 起動のときに渡したファイルの名前に空白と日本語があっても、その台紙を表示する。
#[test]
fn file_given_at_start_up_with_a_space_and_japanese_in_its_name_is_shown() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("サンプル ファイル.zine");
    fs::rename(saved_file(dir.path()), &file).unwrap();
    let settings = TempDir::new().unwrap();

    let mut runner = start_opening(settings.path(), WINDOW, file);

    assert_shows_the_saved_sheet(&mut runner);
}

// テキストオブジェクトを選択していて、開けなかった知らせも出ているときも、ツールバーの高さは、知らせがないときと同じである。右の端の「書き出す」のボタンは、ツールバーの右の端の内側にある。
#[test]
fn toolbar_keeps_its_height_with_the_open_failure_while_a_text_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(dir.path().join("missing.zine"));
    let mut runner =
        show_sheet_with_dialogs(dir.path(), (1200., 768.), (600, 400), 1., dialog.dialogs());
    add_sample_text(&mut runner);
    let height = toolbar_area(&runner).height;

    press_open(&mut runner);

    let toolbar = toolbar_area(&runner);
    let button = area(&runner, "書き出す");
    assert!(has_label(&runner, OPEN_FAILED));
    assert_eq!(toolbar.height.round(), height.round(), "{toolbar:?}");
    assert!(button.right() <= toolbar.right(), "{button:?} {toolbar:?}");
}

// ツールバーの「保存」のボタンの左に、「開く」のボタンがある。ボタンは、台紙より上にある。
#[test]
fn open_button_is_left_of_the_save_button_in_the_toolbar() {
    let dir = TempDir::new().unwrap();
    let runner = show(&dir, &FakeDialog::default());

    let save = area(&runner, SAVE);
    let open = area(&runner, OPEN);
    let sheet = sheet_area(&runner);

    assert!(open.right() <= save.left, "{open:?} {save:?}");
    assert!(open.bottom() <= sheet.top, "{open:?} {sheet:?}");
}

// ツールバーの「開く」を押すと、開くファイルを尋ねるダイアログが出る。押す前は、出ない。押すたびに出る。保存する場所を尋ねるダイアログは、出ない。
#[test]
fn pressing_open_in_the_toolbar_shows_the_open_dialog_every_time() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show(&dir, &dialog);
    assert_eq!(dialog.open_asked(), 0);

    press_open(&mut runner);
    assert_eq!(dialog.open_asked(), 1);

    press_open(&mut runner);
    assert_eq!(dialog.open_asked(), 2);
    assert_eq!(dialog.asked(), [""; 0]);
}

// ツールバーの「開く」を押してファイルを選ぶと、台紙が、ファイルの台紙に置き換わる。パネルのサイズ、パネルの項目、台紙の上の画像が、保存したときのものになる。前の台紙のテキストオブジェクトは、残らない。何も選択されていない。知らせは、表示されない。
#[test]
fn file_chosen_from_the_toolbar_replaces_the_sheet() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(saved_file(dir.path()));
    let mut runner = show(&dir, &dialog);
    add_sample_text(&mut runner);
    assert_eq!(item_names(&runner).len(), 1);

    press_open(&mut runner);

    assert_shows_the_saved_sheet(&mut runner);
    assert!(!has_sheet_size(&runner, 600, 400));
    assert!(!has_label(&runner, OPEN_FAILED));
    assert!(!has_label(&runner, NEWER_VERSION));
}

// 開いた台紙の画像は、前の台紙の同じ位置にあった画像の代わりに描かれる。赤い画像のある台紙で、青い画像のファイルを開いて確かめる。
#[test]
fn image_of_the_opened_sheet_is_painted_in_place_of_the_image_that_was_there() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(saved_file(dir.path()));
    let mut runner = show_sheet_with_dialogs(dir.path(), WINDOW, (300, 200), 1., dialog.dialogs());
    let red = plain_png(dir.path(), "red.png", 100, RED);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[red], center);
    wait_for_color(&mut runner, center, RED);

    press_open(&mut runner);

    assert_eq!(item_names(&runner), ["blue.png"]);
    wait_for_color(&mut runner, center, BLUE);
}

// 開くダイアログを取り消すと、台紙は変わらず、知らせも表示されない。ダイアログは1回出て、画面は、その取り消しの答えを受け取っている。取り消しの後も、画面は動く。
#[test]
fn cancelled_open_dialog_changes_nothing_on_the_sheet_screen() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show(&dir, &dialog);
    add_sample_text(&mut runner);
    let before = item_names(&runner);

    press_open(&mut runner);

    assert_eq!(dialog.open_asked(), 1);
    assert_eq!(dialog.answers_taken(), 1);
    assert!(has_sheet_size(&runner, 600, 400));
    assert_eq!(item_names(&runner), before);
    assert_eq!(frame_areas(&runner).len(), 1);
    assert!(!has_label(&runner, OPEN_FAILED));
    assert!(!has_label(&runner, NEWER_VERSION));

    press_add_text(&mut runner);
    assert_eq!(item_names(&runner).len(), 2);
}

// 開けなかったときは、ツールバーのすぐ下に「ファイルを開けませんでした。」と表示される。ないファイルを選んで確かめる。押す前は、表示されない。表示は台紙より上にあり、ツールバーの高さも台紙の位置も変わらない。台紙は、そのまま残る。
#[test]
fn file_that_cannot_be_opened_is_told_below_the_toolbar() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(dir.path().join("missing.zine"));
    let mut runner = show(&dir, &dialog);
    add_sample_text(&mut runner);
    let before = item_names(&runner);
    let toolbar = toolbar_area(&runner);
    let sheet = sheet_area(&runner);
    assert!(!has_label(&runner, OPEN_FAILED));

    press_open(&mut runner);

    let message = area(&runner, OPEN_FAILED);
    assert!(message.top >= toolbar.bottom(), "{message:?} {toolbar:?}");
    assert!(message.bottom() <= sheet.top, "{message:?} {sheet:?}");
    assert_eq!(toolbar_area(&runner), toolbar);
    assert_eq!(sheet_area(&runner), sheet);
    assert!(!has_label(&runner, NEWER_VERSION));
    assert_eq!(item_names(&runner), before);
    assert_eq!(frame_areas(&runner).len(), 1);
}

// 新しい版で保存されたファイルを選ぶと、ツールバーに、新しい版のファイルであることと、sss-zineを新しくしてほしいことが表示される。「ファイルを開けませんでした。」とは表示されない。台紙は、そのまま残る。
#[test]
fn file_of_a_newer_version_is_told_in_the_toolbar() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(newer_file(dir.path()));
    let mut runner = show(&dir, &dialog);

    press_open(&mut runner);

    let message = area(&runner, NEWER_VERSION);
    let sheet = sheet_area(&runner);
    assert!(message.bottom() <= sheet.top, "{message:?} {sheet:?}");
    assert!(!has_label(&runner, OPEN_FAILED));
    assert!(has_sheet_size(&runner, 600, 400));
}

// 保存のファイルでないファイルを選んだときも、「ファイルを開けませんでした。」と表示される。PNGのファイルで確かめる。
#[test]
fn file_that_is_not_a_save_file_is_told_in_the_toolbar() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(plain_png(dir.path(), "sample.png", 10, RED));
    let mut runner = show(&dir, &dialog);

    press_open(&mut runner);

    assert!(has_label(&runner, OPEN_FAILED));
    assert!(has_sheet_size(&runner, 600, 400));
}

// 開けなかった知らせは、描き手の次の操作で消える。「テキストを追加」を押して確かめる。
#[test]
fn open_failure_message_goes_away_at_the_next_operation() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(dir.path().join("missing.zine"));
    let mut runner = show(&dir, &dialog);
    press_open(&mut runner);
    assert!(has_label(&runner, OPEN_FAILED));

    press_add_text(&mut runner);

    assert!(!has_label(&runner, OPEN_FAILED));
}

// 開けなかった後で、開けるファイルを選ぶと、知らせは消え、台紙が置き換わる。
#[test]
fn open_after_a_failed_open_clears_the_message_and_replaces_the_sheet() {
    let dir = TempDir::new().unwrap();
    let file = saved_file(dir.path());
    let dialog = FakeDialog::opening(dir.path().join("missing.zine"));
    let mut runner = show(&dir, &dialog);
    press_open(&mut runner);
    assert!(has_label(&runner, OPEN_FAILED));
    dialog.open(Some(file));

    press_open(&mut runner);

    assert!(!has_label(&runner, OPEN_FAILED));
    assert_shows_the_saved_sheet(&mut runner);
}

// 「保存できませんでした」の表示は、「開く」を押すと消える。開くダイアログを取り消しても、戻らない。
#[test]
fn save_failure_message_goes_away_when_open_is_pressed() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("missing").join("sample.zine"));
    let mut runner = show(&dir, &dialog);
    press_save(&mut runner);
    assert!(says_that_the_save_failed(&runner));

    press_open(&mut runner);

    assert!(!says_that_the_save_failed(&runner));
}

// 開いた後で台紙を変えて「保存」を押すと、ダイアログは出ず、開いたファイルに上書きで保存される。
#[test]
fn save_after_an_open_writes_over_the_opened_file() {
    let dir = TempDir::new().unwrap();
    let path = saved_file(dir.path());
    let before = fs::read(&path).unwrap();
    let dialog = FakeDialog::opening(path.clone());
    let mut runner = show(&dir, &dialog);
    press_open(&mut runner);
    press_add_text(&mut runner);

    press_save(&mut runner);

    assert_eq!(dialog.asked(), [""; 0]);
    assert_ne!(fs::read(&path).unwrap(), before);
}

// スタートアップダイアログの「保存したファイルを開く」を押してファイルを選ぶと、ダイアログが閉じ、ファイルの台紙が表示される。押す前は、開くダイアログは出ない。
#[test]
fn file_chosen_in_the_start_up_dialog_is_shown_as_the_sheet() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(saved_file(dir.path()));
    let settings = TempDir::new().unwrap();
    let mut runner = launch(settings.path(), &dialog);
    assert_eq!(dialog.open_asked(), 0);

    press(&mut runner, OPEN_SAVED);

    assert_eq!(dialog.open_asked(), 1);
    assert!(!has_label(&runner, OPEN_SAVED));
    assert!(!has_label(&runner, "sss-zine"));
    assert_shows_the_saved_sheet(&mut runner);
}

// スタートアップダイアログで開くダイアログを取り消すと、スタートアップダイアログは、そのまま残り、知らせは表示されない。その後で「新規作成」と「作成」を押すと、台紙が作られる。
#[test]
fn cancelled_open_dialog_keeps_the_start_up_dialog() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = launch(dir.path(), &dialog);

    press(&mut runner, OPEN_SAVED);

    assert_eq!(dialog.open_asked(), 1);
    assert_eq!(dialog.answers_taken(), 1);
    assert!(has_label(&runner, OPEN_SAVED));
    assert!(has_label(&runner, NEW_SHEET));
    assert!(!has_label(&runner, OPEN_FAILED));
    assert!(!has_label(&runner, NEWER_VERSION));

    press(&mut runner, NEW_SHEET);
    press(&mut runner, CREATE);
    assert!(has_sheet_size(&runner, 1192, 1684));
}

// スタートアップダイアログで開けなかったときは、ダイアログの中の「保存したファイルを開く」のボタンの下に「ファイルを開けませんでした。」と表示され、ダイアログは残る。
#[test]
fn file_that_cannot_be_opened_is_told_in_the_start_up_dialog() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(dir.path().join("missing.zine"));
    let mut runner = launch(dir.path(), &dialog);

    press(&mut runner, OPEN_SAVED);

    assert!(has_label(&runner, NEW_SHEET));
    assert_is_inside_the_dialog(area(&runner, OPEN_FAILED), area(&runner, OPEN_SAVED));
    assert!(!has_label(&runner, NEWER_VERSION));
}

// スタートアップダイアログで新しい版のファイルを選ぶと、ダイアログの中の「保存したファイルを開く」のボタンの下に、新しい版のファイルであることが表示され、ダイアログは残る。
#[test]
fn file_of_a_newer_version_is_told_in_the_start_up_dialog() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(newer_file(dir.path()));
    let mut runner = launch(dir.path(), &dialog);

    press(&mut runner, OPEN_SAVED);

    assert!(has_label(&runner, NEW_SHEET));
    assert_is_inside_the_dialog(area(&runner, NEWER_VERSION), area(&runner, OPEN_SAVED));
    assert!(!has_label(&runner, OPEN_FAILED));
}

// スタートアップダイアログの知らせは、「保存したファイルを開く」をもう一度押すと消える。開くダイアログを取り消しても、戻らない。
#[test]
fn message_in_the_start_up_dialog_goes_away_when_open_is_pressed_again() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(dir.path().join("missing.zine"));
    let mut runner = launch(dir.path(), &dialog);
    press(&mut runner, OPEN_SAVED);
    assert!(has_label(&runner, OPEN_FAILED));
    dialog.open(None);

    press(&mut runner, OPEN_SAVED);

    assert!(has_label(&runner, NEW_SHEET));
    assert!(!has_label(&runner, OPEN_FAILED));
}

// スタートアップダイアログで開けなかった後で「新規作成」を押すと、台紙サイズのダイアログに知らせは表示されない。「作成」を押した後のツールバーにも、表示されない。
#[test]
fn message_in_the_start_up_dialog_is_not_carried_to_the_new_sheet() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(dir.path().join("missing.zine"));
    let mut runner = launch(dir.path(), &dialog);
    press(&mut runner, OPEN_SAVED);
    assert!(has_label(&runner, OPEN_FAILED));

    press(&mut runner, NEW_SHEET);
    assert!(has_label(&runner, DIALOG_TITLE));
    assert!(!has_label(&runner, OPEN_FAILED));

    press(&mut runner, CREATE);
    assert!(has_sheet_size(&runner, 1192, 1684));
    assert!(!has_label(&runner, OPEN_FAILED));
}

// スタートアップダイアログで開けなかった後で「新規作成」と「キャンセル」を押すと、スタートアップダイアログに戻り、開けなかった知らせが、また表示される。この2つのボタンは、ダイアログを切り替えるだけだからである。
#[test]
fn message_of_a_failed_open_is_shown_again_after_new_sheet_is_cancelled() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(dir.path().join("missing.zine"));
    let mut runner = launch(dir.path(), &dialog);
    press(&mut runner, OPEN_SAVED);

    press(&mut runner, NEW_SHEET);
    press(&mut runner, CANCEL);

    assert!(has_label(&runner, NEW_SHEET));
    assert!(has_label(&runner, OPEN_FAILED));
}

// スタートアップダイアログで開けなかった後で、開けるファイルを選ぶと、ファイルの台紙が表示され、ツールバーに知らせは表示されない。
#[test]
fn open_after_a_failed_open_in_the_start_up_dialog_shows_the_sheet() {
    let dir = TempDir::new().unwrap();
    let file = saved_file(dir.path());
    let dialog = FakeDialog::opening(dir.path().join("missing.zine"));
    let settings = TempDir::new().unwrap();
    let mut runner = launch(settings.path(), &dialog);
    press(&mut runner, OPEN_SAVED);
    assert!(has_label(&runner, OPEN_FAILED));
    dialog.open(Some(file));

    press(&mut runner, OPEN_SAVED);

    assert!(!has_label(&runner, OPEN_FAILED));
    assert_shows_the_saved_sheet(&mut runner);
}

// 開いた後でドロップした画像は、開いた画像と一緒に表示される。開いた青い画像の上に、小さい赤い画像をドロップして確かめる。もう一度同じファイルを開くと、赤い画像はなくなり、青い画像だけが描かれる。
#[test]
fn image_dropped_after_an_open_is_painted_with_the_opened_image() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(saved_file(dir.path()));
    let mut runner = show(&dir, &dialog);
    press_open(&mut runner);
    let sheet = sheet_area(&runner);
    let center = sheet.center();
    let red = plain_png(dir.path(), "red.png", 20, RED);

    drop_files(&mut runner, &[red], center);

    assert_eq!(item_names(&runner), ["red.png", "blue.png"]);
    wait_for_color(&mut runner, center, RED);
    wait_for_color(&mut runner, (center.0 - 30., center.1), BLUE);

    press_open(&mut runner);

    assert_eq!(item_names(&runner), ["blue.png"]);
    wait_for_color(&mut runner, center, BLUE);
}

// 描画オブジェクトのあるファイルを開くと、パネルの項目に、描画オブジェクトのプラグインのファイルの名前が、拡張子`.wasm`を外して出る。ファイルに書かれたフォルダーの名前は付かない。その項目をクリックすると、描画オブジェクトが選択される。台紙は、ファイルのサイズで表示される。
#[test]
fn drawing_of_the_opened_file_is_listed_and_can_be_selected() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::opening(file_with_a_drawing(dir.path()));
    let mut runner = show(&dir, &dialog);

    press_open(&mut runner);
    click_item(&mut runner, 0);

    let [item] = &items(&runner)[..] else {
        panic!("one item");
    };
    assert_eq!(item.name, "star");
    assert!(item.is_selected);
    assert!(has_sheet_size(&runner, 300, 200));
}

fn file_with_a_text(dir: &Path, text: &str) -> PathBuf {
    file_with_objects(
        dir,
        &format!(
            r#"{{"type": "text", "x": 0, "y": 0, "width": 400, "height": 100, "font_size": 32, "text": "{text}"}}"#
        ),
    )
}

fn open_text(runner: &mut TestingRunner, first: char) {
    press(runner, OPEN);
    if has_question(runner) {
        press_discard(runner);
    }
    wait_until(runner, "the text of the opened sheet", |runner| {
        items(runner)
            .iter()
            .any(|item| item.name.starts_with(first))
    });
    settle(runner);
}

// 開いた台紙のテキストは、前の台紙の同じ位置に行数の違うテキストがあっても、自分の行数の高さになる。1行のテキストの台紙で、3行のテキストのファイルを開いて確かめる。
#[test]
fn text_of_the_opened_sheet_is_as_high_as_its_own_lines() {
    let dir = TempDir::new().unwrap();
    let (short_dir, long_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let short = file_with_a_text(short_dir.path(), "短");
    let long = file_with_a_text(long_dir.path(), r"長\n長\n長");
    let other = TempDir::new().unwrap();
    let expected = text_areas(&start_opening(other.path(), WINDOW, long.clone()))[0].height;
    let dialog = FakeDialog::opening(short);
    let mut runner = show_sheet_with_dialogs(dir.path(), WINDOW, (600, 400), 1., dialog.dialogs());
    open_text(&mut runner, '短');
    let one_line = text_areas(&runner)[0].height;
    dialog.open(Some(long));

    open_text(&mut runner, '長');

    let height = text_areas(&runner)[0].height;
    assert!(expected >= one_line * 2.5, "{expected} {one_line}");
    assert!((height - expected).abs() <= 1., "{height} {expected}");
}
