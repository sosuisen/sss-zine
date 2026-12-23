use std::{cell::Cell, fs, path::Path, rc::Rc, time::Instant};

use freya::prelude::*;
use freya_testing::{TestingNode, prelude::*};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, read_zine};
use sss_zine_ui::{AppExit, Clock};
use tempfile::TempDir;

use super::background_image::is_disabled;
use super::language::{in_each_language, tr};
use super::leaving::press_discard;
use super::saving::{FakeDialog, press_save, show};
use super::sheet_size_dialog::{fields, mouse_at, press_down, send_in_one_batch};
use super::sheet_view::{
    Area, area_of, label_area, sheet_area, show_sheet_with_clock, show_sheet_with_exit,
};
use super::text::{add_sample_text, click, items, labelled_areas, text_areas};
use super::typing::type_characters;
use super::waiting::settle;

const FILE: &str = "ファイル";
const NEW: &str = "新規...";
const OPEN: &str = "開く...";
const SAVE: &str = "保存";
const SAVE_AS: &str = "別名で保存...";
const APP_SETTINGS: &str = "アプリの設定...";
const QUIT: &str = "終了";
const SAVE_SHORTCUT: &str = "Ctrl+S";
const ITEMS: [&str; 6] = [NEW, OPEN, SAVE, SAVE_AS, APP_SETTINGS, QUIT];
const SHEET_SIZE: &str = "台紙サイズ";
const CREATE: &str = "作成";
const CANCEL: &str = "キャンセル";

fn label_areas(runner: &TestingRunner, text: &str) -> Vec<Area> {
    runner.find_many(|node, element| {
        Label::try_downcast(element)
            .filter(|label| label.text == text)
            .map(|_| area_of(&node))
    })
}

pub(super) fn menu_item(runner: &TestingRunner, text: &str) -> Area {
    label_areas(runner, text)
        .into_iter()
        .max_by(|first, second| first.top.total_cmp(&second.top))
        .unwrap_or_else(|| panic!("missing the menu item: {text}"))
}

fn has_label(runner: &TestingRunner, text: &str) -> bool {
    label_area(runner, |label| label == text).is_some()
}

fn press_label(runner: &mut TestingRunner, text: &str) {
    let area = label_area(runner, |label| label == text)
        .unwrap_or_else(|| panic!("missing label: {text}"));
    click(runner, area.center());
}

fn press_item_discarding(runner: &mut TestingRunner, text: &str) {
    press_item(runner, text);
    press_discard(runner);
}

fn press_label_discarding(runner: &mut TestingRunner, text: &str) {
    press_label(runner, text);
    press_discard(runner);
}

fn open_menu(runner: &mut TestingRunner) {
    press_label(runner, FILE);
}

pub(super) fn press_item(runner: &mut TestingRunner, text: &str) {
    open_menu(runner);
    let item = menu_item(runner, text);
    click(runner, item.center());
}

pub(super) fn is_disabled_at(runner: &TestingRunner, (x, y): (f32, f32)) -> bool {
    !runner
        .find_many(|node, element| {
            let area = area_of(&node);
            let is_over = area.contains((x, y));
            (is_over && element.accessibility().builder.is_disabled()).then_some(())
        })
        .is_empty()
}

fn objects_in(path: &Path) -> usize {
    read_zine(&fs::read(path).unwrap(), MAX_SAVE_FILE_SIZE)
        .unwrap()
        .objects()
        .len()
}

fn saved_sheet(dir: &TempDir, dialog: &FakeDialog) -> TestingRunner {
    let mut runner = show(dir, dialog);
    add_sample_text(&mut runner);
    press_save(&mut runner);
    runner
}

// 「ファイル」のメニューを押すと、「新規...」「開く...」「保存」「別名で保存...」「アプリの設定...」「終了」が、この順に、上から並ぶ。
#[test]
fn file_menu_shows_its_items_from_the_top_in_order() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());

    open_menu(&mut runner);

    let tops = ITEMS.map(|item| menu_item(&runner, item).top);
    assert!(tops.is_sorted(), "{tops:?}");
    assert!(tops[0] < tops[5], "{tops:?}");
}

pub(super) fn row_of(runner: &TestingRunner, item: &str) -> TestingNode {
    let center = menu_item(runner, item).center();
    runner
        .find(|node, element| {
            let is_over = area_of(&node).contains(center);
            let is_item = element.accessibility().builder.role() == AccessibilityRole::MenuItem;
            (is_over && is_item).then_some(node)
        })
        .unwrap_or_else(|| panic!("missing the row of the menu item: {item}"))
}

