use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::language::{in_each_language, tr};
use super::leaving::label_areas;
use super::selection::frame_areas;
use super::sheet_view::{
    Area, area_of, drop_files, label_area, plain_png, show_sheet, show_sheet_at_display_scale,
    toolbar_area,
};
use super::text::{add_sample_text, labelled_areas};
use super::typing::{compose, shown_texts};
use super::vertical_text::vertical_file;
use super::waiting::settle;
use super::{object_opacity::opened, saving::FakeDialog};

const DESELECT: &str = "選択解除";
const OPTIONS: &str = "オプション";
const DUPLICATE: &str = "複製";
const OBJECTS: &str = "オブジェクト";
const PANEL: &str = "オブジェクトパネル";
const TEXT_OBJECT: &str = "テキストのオブジェクト";
const RED: [u8; 3] = [255, 0, 0];

pub(super) struct ButtonState {
    pub(super) area: Area,
    pub(super) is_enabled: bool,
}

pub(super) fn button(runner: &TestingRunner, text: &str) -> ButtonState {
    let (x, y) = label_area(runner, |label| label == text)
        .unwrap_or_else(|| panic!("missing the button: {text}"))
        .center();
    runner
        .find(|node, element| {
            let accessibility = element.accessibility();
            let area = area_of(&node);
            let contains = area.contains((x, y));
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
    settle(runner);
}

fn drop_image(runner: &mut TestingRunner, dir: &TempDir) {
    drop_files(
        runner,
        &[plain_png(dir.path(), "sample.png", 20, RED)],
        (100., 100.),
    );
}

// オブジェクトパネルのいちばん上の行では、左から、「オブジェクト」のラベル、「オプション」、「複製」、「選択解除」のボタンが、同じ行に並ぶ。4つは重ならず、最小の窓でも、パネルの中に収まる。日本語でも英語でも同じである。
#[test]
fn top_row_of_the_panel_holds_the_label_and_the_three_buttons_in_each_language() {
    in_each_language(check_the_top_row_of_the_panel);
}

fn check_the_top_row_of_the_panel() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), sss_zine_ui::MIN_WINDOW_SIZE, (600, 400));

    let panel = labelled_areas(&runner, tr(PANEL, "Object panel"))[0];
    let title =
        label_area(&runner, |text| text == tr(OBJECTS, "Objects")).expect("missing the label");
    let options = button(&runner, tr(OPTIONS, "Options")).area;
    let duplicate = button(&runner, tr(DUPLICATE, "Duplicate")).area;
    let deselect = button(&runner, tr(DESELECT, "Deselect")).area;
    let empty = label_area(&runner, |text| {
        text == tr("オブジェクトはありません", "No objects")
    })
    .unwrap();
    assert!(panel.left <= title.left, "{title:?} {panel:?}");
    assert!(
        title.left - panel.left < deselect.width,
        "{title:?} {panel:?}"
    );
    let row = [title, options, duplicate, deselect];
    for pair in row.windows(2) {
        let (left, right) = (pair[0], pair[1]);
        assert!(left.right() <= right.left, "{left:?} {right:?}");
        assert!(
            right.left - left.right() < right.width,
            "{left:?} {right:?}"
        );
    }
    assert!(deselect.right() <= panel.right(), "{deselect:?} {panel:?}");
    for button in [options, duplicate, deselect] {
        assert!(button.top <= title.center().1 && title.center().1 <= button.bottom());
        assert!(panel.top <= button.top && button.bottom() <= empty.top);
    }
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

// テキストオブジェクトの変換中に「選択解除」を押すと、変換中の文字は確定されずに消え、カーソルも、書式のダイアログのフォントサイズの欄も消える。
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
    let toolbar = toolbar_area(&runner);
    let units_outside_the_toolbar = label_areas(&runner, "px")
        .into_iter()
        .filter(|area| !toolbar.contains(area.center()))
        .count();
    assert_eq!(units_outside_the_toolbar, 0);
}

// 「選択解除」を2回、描き直す前にまとめて押しても、止まらずに選択が外れる。
#[test]
fn pressing_deselect_twice_before_a_redraw_does_not_panic() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    drop_image(&mut runner, &dir);
    let (x, y) = button(&runner, DESELECT).area.center();
    let cursor = (f64::from(x), f64::from(y));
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

    assert!(frame_areas(&runner).is_empty());
}

fn text_roles_and_values(runner: &TestingRunner) -> Vec<(AccessibilityRole, Option<String>)> {
    runner.find_many(|_, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.label() == Some(TEXT_OBJECT)).then(|| {
            let mut builder = accessibility.builder.clone();
            element.finish_accessibility(&mut builder);
            (builder.role(), builder.value().map(str::to_owned))
        })
    })
}

fn paragraph_of(text: &str) -> (AccessibilityRole, Option<String>) {
    (AccessibilityRole::Paragraph, Some(text.to_owned()))
}

// 選択を外した横書きのテキストは、読み上げに、段落として、その文字を値として伝える。
#[test]
fn deselected_text_tells_its_characters_to_a_screen_reader() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);

    press_deselect(&mut runner);

    assert_eq!(text_roles_and_values(&runner), [paragraph_of("テキスト")]);
}

// 選択していない縦書きのテキストも、横書きと同じに、読み上げに、段落として、その文字を値として伝える。
#[test]
fn vertical_text_tells_its_characters_to_a_screen_reader_as_a_paragraph() {
    let dir = TempDir::new().unwrap();
    let file = vertical_file(&dir, "縦書き", "");

    let runner = opened(&dir, file, &FakeDialog::default());

    assert_eq!(text_roles_and_values(&runner), [paragraph_of("縦書き")]);
}

// 画面の倍率が2でも、選択を外した横書きのテキストの高さは、選択していたときの高さと同じである。
#[test]
fn deselected_text_keeps_its_height_on_a_scaled_display() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_at_display_scale(dir.path(), (2048., 1536.), (600, 400), 2.);
    add_sample_text(&mut runner);
    let selected = labelled_areas(&runner, TEXT_OBJECT)[0].height;

    press_deselect(&mut runner);

    let deselected = labelled_areas(&runner, TEXT_OBJECT)[0].height;
    assert!(
        (deselected - selected).abs() <= selected * 0.1,
        "{deselected} {selected}"
    );
}
