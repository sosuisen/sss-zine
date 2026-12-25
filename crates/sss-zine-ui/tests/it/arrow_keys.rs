use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::delete_key::{
    has_caret, image_with_the_thumb_of_the_list_dragged, release as release_cursor, send_key,
    text_clicked_in_the_panel,
};
use super::dragging::point;
use super::drawing_options::with_drawing;
use super::format_spacing::input;
use super::selection::{frame_areas, show_caret};
use super::sheet_settings::click_label;
use super::sheet_view::{Area, drop_files, plain_png, sheet_area, show_sheet};
use super::size_fields::width_name;
use super::text::{add_sample_text_without_its_dialog, items};
use super::typing::{shown_texts, type_characters};
use super::undo_keys::undo;
use super::waiting::{click_into_field, settle};

const ARROWS: [(NamedKey, (f32, f32)); 4] = [
    (NamedKey::ArrowLeft, (-1., 0.)),
    (NamedKey::ArrowRight, (1., 0.)),
    (NamedKey::ArrowUp, (0., -1.)),
    (NamedKey::ArrowDown, (0., 1.)),
];

fn press(runner: &mut TestingRunner, key: NamedKey) {
    send_key(runner, key, Modifiers::empty());
}

fn release(runner: &mut TestingRunner, key: NamedKey) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyUp,
        key: Key::Named(key),
        code: Code::Unidentified,
        modifiers: Modifiers::empty(),
    });
    settle(runner);
}

fn frame(runner: &TestingRunner) -> Area {
    frame_areas(runner)[0]
}

fn moved(from: Area, by: (f32, f32)) -> (f32, f32) {
    (from.left + by.0, from.top + by.1)
}

fn place(area: Area) -> (f32, f32) {
    (area.left, area.top)
}

fn image_selected(dir: &TempDir) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = plain_png(dir.path(), "red.png", 40, [255, 0, 0]);
    let sheet = sheet_area(&runner);
    drop_files(&mut runner, &[file], (sheet.left + 40., sheet.top + 40.));
    settle(&mut runner);
    assert_eq!(frame_areas(&runner).len(), 1);
    runner
}

type Shown = fn(&TempDir) -> TestingRunner;

const SELECTED_OBJECTS: [(&str, Shown); 3] = [
    ("image", image_selected),
    ("drawing", with_drawing),
    ("text", text_clicked_in_the_panel),
];

// 表示倍率100%で、選択されているオブジェクトは、矢印キーを押すと、その向きに1px動く。画像、描画オブジェクト、キャレットの出ていないテキストオブジェクトのどれも同じである。
#[test]
fn arrow_key_moves_the_selected_object_by_one_pixel() {
    for (kind, shown) in SELECTED_OBJECTS {
        let dir = TempDir::new().unwrap();
        let mut runner = shown(&dir);
        for (key, by) in ARROWS {
            let before = frame(&runner);

            press(&mut runner, key);

            assert_eq!(place(frame(&runner)), moved(before, by), "{kind} {key:?}");
        }
    }
}

// Shiftを押しながらの矢印キーでは、選択されているオブジェクトは、その向きに5px動く。
#[test]
fn arrow_key_with_shift_moves_the_selected_object_by_five_pixels() {
    for (kind, shown) in SELECTED_OBJECTS {
        let dir = TempDir::new().unwrap();
        let mut runner = shown(&dir);
        for (key, (right, down)) in ARROWS {
            let before = frame(&runner);

            send_key(&mut runner, key, Modifiers::SHIFT);

            let by = (right * 5., down * 5.);
            assert_eq!(place(frame(&runner)), moved(before, by), "{kind} {key:?}");
        }
    }
}

// キャレットの出ているテキストオブジェクトでは、矢印キーはキャレットを動かし、オブジェクトは動かない。左の矢印キーを押してから打った文字は、最後の文字の前に入る。
#[test]
fn arrow_key_moves_the_caret_and_not_the_text_object_with_the_caret() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text_without_its_dialog(&mut runner);
    settle(&mut runner);
    show_caret(&mut runner);
    assert!(has_caret(&runner));
    let before = frame(&runner);
    let text = shown_texts(&runner)[0].characters.clone();

    press(&mut runner, NamedKey::ArrowLeft);
    type_characters(&mut runner, "x");

    assert_eq!(place(frame(&runner)), place(before));
    let typed = shown_texts(&runner)[0].characters.clone();
    let mut expected: Vec<char> = text.chars().collect();
    expected.insert(expected.len() - 1, 'x');
    assert_eq!(typed, expected.into_iter().collect::<String>());
}

// 幅の欄にフォーカスがあるときの矢印キーは、オブジェクトを動かさない。
#[test]
fn arrow_key_in_a_field_does_not_move_the_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir);
    let before = frame(&runner);
    let field = input(&runner, width_name()).area.center();
    click_into_field(&mut runner, field);

    press(&mut runner, NamedKey::ArrowLeft);
    send_key(&mut runner, NamedKey::ArrowDown, Modifiers::SHIFT);

    assert_eq!(place(frame(&runner)), place(before));
}

