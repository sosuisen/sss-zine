use std::path::PathBuf;

use freya_testing::prelude::*;
use image::RgbaImage;
use tempfile::TempDir;

use super::format_dialog::close_dialog;
use super::object_opacity::zine;
use super::opening::press_open;
use super::saving::FakeDialog;
use super::selection::click_item;
use super::sheet_view::{sheet_area, show_sheet_with_dialogs};

const JAPANESE: &str =
    "きょうはがっこうでしゅくだいをだしたよ。ロケットがとんでいったー、とおもったら「おちた」。";

fn opened(dir: &TempDir, extra: &str) -> TestingRunner {
    let object = format!(
        r##"{{"type": "text", "x": 150, "y": 40, "width": 300, "height": 300, "font_size": 32, "text": "{JAPANESE}"{extra}}}"##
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
    let mut runner = opened(&dir, extra);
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
    let left = added.iter().min().copied().unwrap_or(0);
    let right = added.iter().max().copied().unwrap_or(0);
    assert!(right - left <= 2, "{extra}: {left} {right}");
}

// 横書きのテキストを選んでも、字は1つも動かない。画面に増えるのは、キャレットだけである。枠のハンドルが重なる所は、比べない。キャレットがそこに入るときは、何も増えない。小さいかなや句読点が行の頭に来る文でも、文字の間隔を空けた中央揃えでも、両端揃えでも、句読点の空きを詰める全角のフォントでも同じである。
#[test]
fn selecting_a_horizontal_text_moves_no_character() {
    assert_only_a_caret_is_added("");
    assert_only_a_caret_is_added(r#", "letter_spacing": 10, "align": "center""#);
    assert_only_a_caret_is_added(r#", "align": "justify""#);
    assert_only_a_caret_is_added(r#", "font_family": "Yu Mincho""#);
}
