use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::color_panel::{button_area, panel_area as color_panel_area, square_at};
use super::dragging::{drag, point};
use super::drawing_menu::role_areas;
use super::drawing_options::{reveal, with_drawing};
use super::format_dialog::TITLE;
use super::format_spacing::input;
use super::item_buttons::{item_list, show_overflowing_list};
use super::modal_focus::focus_like_a_window;
use super::mouse::assert_frame_moved;
use super::object_opacity::{KINDS, Kind, file_with_look, opened};
use super::object_panel::panel_area;
use super::saving::FakeDialog;
use super::scrolling::{VERTICAL_THUMB, send_space, show_large_sheet};
use super::selection::{click_item, frame_areas, show_caret};
use super::sheet_settings::click_label;
use super::sheet_size_dialog::{send_in_one_batch, typed_character};
use super::sheet_view::{assert_near, drop_files, label_area, plain_png, sheet_area, show_sheet};
use super::size_fields::width_name;
use super::text::{
    add_sample_text, add_sample_text_without_its_dialog, click, items, labelled_areas, text_areas,
};
use super::typing::{compose, shown_texts, type_characters};
use super::waiting::{click_into_field, focused_role, settle};

const HANDLE: &str = "右下のハンドル";
const ROTATE_HANDLE: &str = "回転のハンドル";

pub(super) fn send_key(runner: &mut TestingRunner, key: NamedKey, modifiers: Modifiers) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(key),
        code: Code::Unidentified,
        modifiers,
    });
    settle(runner);
}

pub(super) fn press_delete(runner: &mut TestingRunner) {
    send_key(runner, NamedKey::Delete, Modifiers::empty());
}

fn two_objects(dir: &TempDir, kind: Kind) -> TestingRunner {
    let file = file_with_look(dir.path(), kind, r#""opacity": 100"#);
    let runner = opened(dir, file, &FakeDialog::default());
    assert_eq!(items(&runner).len(), 2);
    runner
}

// パネルの項目をクリックしてオブジェクトを選び、Deleteを押すと、そのオブジェクトだけが台紙とパネルから消え、選択の枠も消える。画像、描画オブジェクト、テキストオブジェクトのどれも同じである。続けて押しても、残りのオブジェクトは消えない。
#[test]
fn delete_key_removes_only_the_object_selected_in_the_panel() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let mut runner = two_objects(&dir, kind);
        let lower = items(&runner)[1].name.clone();
        click_item(&mut runner, 0);
        assert_eq!(frame_areas(&runner).len(), 1, "{kind:?}");

        press_delete(&mut runner);
        press_delete(&mut runner);

        let left = items(&runner);
        assert_eq!(left.len(), 1, "{kind:?}");
        assert_eq!(left[0].name, lower, "{kind:?}");
        assert!(frame_areas(&runner).is_empty(), "{kind:?}");
    }
}

fn shown_text(dir: &TempDir) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text_without_its_dialog(&mut runner);
    settle(&mut runner);
    runner
}

pub(super) fn text_clicked_in_the_panel(dir: &TempDir) -> TestingRunner {
    let mut runner = shown_text(dir);
    click_item(&mut runner, 0);
    runner
}

pub(super) fn has_caret(runner: &TestingRunner) -> bool {
    shown_texts(runner)[0].cursor.is_some()
}

fn drop_red_image(runner: &mut TestingRunner, dir: &TempDir) {
    let file = plain_png(dir.path(), "red.png", 40, [255, 0, 0]);
    let sheet = sheet_area(runner);
    drop_files(runner, &[file], (sheet.left + 40., sheet.top + 40.));
}

// 選択されているテキストの項目をパネルでクリックすると、キャレットと、選んだ文字の範囲の塗りが消える。テキストは選択されたままで、枠、ハンドル、幅の欄の値は残る。キーボードのフォーカスは、テキストから外れる。
#[test]
fn text_clicked_in_the_panel_hides_its_caret_and_stays_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = shown_text(&dir);
    send_key(&mut runner, NamedKey::ArrowLeft, Modifiers::SHIFT);
    assert!(has_caret(&runner));
    assert_eq!(shown_texts(&runner)[0].highlights, [(3, 4)]);

    click_item(&mut runner, 0);

    assert!(!has_caret(&runner));
    assert!(shown_texts(&runner)[0].highlights.is_empty());
    assert!(items(&runner)[0].is_selected);
    assert_eq!(frame_areas(&runner).len(), 1);
    assert_eq!(labelled_areas(&runner, HANDLE).len(), 1);
    assert_eq!(input(&runner, width_name()).text, "400");
    assert_eq!(focused_role(&mut runner), None);
}

