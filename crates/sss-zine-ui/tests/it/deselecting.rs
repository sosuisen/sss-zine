use std::time::Duration;

use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::selection::frame_areas;
use super::sheet_view::{Area, area_of, drop_files, label_area, plain_png, show_sheet};
use super::text::add_sample_text;
use super::typing::compose;

const DESELECT: &str = "選択解除";
const ADD_TEXT: &str = "テキストを追加";
const TEXT_OBJECT: &str = "テキストのオブジェクト";
const RED: [u8; 3] = [255, 0, 0];

struct ButtonState {
    area: Area,
    is_enabled: bool,
}

fn button(runner: &TestingRunner, text: &str) -> ButtonState {
    let (x, y) = label_area(runner, |label| label == text)
        .unwrap_or_else(|| panic!("missing the button: {text}"))
        .center();
    runner
        .find(|node, element| {
            let accessibility = element.accessibility();
            let area = area_of(&node);
            let contains =
                area.left <= x && x <= area.right() && area.top <= y && y <= area.bottom();
            (accessibility.builder.role() == AccessibilityRole::Button && contains).then(|| {
                ButtonState {
                    area,
                    is_enabled: !accessibility.builder.is_disabled(),
                }
            })
        })
        .unwrap_or_else(|| panic!("no button around the label: {text}"))
}

fn press_deselect(runner: &mut TestingRunner) {
    let (x, y) = button(runner, DESELECT).area.center();
    runner.click_cursor((f64::from(x), f64::from(y)));
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
}

fn drop_image(runner: &mut TestingRunner, dir: &TempDir) {
    drop_files(
        runner,
        &[plain_png(dir.path(), "sample.png", 20, RED)],
        (100., 100.),
    );
}

struct ShownText {
    characters: String,
    cursor: Option<usize>,
}

fn shown_texts(runner: &TestingRunner) -> Vec<ShownText> {
    runner.find_many(|_, element| {
        if element.accessibility().builder.label() != Some(TEXT_OBJECT) {
            return None;
        }
        let paragraph = Paragraph::try_downcast(element)?;
        Some(ShownText {
            characters: paragraph
                .spans
                .iter()
                .map(|span| span.text.to_string())
                .collect(),
            cursor: paragraph.cursor_index,
        })
    })
}

// オブジェクトパネルの一番上の行に、「テキストを追加」の右に並んで、「選択解除」のボタンがある。
#[test]
fn deselect_button_is_right_of_the_add_text_button_at_the_top_of_the_panel() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    let add_text = button(&runner, ADD_TEXT).area;
    let deselect = button(&runner, DESELECT).area;
    assert!(
        add_text.right() <= deselect.left,
        "{add_text:?} {deselect:?}"
    );
    assert_eq!(add_text.center().1, deselect.center().1);
    assert!(deselect.right() <= 1024., "{deselect:?}");
}

// 「選択解除」は、オブジェクトを選択している間だけ押せる。何も選択していないときは、押せない形で表示される。
#[test]
fn deselect_button_is_enabled_only_while_an_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    assert!(!button(&runner, DESELECT).is_enabled);

    drop_image(&mut runner, &dir);

    assert!(button(&runner, DESELECT).is_enabled);
}

// 画像を選択しているときに「選択解除」を押すと、選択の枠が消え、パネルの項目も選択の表示でなくなる。ボタンは、押せない形に戻る。
#[test]
fn deselect_button_clears_the_selection_of_an_image() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    drop_image(&mut runner, &dir);
    assert_eq!(frame_areas(&runner).len(), 1);

    press_deselect(&mut runner);

    assert!(frame_areas(&runner).is_empty());
    assert!(!button(&runner, DESELECT).is_enabled);
}

// テキストオブジェクトの変換中に「選択解除」を押すと、変換中の文字は確定されずに消え、カーソルも、ツールバーのフォントサイズの欄も消える。
#[test]
fn deselect_button_drops_the_composition_and_hides_the_text_fields() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let typed = shown_texts(&runner)[0].characters.clone();
    compose(&mut runner, "あ");

    press_deselect(&mut runner);

    let texts = shown_texts(&runner);
    assert_eq!(texts[0].characters, typed);
    assert_eq!(texts[0].cursor, None);
    assert!(frame_areas(&runner).is_empty());
    assert!(label_area(&runner, |text| text == "px").is_none());
}

// 「選択解除」を2回、描き直す前にまとめて押しても、止まらずに選択が外れる。
#[test]
fn pressing_deselect_twice_before_a_redraw_does_not_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    drop_image(&mut runner, &dir);
    let (x, y) = button(&runner, DESELECT).area.center();
    let cursor = (f64::from(x), f64::from(y));

    for _ in 0..2 {
        for name in [MouseEventName::MouseDown, MouseEventName::MouseUp] {
            runner.send_event(PlatformEvent::Mouse {
                name,
                cursor: cursor.into(),
                button: Some(MouseButton::Left),
            });
        }
    }
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    assert!(frame_areas(&runner).is_empty());
}
