use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::dragging::{drag, point};
use super::format_spacing::input;
use super::modal_focus::focus_like_a_window;
use super::mouse::assert_frame_moved;
use super::object_opacity::{KINDS, Kind, file_with_look, opened};
use super::saving::FakeDialog;
use super::selection::{click_item, frame_areas};
use super::sheet_size_dialog::{send_in_one_batch, typed_character};
use super::sheet_view::{drop_files, plain_png, sheet_area, show_sheet};
use super::size_fields::width_name;
use super::text::{add_sample_text_without_its_dialog, click, items, labelled_areas, text_areas};
use super::typing::{compose, shown_texts, type_characters};
use super::waiting::{focused_role, settle};

const HANDLE: &str = "右下のハンドル";
const ROTATE_HANDLE: &str = "回転のハンドル";

fn send_key(runner: &mut TestingRunner, key: NamedKey, modifiers: Modifiers) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(key),
        code: Code::Unidentified,
        modifiers,
    });
    settle(runner);
}

fn press_delete(runner: &mut TestingRunner) {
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

fn text_clicked_in_the_panel(dir: &TempDir) -> TestingRunner {
    let mut runner = shown_text(dir);
    click_item(&mut runner, 0);
    runner
}

fn has_caret(runner: &TestingRunner) -> bool {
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
    let mouse = |name| PlatformEvent::Mouse {
        name,
        cursor: point(at).into(),
        button: Some(MouseButton::Left),
    };

    send_in_one_batch(
        &mut runner,
        vec![
            mouse(MouseEventName::MouseDown),
            mouse(MouseEventName::MouseUp),
            typed_character("a"),
            PlatformEvent::ImePreedit {
                name: ImeEventName::Preedit,
                text: "に".to_owned(),
                cursor: None,
            },
        ],
    );
    let frame = frame_areas(&runner)[0].center();
    click(&mut runner, frame);
    settle(&mut runner);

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