// 選択されていないテキストの項目をパネルでクリックしても、テキストは選択され、キャレットは出ない。
#[test]
fn text_selected_by_a_click_in_the_panel_shows_no_caret() {
    let dir = TempDir::new().unwrap();
    let mut runner = shown_text(&dir);
    drop_red_image(&mut runner, &dir);

    click_item(&mut runner, 1);

    assert!(items(&runner)[1].is_selected);
    assert!(!has_caret(&runner));
}

// キャレットが隠れている間は、文字のキー、矢印、Enter、日本語入力の変換中の文字は、テキストを変えず、キャレットも出さない。
#[test]
fn keys_do_not_change_a_text_whose_caret_is_hidden() {
    let dir = TempDir::new().unwrap();
    let mut runner = text_clicked_in_the_panel(&dir);

    type_characters(&mut runner, "a");
    compose(&mut runner, "に");
    for key in [NamedKey::ArrowLeft, NamedKey::Enter, NamedKey::Tab] {
        send_key(&mut runner, key, Modifiers::empty());
    }

    let text = &shown_texts(&runner)[0];
    assert_eq!(text.characters, "テキスト");
    assert_eq!(text.cursor, None);
    assert!(items(&runner)[0].is_selected);
}

// 項目のクリックと、その後のキーと変換中の文字が、描き直す前にまとめて届いても、テキストは変わらない。
#[test]
fn keys_in_the_same_batch_as_the_click_in_the_panel_do_not_change_the_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = shown_text(&dir);
    let at = items(&runner)[0].area.center();
    runner.press_cursor(point(at));

    send_in_one_batch(
        &mut runner,
        vec![
            PlatformEvent::Mouse {
                name: MouseEventName::MouseUp,
                cursor: point(at).into(),
                button: Some(MouseButton::Left),
            },
            typed_character("a"),
            PlatformEvent::ImePreedit {
                name: ImeEventName::Preedit,
                text: "に".to_owned(),
                cursor: None,
            },
        ],
    );
    settle(&mut runner);
    assert!(!has_caret(&runner));
    show_caret(&mut runner);

    let text = &shown_texts(&runner)[0];
    assert_eq!(text.characters, "テキスト");
    assert_eq!(text.underlined, "");
}

// 日本語入力の変換中に項目をパネルでクリックすると、変換中の文字は捨てられる。別のオブジェクトを選んだときと同じである。
#[test]
fn composing_characters_are_dropped_by_a_click_in_the_panel() {
    let dir = TempDir::new().unwrap();
    let mut runner = shown_text(&dir);
    compose(&mut runner, "にほ");
    assert_eq!(shown_texts(&runner)[0].characters, "テキストにほ");

    click_item(&mut runner, 0);

    let text = &shown_texts(&runner)[0];
    assert_eq!(text.characters, "テキスト");
    assert_eq!(text.underlined, "");
}

