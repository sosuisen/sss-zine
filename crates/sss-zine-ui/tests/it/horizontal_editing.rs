use std::path::PathBuf;

use freya::prelude::*;
use freya_testing::prelude::*;
use image::RgbaImage;
use tempfile::TempDir;

use super::format_dialog::close_dialog;
use super::object_opacity::zine;
use super::opening::press_open;
use super::saving::FakeDialog;
use super::selection::click_item;
use super::sheet_view::{sheet_area, show_sheet_with_dialogs};
use super::text::{click, text_areas};
use super::typing::{press, shown_texts};

const JAPANESE: &str =
    "きょうはがっこうでしゅくだいをだしたよ。ロケットがとんでいったー、とおもったら「おちた」。";

fn opened(dir: &TempDir, text: &str, extra: &str) -> TestingRunner {
    let object = format!(
        r##"{{"type": "text", "x": 150, "y": 40, "width": 300, "height": 300, "font_size": 32, "text": "{text}"{extra}}}"##
    );
    let file: PathBuf = zine(dir.path(), "", &[object], &[]);
    let dialog = FakeDialog::opening(file);
    let mut runner =
        show_sheet_with_dialogs(dir.path(), (1024., 768.), (600, 400), 1., dialog.dialogs());
    press_open(&mut runner);
    runner.sync_and_update();
    runner
}

fn sheet_picture(runner: &mut TestingRunner) -> RgbaImage {
    let sheet = sheet_area(runner);
    image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .crop_imm(
            sheet.left as u32,
            sheet.top as u32,
            sheet.width as u32,
            sheet.height as u32,
        )
        .to_rgba8()
}

const HANDLE_REACH: u32 = 6;
const FRAME: (u32, u32, u32, u32) = (150, 40, 450, 340);

fn is_under_a_handle(x: u32, y: u32) -> bool {
    let (left, top, right, bottom) = FRAME;
    [left, right]
        .iter()
        .any(|edge| x.abs_diff(*edge) <= HANDLE_REACH)
        || [top, bottom]
            .iter()
            .any(|edge| y.abs_diff(*edge) <= HANDLE_REACH)
}

fn dark_pixels(picture: &RgbaImage) -> Vec<(u32, u32)> {
    picture
        .enumerate_pixels()
        .filter(|(x, y, _)| !is_under_a_handle(*x, *y))
        .filter(|(_, _, pixel)| pixel.0[..3].iter().all(|&channel| channel < 100))
        .map(|(x, y, _)| (x, y))
        .collect()
}

fn assert_only_a_caret_is_added(extra: &str) {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, JAPANESE, extra);
    let before = dark_pixels(&sheet_picture(&mut runner));

    click_item(&mut runner, 0);
    close_dialog(&mut runner);
    let after = dark_pixels(&sheet_picture(&mut runner));

    assert!(before.len() > 500, "{extra}: {}", before.len());
    let moved = before.iter().filter(|at| !after.contains(at)).count();
    assert_eq!(moved, 0, "{extra}: the ink of {moved} pixels moved");
    let added: Vec<u32> = after
        .iter()
        .filter(|at| !before.contains(at))
        .map(|at| at.0)
        .collect();
    let left = added.iter().min().expect("the caret is drawn");
    let right = added.iter().max().expect("the caret is drawn");
    assert!(right - left <= 2, "{extra}: {left} {right}");
}

// 横書きのテキストを選んでも、字は1つも動かない。画面に増えるのは、キャレットだけである。枠のハンドルが重なる所は、比べない。キャレットが描かれないときも、失敗である。小さいかなや句読点が行の頭に来る文でも、文字の間隔を空けた中央揃えでも、両端揃えでも同じである。句読点の空きを詰めた行は、画面のテストではフォントを決められないので、描画のクレートのテストが、字の箱で確かめる。
#[test]
fn selecting_a_horizontal_text_moves_no_character() {
    assert_only_a_caret_is_added("");
    assert_only_a_caret_is_added(r#", "letter_spacing": 10, "align": "center""#);
    assert_only_a_caret_is_added(r#", "align": "justify""#);
}

fn editing(dir: &TempDir, text: &str) -> TestingRunner {
    let mut runner = opened(dir, text, "");
    click_item(&mut runner, 0);
    close_dialog(&mut runner);
    runner
}

fn caret(runner: &TestingRunner) -> usize {
    shown_texts(runner)[0].cursor.expect("missing the caret")
}

fn caret_after(runner: &mut TestingRunner, key: NamedKey) -> usize {
    press(runner, key);
    caret(runner)
}

// 横書きのテキストで上と下のキーを押すと、キャレットは、前の行と次の行の、同じ横の位置へ動く。短い行では、その行の末尾に止まる。最初の行で上を押すとテキストの先頭へ、最後の行で下を押すとテキストの末尾へ動く。
#[test]
fn up_and_down_keys_move_the_caret_to_the_same_place_of_the_next_line() {
    let dir = TempDir::new().unwrap();
    let mut runner = editing(&dir, "aaaa\\naa\\naaaa");

    assert_eq!(caret(&runner), 12);
    let up: Vec<usize> = (0..3)
        .map(|_| caret_after(&mut runner, NamedKey::ArrowUp))
        .collect();
    let down: Vec<usize> = (0..3)
        .map(|_| caret_after(&mut runner, NamedKey::ArrowDown))
        .collect();

    assert_eq!(up, [7, 2, 0]);
    assert_eq!(down, [5, 8, 12]);
}

// 幅で折り返した行でEndを押すと、キャレットは、次の行の頭ではなく、その行の末尾にある。そこからのHomeは、その行の頭へ動かす。そこからの下と上のキーは、次の行と前の行の末尾へ動かし、そこからのHomeも、その行の頭へ動かす。
#[test]
fn caret_at_the_end_of_a_wrapped_line_belongs_to_that_line() {
    let dir = TempDir::new().unwrap();
    let mut runner = editing(&dir, &"あ".repeat(30));
    let area = text_areas(&runner)[0];
    click(&mut runner, (area.left + 2., area.top + 5.));
    assert_eq!(caret(&runner), 0);

    let end = caret_after(&mut runner, NamedKey::End);
    assert!((1..15).contains(&end), "{end}");
    assert_eq!(caret_after(&mut runner, NamedKey::Home), 0);

    press(&mut runner, NamedKey::End);
    assert_eq!(caret_after(&mut runner, NamedKey::ArrowDown), end * 2);
    assert_eq!(caret_after(&mut runner, NamedKey::Home), end);

    press(&mut runner, NamedKey::End);
    assert_eq!(caret_after(&mut runner, NamedKey::ArrowUp), end);
    assert_eq!(caret_after(&mut runner, NamedKey::Home), 0);
}
