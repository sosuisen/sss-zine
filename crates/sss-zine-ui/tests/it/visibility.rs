use freya::prelude::CursorIcon;
use freya_testing::prelude::*;
use image::DynamicImage;

use tempfile::TempDir;

use super::dragging::{drag, point};
use super::exporting::export;
use super::font_size::{field_text, replace_field_text};
use super::mouse::{assert_frame_moved, cursor_at, open_text_object};
use super::object_opacity::{
    KINDS, Kind, LOWER, OVER_LOWER, UPPER, assert_near_color, file_with_look, opened, rendered,
    top_color,
};
use super::saving::FakeDialog;
use super::scrolling::send_space;
use super::selection::{click_item, frame_areas};
use super::sheet_view::{Area, assert_near, sheet_area};
use super::text::{click, items, labelled_areas};
use super::typing::shown_texts;
use super::waiting::settle;

fn color_over_lower(runner: &mut TestingRunner) -> Option<[u8; 3]> {
    let sheet = sheet_area(runner);
    let picture = rendered(runner);
    top_color(&picture, (sheet.left, sheet.top), 1., OVER_LOWER, LOWER)
}

// 非表示のオブジェクトは、台紙に描かれない。下の画像がそのまま見える。画像、描画オブジェクト、テキストオブジェクトのどれも同じである。
#[test]
fn hidden_object_is_not_drawn_on_the_sheet() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let file = file_with_look(dir.path(), kind, r#""visible": false"#);
        let mut runner = opened(&dir, file, &FakeDialog::default());

        assert_eq!(color_over_lower(&mut runner), None, "{kind:?}");
    }
}

// 書き出したPNGにも、非表示のオブジェクトは描かれない。画像、描画オブジェクト、テキストオブジェクトのどれも同じである。
#[test]
fn hidden_object_is_not_drawn_in_the_exported_png() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let dialog = FakeDialog::default();
        dialog.export(Some(dir.path().join("sample.png")));
        let file = file_with_look(dir.path(), kind, r#""visible": false"#);
        let mut runner = opened(&dir, file, &dialog);

        let picture = DynamicImage::ImageRgba8(export(&mut runner, &dir)).to_rgb8();

        assert_eq!(
            top_color(&picture, (0., 0.), 1., OVER_LOWER, LOWER),
            None,
            "{kind:?}"
        );
    }
}

const HIDE: &str = "非表示にする";
const SHOW: &str = "表示する";