// 台紙の設定のダイアログが出ている間は、矢印キーはオブジェクトを動かさない。
#[test]
fn arrow_key_does_nothing_while_a_modal_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir);
    let before = frame(&runner);
    click_label(&mut runner, "設定");
    settle(&mut runner);

    press(&mut runner, NamedKey::ArrowRight);
    click_label(&mut runner, "閉じる");
    settle(&mut runner);

    assert_eq!(place(frame(&runner)), place(before));
}

// 台紙の上でオブジェクトをドラッグしている間は、矢印キーはオブジェクトを動かさない。
#[test]
fn arrow_key_does_nothing_during_a_drag() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir);
    let center = frame(&runner).center();
    let to = (center.0 + 20., center.1);
    runner.press_cursor(point(center));
    runner.move_cursor(point(to));
    settle(&mut runner);
    let dragged = frame(&runner);

    press(&mut runner, NamedKey::ArrowRight);
    assert_eq!(place(frame(&runner)), place(dragged));
    runner.release_cursor(point(to));
    settle(&mut runner);

    assert_eq!(place(frame(&runner)), place(dragged));
}

// Ctrl、Alt、Cmdのどれかを押しながらの矢印キーは、Shiftがあってもなくても、オブジェクトを動かさない。
#[test]
fn arrow_key_with_another_modifier_does_not_move_the_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir);
    let before = frame(&runner);

    for modifier in [Modifiers::CONTROL, Modifiers::ALT, Modifiers::META] {
        send_key(&mut runner, NamedKey::ArrowRight, modifier);
        send_key(
            &mut runner,
            NamedKey::ArrowDown,
            modifier | Modifiers::SHIFT,
        );
    }

    assert_eq!(place(frame(&runner)), place(before));
}

// 矢印キーを押し続けて動かした分は、取り消しの1回で元に戻る。キーを離してからもう一度押した分は、別の1回になる。
#[test]
fn held_arrow_key_is_one_undo_step_and_a_release_starts_another() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir);
    let before = frame(&runner);

    for _ in 0..3 {
        press(&mut runner, NamedKey::ArrowRight);
    }
    release(&mut runner, NamedKey::ArrowRight);
    press(&mut runner, NamedKey::ArrowDown);
    release(&mut runner, NamedKey::ArrowDown);
    assert_eq!(place(frame(&runner)), moved(before, (3., 1.)));

    undo(&mut runner);
    assert_eq!(place(frame(&runner)), moved(before, (3., 0.)));
    undo(&mut runner);
    assert_eq!(place(frame(&runner)), place(before));
}

// 矢印キーのほかのキーを離しても、矢印キーでの移動の続きは切れない。Shiftを押しながら矢印キーを2回押し、その間にShiftを離しても、取り消しの1回で元に戻る。
#[test]
fn release_of_another_key_does_not_cut_the_run_of_arrow_keys() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir);
    let before = frame(&runner);

    send_key(&mut runner, NamedKey::ArrowRight, Modifiers::SHIFT);
    release(&mut runner, NamedKey::Shift);
    press(&mut runner, NamedKey::ArrowRight);
    assert_eq!(place(frame(&runner)), moved(before, (6., 0.)));
    undo(&mut runner);

    assert_eq!(place(frame(&runner)), place(before));
}

// キャレットの出ているテキストオブジェクトで、キャレットが動かない矢印キーを押して離しても、文字の入力の続きは切れない。文字の末尾で右の矢印キーを押して離し、その前と後に打った文字は、取り消しの1回で、まとめて消える。
#[test]
fn released_arrow_key_does_not_cut_the_run_of_typed_characters() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text_without_its_dialog(&mut runner);
    settle(&mut runner);
    show_caret(&mut runner);
    send_key(&mut runner, NamedKey::End, Modifiers::empty());
    let text = shown_texts(&runner)[0].characters.clone();

    type_characters(&mut runner, "a");
    press(&mut runner, NamedKey::ArrowRight);
    release(&mut runner, NamedKey::ArrowRight);
    type_characters(&mut runner, "b");
    assert_eq!(shown_texts(&runner)[0].characters, format!("{text}ab"));
    undo(&mut runner);

    assert_eq!(shown_texts(&runner)[0].characters, text);
}

// オブジェクトパネルの一覧のスクロールバーのつまみをドラッグして離したあとに上矢印キーを押しても、一覧はスクロールしない。選択されているオブジェクトは1px動く。
#[test]
fn arrow_key_does_not_scroll_the_list_of_the_object_panel() {
    let dir = TempDir::new().unwrap();
    let (mut runner, at) = image_with_the_thumb_of_the_list_dragged(&dir);
    release_cursor(&mut runner, at);
    let rows: Vec<f32> = items(&runner).iter().map(|item| item.area.top).collect();
    let before = frame(&runner);

    press(&mut runner, NamedKey::ArrowUp);

    let after: Vec<f32> = items(&runner).iter().map(|item| item.area.top).collect();
    assert_eq!(after, rows);
    assert_eq!(place(frame(&runner)), moved(before, (0., -1.)));
}