fn places_that_show_the_caret(runner: &TestingRunner) -> [(&'static str, (f32, f32)); 4] {
    let frame = frame_areas(runner)[0];
    [
        ("inside", frame.center()),
        ("frame", (frame.left + frame.width / 4., frame.top - 4.)),
        ("handle", labelled_areas(runner, HANDLE)[0].center()),
        (
            "rotate handle",
            labelled_areas(runner, ROTATE_HANDLE)[0].center(),
        ),
    ]
}

fn check_that_a_press_shows_the_caret(prepare: impl Fn(&TestingRunner)) {
    for index in 0..4 {
        let dir = TempDir::new().unwrap();
        let mut runner = text_clicked_in_the_panel(&dir);
        prepare(&runner);
        let (name, at) = places_that_show_the_caret(&runner)[index];
        assert!(!has_caret(&runner), "{name}");

        click(&mut runner, at);
        settle(&mut runner);

        assert!(has_caret(&runner), "{name}");
        type_characters(&mut runner, "a");
        assert_eq!(shown_texts(&runner)[0].characters, "テキストa", "{name}");
        press_delete(&mut runner);
        assert_eq!(items(&runner).len(), 1, "{name}");
    }
}

// キャレットが隠れているテキストの中、枠、リサイズのハンドル、回転のハンドルのどれをクリックしても、キャレットが出る。打った文字は、テキストの末尾に入る。Deleteは、テキストのオブジェクトを消さない。
#[test]
fn click_on_the_text_its_frame_or_a_handle_shows_the_caret() {
    check_that_a_press_shows_the_caret(|_| {});
}

// 実際の窓のように、フォーカスの頼みで、すぐにフォーカスのidが変わっても、クリックでキャレットが出て、文字を打てる。
#[test]
fn click_shows_the_caret_when_the_window_takes_the_focus_at_once() {
    check_that_a_press_shows_the_caret(focus_like_a_window);
}

// 実際の窓のように、フォーカスの頼みで、すぐにフォーカスのidが変わっても、パネルのクリックでキャレットが隠れ、Deleteでテキストが消える。
#[test]
fn click_in_the_panel_hides_the_caret_when_the_window_takes_the_focus_at_once() {
    let dir = TempDir::new().unwrap();
    let mut runner = shown_text(&dir);
    focus_like_a_window(&runner);

    click_item(&mut runner, 0);

    assert!(!has_caret(&runner));
    assert_eq!(focused_role(&mut runner), None);
    press_delete(&mut runner);
    assert!(items(&runner).is_empty());
}

// キャレットが隠れているテキストの枠をドラッグすると、テキストが動き、キャレットが出る。
#[test]
fn drag_of_the_frame_shows_the_caret() {
    let dir = TempDir::new().unwrap();
    let mut runner = text_clicked_in_the_panel(&dir);
    let frame = frame_areas(&runner)[0];

    assert_frame_moved(&mut runner, (frame.left + frame.width / 4., frame.top - 4.));

    assert!(has_caret(&runner));
}

// 項目の目のボタンとドラッグ、ほかの項目の削除のボタンは、選択されているテキストのキャレットを隠さない。項目のクリックではないためである。目のボタンは2回押し、表示に戻してから確かめる。
#[test]
fn controls_of_the_items_do_not_hide_the_caret() {
    let dir = TempDir::new().unwrap();
    let mut runner = shown_text(&dir);
    drop_red_image(&mut runner, &dir);
    let inside = text_areas(&runner)[0].center();
    click(&mut runner, inside);
    settle(&mut runner);
    assert!(has_caret(&runner));

    for name in ["非表示にする", "表示する"] {
        let at = labelled_areas(&runner, name).last().unwrap().center();
        click(&mut runner, at);
        settle(&mut runner);
    }
    assert!(has_caret(&runner));

    let (image, text) = (
        items(&runner)[0].area.center(),
        items(&runner)[1].area.center(),
    );
    drag(&mut runner, text, image);
    settle(&mut runner);
    assert!(items(&runner)[0].is_selected);
    assert!(has_caret(&runner));

    let delete = labelled_areas(&runner, "削除").last().unwrap().center();
    click(&mut runner, delete);
    settle(&mut runner);
    assert_eq!(items(&runner).len(), 1);
    assert!(has_caret(&runner));
}

// 目のボタンで非表示にしたテキストは、キャレットが見えないので、Deleteで消える。
#[test]
fn delete_key_removes_a_text_hidden_by_its_eye_button() {
    let dir = TempDir::new().unwrap();
    let mut runner = shown_text(&dir);
    let eye = labelled_areas(&runner, "非表示にする")[0].center();
    click(&mut runner, eye);
    settle(&mut runner);

    press_delete(&mut runner);

    assert!(items(&runner).is_empty());
}

fn blend_menu(runner: &TestingRunner) -> (f32, f32) {
    let panel = panel_area(runner);
    role_areas(runner, AccessibilityRole::ComboBox)
        .into_iter()
        .map(|area| area.center())
        .find(|at| panel.contains(*at))
        .expect("missing the blend menu")
}

pub(super) fn image_selected_in_the_panel(dir: &TempDir) -> TestingRunner {
    let mut runner = two_objects(dir, Kind::Image);
    click_item(&mut runner, 0);
    runner
}

// 幅の欄にフォーカスがあるときのDeleteは、欄の文字を消す。オブジェクトは消えない。Enterで欄を離れると、またDeleteでオブジェクトを消せる。
#[test]
fn delete_key_in_a_field_removes_its_character_and_not_the_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected_in_the_panel(&dir);
    let field = input(&runner, width_name()).area.center();
    click_into_field(&mut runner, field);
    send_key(&mut runner, NamedKey::Home, Modifiers::empty());

    press_delete(&mut runner);
    assert_eq!(input(&runner, width_name()).text, "00");
    assert_eq!(items(&runner).len(), 2);

    send_key(&mut runner, NamedKey::Enter, Modifiers::empty());
    press_delete(&mut runner);
    assert_eq!(items(&runner).len(), 1);
}