fn labels_under(node: &TestingNode) -> Vec<(f32, String)> {
    let own = Label::try_downcast(node.element().as_ref())
        .map(|label| (area_of(node).left, label.text.to_string()));
    own.into_iter()
        .chain(node.children().iter().flat_map(labels_under))
        .collect()
}

pub(super) fn texts_in_the_row_of(runner: &TestingRunner, item: &str) -> Vec<String> {
    let mut texts = labels_under(&row_of(runner, item));
    texts.sort_by(|first, second| first.0.total_cmp(&second.0));
    texts.into_iter().map(|(_, text)| text).collect()
}

pub(super) fn accessible_name_of(runner: &TestingRunner, item: &str) -> Option<String> {
    row_of(runner, item).children().iter().find_map(|child| {
        let element = child.element();
        let mut builder = element.accessibility().builder.clone();
        element.finish_accessibility(&mut builder);
        builder.value().map(str::to_owned)
    })
}

// 「保存」が押せるとき、その右には、ショートカットの「Ctrl+S」が出る。
#[test]
fn save_item_shows_its_shortcut_on_its_right() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());

    open_menu(&mut runner);
    assert!(!is_disabled_at(&runner, menu_item(&runner, SAVE).center()));

    assert_eq!(texts_in_the_row_of(&runner, SAVE), [SAVE, SAVE_SHORTCUT]);
}

// 「保存」が押せないときも、その右に「Ctrl+S」が出る。
#[test]
fn disabled_save_item_shows_its_shortcut_on_its_right() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut runner = saved_sheet(&dir, &dialog);

    open_menu(&mut runner);
    assert!(is_disabled_at(&runner, menu_item(&runner, SAVE).center()));

    assert_eq!(texts_in_the_row_of(&runner, SAVE), [SAVE, SAVE_SHORTCUT]);
}

// 「保存」のほかの項目には、ショートカットがないので、項目の名前のほかに何も出ない。
#[test]
fn other_items_show_no_shortcut() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());

    open_menu(&mut runner);

    for item in [NEW, OPEN, SAVE_AS, QUIT] {
        assert_eq!(texts_in_the_row_of(&runner, item), [item]);
    }
}

// メニューは、ウィンドウの一番上の、ツールバーより上にある。
#[test]
fn file_menu_is_above_the_toolbar() {
    let dir = TempDir::new().unwrap();
    let runner = show(&dir, &FakeDialog::default());

    let file = label_area(&runner, |label| label == FILE).expect("missing the file menu");
    let save = label_area(&runner, |label| label == SAVE).expect("missing the save button");
    assert!(file.bottom() < save.top, "{file:?} {save:?}");
    assert!(file.top < 40., "{file:?}");
}

// 「ファイル」をもう一度押すと、メニューは閉じる。
#[test]
fn pressing_the_file_menu_again_closes_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    open_menu(&mut runner);

    open_menu(&mut runner);

    assert!(!has_label(&runner, SAVE_AS));
}

// Escキーを押すと、メニューは閉じる。
#[test]
fn escape_closes_the_file_menu() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    open_menu(&mut runner);

    runner.press_key(Key::Named(NamedKey::Escape));
    runner.sync_and_update();

    assert!(!has_label(&runner, SAVE_AS));
}

// メニューの外を押すと、メニューは閉じる。
#[test]
fn pressing_outside_the_file_menu_closes_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    open_menu(&mut runner);

    let sheet = sheet_area(&runner);
    click(&mut runner, sheet.center());

    assert!(!has_label(&runner, SAVE_AS));
}

// メニューの行の、「ファイル」より右の所を押しても、メニューは閉じる。
#[test]
fn pressing_the_bar_right_of_the_file_button_closes_the_menu() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    open_menu(&mut runner);

    let file = label_areas(&runner, FILE)[0];
    click(&mut runner, (file.right() + 300., file.center().1));

    assert!(!has_label(&runner, SAVE_AS));
}

// 項目を押すと、メニューは閉じる。
#[test]
fn pressing_an_item_closes_the_file_menu() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show(&dir, &dialog);

    press_item_discarding(&mut runner, OPEN);

    assert!(!has_label(&runner, SAVE_AS));
}

// 保存に成功した後は、メニューの「保存」は押せない。
#[test]
fn save_item_cannot_be_pressed_without_unsaved_changes() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut runner = saved_sheet(&dir, &dialog);

    open_menu(&mut runner);

    assert!(is_disabled_at(&runner, menu_item(&runner, SAVE).center()));
}