// パネルの項目ごとに、目のボタンがある。上の項目のボタンを押すと、上のオブジェクトが台紙から消え、ボタンは「表示する」に変わる。もう一度押すと、元に戻る。
#[test]
fn eye_button_of_an_item_hides_and_shows_the_object() {
    let dir = TempDir::new().unwrap();
    let file = file_with_look(dir.path(), Kind::Image, r#""opacity": 100"#);
    let mut runner = opened(&dir, file, &FakeDialog::default());
    assert_eq!(labelled_areas(&runner, HIDE).len(), 2);
    let upper_item = items(&runner)[0].area;
    let eye = labelled_areas(&runner, HIDE)
        .into_iter()
        .find(|button| upper_item.contains(button.center()))
        .expect("missing the eye button of the upper item");

    click(&mut runner, eye.center());

    assert_eq!(color_over_lower(&mut runner), None);
    assert_eq!(labelled_areas(&runner, SHOW).len(), 1);
    assert_eq!(labelled_areas(&runner, HIDE).len(), 1);

    click(&mut runner, eye.center());

    let shown = color_over_lower(&mut runner).expect("the upper object is not drawn");
    assert_near_color(shown, UPPER, "shown again");
    assert_eq!(labelled_areas(&runner, HIDE).len(), 2);
    assert!(labelled_areas(&runner, SHOW).is_empty());
}

// 選択されている非表示のテキストオブジェクトは、枠の中をドラッグすると、文字を選ぶ代わりに、枠ごと動く。
#[test]
fn dragging_inside_the_selected_hidden_text_moves_it() {
    let dir = TempDir::new().unwrap();
    let file = file_with_look(dir.path(), Kind::Text, r#""visible": false"#);
    let mut runner = opened(&dir, file, &FakeDialog::default());
    click_item(&mut runner, 0);
    let before = frame_areas(&runner)[0];
    let from = before.center();

    drag(&mut runner, from, (from.0 + 40., from.1 + 30.));

    let after = frame_areas(&runner)[0];
    assert_near(after.left, before.left + 40.);
    assert_near(after.top, before.top + 30.);
}

// 選択されている非表示のテキストオブジェクトの枠の中では、カーソルは文字を打つ形にならない。
#[test]
fn cursor_inside_the_selected_hidden_text_is_not_for_typing() {
    let dir = TempDir::new().unwrap();
    let file = file_with_look(dir.path(), Kind::Text, r#""visible": false"#);
    let mut runner = opened(&dir, file, &FakeDialog::default());
    click_item(&mut runner, 0);
    let center = frame_areas(&runner)[0].center();

    runner.move_cursor(point(center));

    assert_ne!(runner.cursor_icon(), CursorIcon::Text);
}

// 非表示のテキストオブジェクトを選んでいても、スペースキーを押している間は、台紙の上のカーソルが手の形になる。見えない文字には、スペースを打てないためである。
#[test]
fn space_key_turns_the_cursor_into_a_hand_while_a_hidden_text_is_selected() {
    let dir = TempDir::new().unwrap();
    let file = file_with_look(dir.path(), Kind::Text, r#""visible": false"#);
    let mut runner = opened(&dir, file, &FakeDialog::default());
    click_item(&mut runner, 0);
    let at = point(sheet_area(&runner).center());
    runner.move_cursor(at);

    send_space(&mut runner, KeyboardEventName::KeyDown);
    runner.move_cursor(at);

    assert_eq!(runner.cursor_icon(), CursorIcon::Grab);
}

// 選択されている非表示のテキストオブジェクトの枠の中を押しても、カーソルの位置は変わらない。表示に戻すと、カーソルは選んだときのまま、文字の末尾にある。
#[test]
fn click_inside_the_selected_hidden_text_leaves_its_cursor_alone() {
    let dir = TempDir::new().unwrap();
    let file = file_with_look(dir.path(), Kind::Text, r#""visible": false"#);
    let mut runner = opened(&dir, file, &FakeDialog::default());
    click_item(&mut runner, 0);
    let center = frame_areas(&runner)[0].center();

    click(&mut runner, center);
    let eye = labelled_areas(&runner, SHOW)[0];
    click(&mut runner, eye.center());

    let texts = shown_texts(&runner);
    assert_eq!(texts[0].characters, "HHHH");
    assert_eq!(texts[0].cursor, Some(4));
}

// 選択されているテキストオブジェクトの文字が枠の下にはみ出していても、非表示にすると、つかめる所は、はみ出していた文字の横と下ではなく、枠の縁から8pxまでになる。
#[test]
fn grab_area_of_a_hidden_text_is_around_its_frame() {
    let dir = TempDir::new().unwrap();
    let mut runner = open_text_object(&dir, (100, 100, 300, 40), "一\\n二\\n三");
    click_item(&mut runner, 0);
    let text = shown_texts(&runner)[0].area;
    let eye = labelled_areas(&runner, HIDE)[0];

    click(&mut runner, eye.center());

    let frame = frame_areas(&runner)[0];
    assert!(text.bottom() > frame.bottom() + 40., "{text:?}");
    let x = frame.left + 20.;
    let below_frame = (x, frame.bottom() + 4.);
    let beside_characters = (frame.left - 4., text.bottom() - 4.);
    let below_characters = (x, text.bottom() + 4.);
    assert_eq!(cursor_at(&mut runner, below_frame), CursorIcon::Move);
    assert_eq!(
        cursor_at(&mut runner, beside_characters),
        CursorIcon::Default
    );
    assert_eq!(
        cursor_at(&mut runner, below_characters),
        CursorIcon::Default
    );
    assert_frame_moved(&mut runner, below_frame);
}

fn hidden_text_with_a_larger_font(dir: &TempDir) -> (TestingRunner, Area) {
    let mut runner = open_text_object(dir, (100, 100, 300, 40), "一\\n二");
    click_item(&mut runner, 0);
    let shown = shown_texts(&runner)[0].area;
    let eye = labelled_areas(&runner, HIDE)[0];
    click(&mut runner, eye.center());
    replace_field_text(&mut runner, "48");
    runner.press_key(Key::Named(NamedKey::Enter));
    settle(&mut runner);
    (runner, shown)
}

// 非表示の間にフォントサイズを大きくしても、テキストオブジェクトのつかめる所は、枠の縁から8pxまでのままである。
#[test]
fn grab_area_of_a_hidden_text_stays_around_its_frame_after_a_resize_of_the_font() {
    let dir = TempDir::new().unwrap();

    let (mut runner, _) = hidden_text_with_a_larger_font(&dir);

    assert_eq!(field_text(&runner), "48");
    let frame = frame_areas(&runner)[0];
    let below_frame = (frame.left + 20., frame.bottom() + 4.);
    assert_eq!(cursor_at(&mut runner, below_frame), CursorIcon::Move);
}

// 非表示の間にフォントサイズを大きくしたテキストオブジェクトは、表示に戻すと、つかめる所が、大きくなった文字の下から8pxまでになる。
#[test]
fn grab_area_of_a_text_shown_again_is_under_its_resized_characters() {
    let dir = TempDir::new().unwrap();
    let (mut runner, before) = hidden_text_with_a_larger_font(&dir);
    let eye = labelled_areas(&runner, SHOW)[0];

    click(&mut runner, eye.center());

    let text = shown_texts(&runner)[0].area;
    assert!(text.bottom() > before.bottom() + 20., "{text:?}");
    let x = frame_areas(&runner)[0].left + 20.;
    let on_characters = (x, before.bottom() + 4.);
    let below_characters = (x, text.bottom() + 4.);
    assert_eq!(cursor_at(&mut runner, on_characters), CursorIcon::Text);
    assert_eq!(cursor_at(&mut runner, below_characters), CursorIcon::Move);
    assert_frame_moved(&mut runner, below_characters);
}