fn assert_keys_edit_the_field(runner: &mut TestingRunner, name: &str, value: &str) {
    assert_eq!(input(runner, name).text, value);
    let field = input(runner, name).area.center();
    click_into_field(runner, field);
    send_key(runner, NamedKey::Home, Modifiers::empty());

    press_delete(runner);

    assert_eq!(input(runner, name).text, value[1..], "{name}");
    send_key(runner, NamedKey::End, Modifiers::empty());
    send_key(runner, NamedKey::Backspace, Modifiers::empty());
    let rest = value[1..]
        .char_indices()
        .next_back()
        .map_or(0, |(at, _)| at);
    assert_eq!(input(runner, name).text, value[1..][..rest], "{name}");
    assert_eq!(items(runner).len(), 1, "{name}");
}

// 文字の色のコードの欄と、色を選ぶパネルのRの欄とHEXの欄では、DeleteとBackspaceは欄の文字を消す。テキストオブジェクトは消えない。
#[test]
fn delete_and_backspace_in_the_color_fields_edit_the_field_and_keep_the_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = text_with_the_format_dialog(&dir);
    assert_keys_edit_the_field(&mut runner, "文字の色のコード", "#000000");
    for (name, value) in [("R", "0"), ("HEX", "#000000")] {
        let mut runner = text_with_the_format_dialog(&dir);
        open_text_color_panel(&mut runner);
        assert_keys_edit_the_field(&mut runner, name, value);
    }
}

// 描画オプションの欄では、DeleteとBackspaceは欄の文字を消す。描画オブジェクトは消えない。
#[test]
fn delete_and_backspace_in_a_drawing_option_edit_the_field_and_keep_the_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    reveal(&mut runner, "Ratio");
    let value = input(&runner, "Ratio").text;

    assert_keys_edit_the_field(&mut runner, "Ratio", &value);
}

// 欄で日本語入力の変換中のDeleteも、オブジェクトを消さない。
#[test]
fn delete_key_while_composing_in_a_field_keeps_the_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected_in_the_panel(&dir);
    let field = input(&runner, width_name()).area.center();
    click_into_field(&mut runner, field);
    compose(&mut runner, "に");

    press_delete(&mut runner);

    assert_eq!(items(&runner).len(), 2);
}

// 台紙の設定のダイアログが出ている間は、Deleteは何もしない。閉じると、また消せる。
#[test]
fn delete_key_does_nothing_while_a_modal_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected_in_the_panel(&dir);
    click_label(&mut runner, "設定");
    settle(&mut runner);

    press_delete(&mut runner);
    assert_eq!(items(&runner).len(), 2);

    click_label(&mut runner, "閉じる");
    settle(&mut runner);
    press_delete(&mut runner);
    assert_eq!(items(&runner).len(), 1);
}

// 合成方法のメニューの一覧が開いている間は、Deleteは何もしない。一覧も開いたままである。
#[test]
fn delete_key_does_nothing_while_a_menu_is_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected_in_the_panel(&dir);
    let menu = blend_menu(&runner);
    click(&mut runner, menu);
    settle(&mut runner);

    press_delete(&mut runner);

    assert_eq!(items(&runner).len(), 2);
    assert_eq!(
        role_areas(&runner, AccessibilityRole::ListBoxOption).len(),
        3
    );
}