// 台紙を変えると、メニューの「保存」は、ダイアログを出さずに、開いているファイルに上書きする。
#[test]
fn save_item_writes_over_the_open_file() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let mut runner = saved_sheet(&dir, &dialog);
    add_sample_text(&mut runner);
    open_menu(&mut runner);
    assert!(!is_disabled_at(&runner, menu_item(&runner, SAVE).center()));

    let item = menu_item(&runner, SAVE);
    click(&mut runner, item.center());

    assert_eq!(dialog.asked().len(), 1);
    assert_eq!(objects_in(&path), 2);
    assert!(is_disabled(&runner, SAVE));
}

// 保存していない変更がなくても、「別名で保存...」は、開いているファイルの名前で保存先を尋ね、選ばれたファイルが、次に上書きするファイルになる。
#[test]
fn save_as_item_asks_where_to_save_and_the_file_becomes_the_open_file() {
    let dir = TempDir::new().unwrap();
    let first = dir.path().join("sample.zine");
    let other = dir.path().join("other.zine");
    let dialog = FakeDialog::answering(first.clone());
    let mut runner = saved_sheet(&dir, &dialog);
    dialog.answer(other.clone());

    press_item(&mut runner, SAVE_AS);
    add_sample_text(&mut runner);
    press_save(&mut runner);

    assert_eq!(dialog.asked(), ["無題.zine", "sample.zine"]);
    assert_eq!(objects_in(&first), 1);
    assert_eq!(objects_in(&other), 2);
}

// メニューの「開く...」は、開くファイルを尋ねる。
#[test]
fn open_item_asks_which_file_to_open() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show(&dir, &dialog);

    press_item_discarding(&mut runner, OPEN);

    assert_eq!(dialog.open_asked(), 1);
}

// 「新規...」は、台紙サイズのダイアログを、今の台紙の上に出す。「キャンセル」で、台紙は変わらずに残る。
#[test]
fn new_item_shows_the_sheet_size_dialog_and_cancel_keeps_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);

    press_item_discarding(&mut runner, NEW);
    assert!(has_label(&runner, SHEET_SIZE));
    assert_eq!(text_areas(&runner).len(), 1);
    press_label(&mut runner, CANCEL);

    assert!(!has_label(&runner, SHEET_SIZE));
    assert_eq!(text_areas(&runner).len(), 1);
}

// 「新規...」の「作成」で、台紙は新しい台紙に置き換わり、「保存」は前のファイルに上書きせず、保存先を尋ねる。
#[test]
fn created_new_sheet_replaces_the_sheet_and_asks_where_to_save() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let mut runner = saved_sheet(&dir, &dialog);

    press_item(&mut runner, NEW);
    press_label(&mut runner, CREATE);

    assert!(!has_label(&runner, SHEET_SIZE));
    assert!(text_areas(&runner).is_empty());
    assert!(!is_disabled(&runner, SAVE));
    press_save(&mut runner);
    assert_eq!(dialog.asked().len(), 2);
    assert_eq!(objects_in(&path), 0);
}

// ツールバーの「新規作成」は、メニューの「新規...」と同じく、台紙サイズのダイアログを出す。
#[test]
fn new_sheet_button_shows_the_sheet_size_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());

    press_label_discarding(&mut runner, "新規作成");

    assert!(has_label(&runner, SHEET_SIZE));
}

// ツールバーのボタンは、左から「新規作成」「開く」「保存」「書き出す」の順に並ぶ。
#[test]
fn toolbar_buttons_are_in_order_from_the_left() {
    let dir = TempDir::new().unwrap();
    let runner = show(&dir, &FakeDialog::default());

    let lefts = ["新規作成", "開く", SAVE, "書き出す"].map(|text| {
        label_area(&runner, |label| label == text)
            .unwrap_or_else(|| panic!("missing label: {text}"))
            .left
    });
    assert!(lefts.is_sorted(), "{lefts:?}");
    assert!(lefts[0] < lefts[3], "{lefts:?}");
}

// 「終了」を押すと、保存するかを確かめる。「保存しない」を押すと、アプリを終える。
#[test]
fn quit_item_ends_the_app() {
    let dir = TempDir::new().unwrap();
    let exits = Rc::new(Cell::new(0));
    let exit = AppExit::new({
        let exits = exits.clone();
        move || exits.set(exits.get() + 1)
    });
    let mut runner = show_sheet_with_exit(dir.path(), FakeDialog::default().dialogs(), exit);

    press_item_discarding(&mut runner, QUIT);

    assert_eq!(exits.get(), 1);
}

// 描き直す前に、メニューの項目が2つまとめて押されても、止まらず、1つ目だけが動く。1つ目でメニューが閉じるためである。
#[test]
fn second_item_pressed_in_the_same_batch_is_dropped() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut runner = saved_sheet(&dir, &dialog);
    open_menu(&mut runner);
    press_down(&mut runner, OPEN);

    let events = vec![
        mouse_at(&runner, MouseEventName::MouseUp, OPEN),
        mouse_at(&runner, MouseEventName::MouseDown, SAVE_AS),
        mouse_at(&runner, MouseEventName::MouseUp, SAVE_AS),
    ];
    send_in_one_batch(&mut runner, events);

    assert_eq!(dialog.open_asked(), 1);
    assert_eq!(dialog.asked().len(), 1);
}

// 「作成」が描き直す前に2回押されても、止まらず、新しい台紙は1回だけ作られる。
#[test]
fn create_pressed_twice_in_the_same_batch_replaces_the_sheet_once() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    press_item_discarding(&mut runner, NEW);
    press_down(&mut runner, CREATE);

    let events = vec![
        mouse_at(&runner, MouseEventName::MouseUp, CREATE),
        mouse_at(&runner, MouseEventName::MouseDown, CREATE),
        mouse_at(&runner, MouseEventName::MouseUp, CREATE),
    ];
    send_in_one_batch(&mut runner, events);

    assert!(!has_label(&runner, SHEET_SIZE));
    assert!(text_areas(&runner).is_empty());
}

fn press_first_delete(runner: &mut TestingRunner) {
    let button = labelled_areas(runner, "削除")[0];
    click(runner, button.center());
}

// 新しい台紙では、オブジェクトパネルの削除の間隔などの、画面の状態が初めに戻る。削除した直後に新しい台紙にしても、そのすぐ後の削除は無視されない。
#[test]
fn new_sheet_resets_the_state_of_the_screen() {
    let dir = TempDir::new().unwrap();
    let now = Instant::now();
    let mut runner = show_sheet_with_clock(dir.path(), Clock::new(move || now));
    add_sample_text(&mut runner);
    press_first_delete(&mut runner);
    assert!(text_areas(&runner).is_empty());

    press_item_discarding(&mut runner, NEW);
    press_label(&mut runner, CREATE);
    add_sample_text(&mut runner);
    press_first_delete(&mut runner);

    assert!(text_areas(&runner).is_empty());
}

fn selected_text_name(runner: &TestingRunner) -> String {
    items(runner)[0].name.clone()
}

fn click_width_field(runner: &mut TestingRunner) {
    let width = fields(runner)
        .into_iter()
        .find(|field| field.center.1 > 150.)
        .expect("missing the width field");
    runner.click_cursor(width.center);
    settle(runner);
}

// テキストオブジェクトを選んだまま「新規...」のダイアログの入力欄に数字を打っても、テキストオブジェクトの文字は変わらない。「キャンセル」の後も、変わらない。
#[test]
fn digits_typed_in_the_new_sheet_dialog_do_not_change_the_selected_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    let text = selected_text_name(&runner);
    press_item_discarding(&mut runner, NEW);
    click_width_field(&mut runner);

    type_characters(&mut runner, "9");

    assert_eq!(selected_text_name(&runner), text);
    press_label(&mut runner, CANCEL);
    assert_eq!(selected_text_name(&runner), text);
}

// テキストオブジェクトを選んだままメニューを開いて文字を打っても、テキストオブジェクトの文字は変わらない。
#[test]
fn keys_typed_while_the_file_menu_is_open_do_not_change_the_selected_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    let text = selected_text_name(&runner);
    open_menu(&mut runner);

    type_characters(&mut runner, "x");

    assert_eq!(selected_text_name(&runner), text);
}

// 「作成」の後、描き直す前にツールバーの「新規作成」が押されても、台紙サイズのダイアログは、また出ない。
#[test]
fn new_sheet_button_pressed_after_create_in_the_same_batch_is_dropped() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    press_item_discarding(&mut runner, NEW);
    press_down(&mut runner, CREATE);

    let events = vec![
        mouse_at(&runner, MouseEventName::MouseUp, CREATE),
        mouse_at(&runner, MouseEventName::MouseDown, "新規作成"),
        mouse_at(&runner, MouseEventName::MouseUp, "新規作成"),
    ];
    send_in_one_batch(&mut runner, events);

    assert!(!has_label(&runner, SHEET_SIZE));
}