// 台紙の上でオブジェクトをドラッグしている間は、Deleteは何もしない。ドラッグは続き、ボタンを離すと、また消せる。
#[test]
fn delete_key_does_nothing_while_an_object_is_dragged() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected_in_the_panel(&dir);
    let frame = frame_areas(&runner)[0];
    let from = frame.center();
    let to = (from.0 + 20., from.1 + 20.);
    runner.press_cursor(point(from));

    press_delete(&mut runner);
    assert_eq!(items(&runner).len(), 2);
    runner.move_cursor(point(to));
    runner.release_cursor(point(to));
    settle(&mut runner);
    assert_near(frame_areas(&runner)[0].left, frame.left + 20.);

    press_delete(&mut runner);
    assert_eq!(items(&runner).len(), 1);
}

// パネルの項目を押している間は、Deleteは何もしない。ドラッグは続き、離すと重ね順が変わる。
#[test]
fn delete_key_does_nothing_while_an_item_is_dragged_in_the_panel() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected_in_the_panel(&dir);
    let upper = items(&runner)[0].area.center();
    let lower = items(&runner)[1].area.center();
    runner.press_cursor(point(upper));

    press_delete(&mut runner);
    assert_eq!(items(&runner).len(), 2);
    runner.move_cursor(point(lower));
    runner.sync_and_update();
    runner.release_cursor(point(lower));
    settle(&mut runner);

    assert!(items(&runner)[1].is_selected);
}

fn text_with_the_format_dialog(dir: &TempDir) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    click_item(&mut runner, 0);
    runner
}

fn open_text_color_panel(runner: &mut TestingRunner) {
    let swatch = button_area(runner, "文字の色").center();
    click(runner, swatch);
    settle(runner);
}

fn large_sheet_with_an_image(dir: &TempDir) -> TestingRunner {
    let mut runner = show_large_sheet(dir);
    let file = plain_png(dir.path(), "red.png", 40, [255, 0, 0]);
    drop_files(&mut runner, &[file], (512., 384.));
    click_item(&mut runner, 0);
    runner
}

fn hold(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.press_cursor(point(at));
    settle(runner);
}

pub(super) fn release(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.release_cursor(point(at));
    settle(runner);
}

// 色を選ぶパネルが開いている間は、何も押していなくても、Deleteは何もしない。見本をもう一度押してパネルを閉じると、また消せる。
#[test]
fn delete_key_does_nothing_while_a_color_panel_is_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = text_with_the_format_dialog(&dir);
    open_text_color_panel(&mut runner);

    press_delete(&mut runner);
    assert_eq!(items(&runner).len(), 1);
    assert!(color_panel_area(&runner).is_some());

    open_text_color_panel(&mut runner);
    assert!(color_panel_area(&runner).is_none());
    press_delete(&mut runner);
    assert!(items(&runner).is_empty());
}

// 色を選ぶパネルが開いている間は、パネルの四角形を押していても、Deleteは何もしない。
#[test]
fn delete_key_does_nothing_while_the_square_of_an_open_color_panel_is_held() {
    let dir = TempDir::new().unwrap();
    let mut runner = text_with_the_format_dialog(&dir);
    open_text_color_panel(&mut runner);
    let at = square_at(&runner, (0.5, 0.5));
    hold(&mut runner, at);

    press_delete(&mut runner);

    assert_eq!(items(&runner).len(), 1);
}

// 台紙のスクロールバーのつまみを押している間は、Deleteは何もしない。ボタンを離すと、また消せる。
#[test]
fn delete_key_does_nothing_while_a_scroll_thumb_is_held() {
    let dir = TempDir::new().unwrap();
    let mut runner = large_sheet_with_an_image(&dir);
    let thumb = labelled_areas(&runner, VERTICAL_THUMB)[0].center();
    hold(&mut runner, thumb);

    press_delete(&mut runner);
    assert_eq!(items(&runner).len(), 1);

    release(&mut runner, thumb);
    press_delete(&mut runner);
    assert!(items(&runner).is_empty());
}

pub(super) fn image_with_the_thumb_of_the_list_dragged(
    dir: &TempDir,
) -> (TestingRunner, (f32, f32)) {
    let mut runner = show_overflowing_list(dir);
    drop_red_image(&mut runner, dir);
    let list = item_list(&runner);
    let first = items(&runner)[0].area.top;
    let from = (list.right() - 4., list.top + 6.);
    let to = (from.0, list.center().1);
    runner.move_cursor(point(from));
    runner.sync_and_update();
    hold(&mut runner, from);
    runner.move_cursor(point(to));
    settle(&mut runner);
    assert!(items(&runner)[0].area.top < first);
    (runner, to)
}