// メニューの項目は、支援技術にメニューの項目として伝わる。押せない「保存」も、同じである。
#[test]
fn file_menu_items_have_the_menu_item_role() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut runner = saved_sheet(&dir, &dialog);

    open_menu(&mut runner);

    for item in ITEMS {
        let (x, y) = menu_item(&runner, item).center();
        let roles = runner.find_many(|node, element| {
            let area = area_of(&node);
            let is_over = area.contains((x, y));
            is_over.then(|| element.accessibility().builder.role())
        });
        assert!(roles.contains(&AccessibilityRole::MenuItem), "{item}");
    }
}

fn names_of_the_items(runner: &TestingRunner) -> Vec<Option<String>> {
    ITEMS
        .iter()
        .map(|item| accessible_name_of(runner, item))
        .collect()
}

fn items_named_by_their_text() -> Vec<Option<String>> {
    ITEMS.iter().map(|item| Some((*item).to_owned())).collect()
}

// メニューの項目は、支援技術に、項目の名前だけで伝わる。「保存」も、「Ctrl+S」を含まずに「保存」と伝わる。
#[test]
fn file_menu_items_are_named_by_their_text_alone() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());

    open_menu(&mut runner);

    assert_eq!(names_of_the_items(&runner), items_named_by_their_text());
}

// 押せない「保存」も、支援技術に「保存」と伝わる。
#[test]
fn disabled_save_item_is_named_by_its_text_alone() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut runner = saved_sheet(&dir, &dialog);

    open_menu(&mut runner);
    assert!(is_disabled_at(&runner, menu_item(&runner, SAVE).center()));

    assert_eq!(names_of_the_items(&runner), items_named_by_their_text());
}

fn picture(runner: &mut TestingRunner) -> image::RgbImage {
    image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8()
}

fn brightest_in(picture: &image::RgbImage, area: Area) -> u8 {
    let (left, top) = (area.left as u32, area.top as u32);
    (top..area.bottom() as u32)
        .flat_map(|y| (left..area.right() as u32).map(move |x| (x, y)))
        .map(|(x, y)| picture.get_pixel(x, y).0.into_iter().min().unwrap())
        .max()
        .unwrap()
}

fn background_at(picture: &image::RgbImage, area: Area) -> u8 {
    picture
        .get_pixel(area.left as u32, area.top as u32)
        .0
        .into_iter()
        .max()
        .unwrap()
}

fn file_label(runner: &TestingRunner) -> Area {
    label_area(runner, |label| label == FILE).expect("missing the file menu")
}

// 「ファイル」の文字は、暗いメニューバーの上で明るい色で描かれる。
#[test]
fn file_menu_text_is_light_on_the_dark_bar() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    let area = file_label(&runner);

    let picture = picture(&mut runner);

    assert!(brightest_in(&picture, area) >= 230);
    assert!(background_at(&picture, area) <= 60);
}

// マウスを「ファイル」に重ねても、文字は明るい色のままで、背景は暗いままである。
#[test]
fn file_menu_text_stays_light_on_a_dark_background_under_the_cursor() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    let area = file_label(&runner);
    runner.move_cursor((f64::from(area.center().0), f64::from(area.center().1)));
    runner.sync_and_update();

    let picture = picture(&mut runner);

    assert!(brightest_in(&picture, area) >= 230);
    assert!(background_at(&picture, area) <= 100);
}

// 開いたメニューの項目は、どれも1行で表示される。どの項目の高さも、いちばん低い項目の1.5倍より低い。2行に折り返すと、高さはほぼ2倍になる。日本語と英字が混ざる行は、フォントによって数px高くなるので、高さが等しいことまでは求めない。日本語でも英語でも同じである。
#[test]
fn every_file_menu_item_fits_on_one_line_in_each_language() {
    in_each_language(check_that_every_file_menu_item_fits_on_one_line);
}

fn check_that_every_file_menu_item_fits_on_one_line() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    press_label(&mut runner, tr(FILE, "File"));
    let english = [
        "New...",
        "Open...",
        "Save",
        "Save as...",
        "App settings...",
        "Quit",
    ];

    let heights: [f32; 6] =
        std::array::from_fn(|index| menu_item(&runner, tr(ITEMS[index], english[index])).height);

    let lowest = heights.iter().copied().fold(f32::INFINITY, f32::min);
    assert!(
        heights.iter().all(|height| *height < lowest * 1.5),
        "{heights:?}"
    );
}