// 一覧があふれているオブジェクトパネルで、一覧のスクロールバーのつまみをドラッグして離したあとも、Deleteでオブジェクトを消せる。
#[test]
fn delete_key_removes_the_object_after_the_thumb_of_the_list_is_dragged() {
    let dir = TempDir::new().unwrap();
    let (mut runner, at) = image_with_the_thumb_of_the_list_dragged(&dir);
    let count = items(&runner).len();
    release(&mut runner, at);

    press_delete(&mut runner);

    assert_eq!(items(&runner).len(), count - 1);
}

// オブジェクトパネルの一覧のスクロールバーのつまみを押している間も、Deleteでオブジェクトを消せる。
#[test]
fn delete_key_removes_the_object_while_the_thumb_of_the_list_is_held() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = image_with_the_thumb_of_the_list_dragged(&dir);
    let count = items(&runner).len();

    press_delete(&mut runner);

    assert_eq!(items(&runner).len(), count - 1);
}

// スペースキーを押して台紙を動かしている間は、Deleteは何もしない。ボタンを離すと、また消せる。
#[test]
fn delete_key_does_nothing_while_the_view_is_moved_with_the_space_key() {
    let dir = TempDir::new().unwrap();
    let mut runner = large_sheet_with_an_image(&dir);
    let before = sheet_area(&runner);
    send_space(&mut runner, KeyboardEventName::KeyDown);
    hold(&mut runner, (400., 300.));
    runner.move_cursor(point((380., 290.)));
    settle(&mut runner);
    assert_near(sheet_area(&runner).left, before.left - 20.);

    press_delete(&mut runner);
    assert_eq!(items(&runner).len(), 1);

    release(&mut runner, (380., 290.));
    send_space(&mut runner, KeyboardEventName::KeyUp);
    press_delete(&mut runner);
    assert!(items(&runner).is_empty());
}

// 書式のダイアログのタイトルバーを押している間は、Deleteは何もしない。ボタンを離すと、また消せる。
#[test]
fn delete_key_does_nothing_while_a_title_bar_is_held() {
    let dir = TempDir::new().unwrap();
    let mut runner = text_with_the_format_dialog(&dir);
    let title = label_area(&runner, |text| text == TITLE).unwrap().center();
    hold(&mut runner, title);

    press_delete(&mut runner);
    assert_eq!(items(&runner).len(), 1);

    release(&mut runner, title);
    press_delete(&mut runner);
    assert!(items(&runner).is_empty());
}

// スポイトで色を取る間は、Deleteは何もしない。テキストの項目をクリックしてから、文字の色のスポイトを押して確かめる。
#[test]
fn delete_key_does_nothing_while_the_eyedropper_is_picking() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    click_item(&mut runner, 0);
    for name in ["文字の色", "スポイト"] {
        let at = button_area(&runner, name).center();
        click(&mut runner, at);
        settle(&mut runner);
    }
    assert!(frame_areas(&runner).is_empty());

    press_delete(&mut runner);

    assert_eq!(items(&runner).len(), 1);
}

// Shift、Ctrl、Alt、Cmdのどれかを押しながらのDeleteは、オブジェクトを消さない。
#[test]
fn delete_key_with_a_modifier_keeps_the_object() {
    for modifiers in [
        Modifiers::SHIFT,
        Modifiers::CONTROL,
        Modifiers::ALT,
        Modifiers::META,
    ] {
        let dir = TempDir::new().unwrap();
        let mut runner = image_selected_in_the_panel(&dir);

        send_key(&mut runner, NamedKey::Delete, modifiers);

        assert_eq!(items(&runner).len(), 2, "{modifiers:?}");
    }
}

// Backspaceは、macOSではオブジェクトを消し、ほかのOSでは消さない。macOSのキーボードの「delete」のキーは、Backspaceを送るためである。
#[test]
fn backspace_removes_the_object_only_on_macos() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected_in_the_panel(&dir);

    send_key(&mut runner, NamedKey::Backspace, Modifiers::empty());

    let left = if cfg!(target_os = "macos") { 1 } else { 2 };
    assert_eq!(items(&runner).len(), left);
}
