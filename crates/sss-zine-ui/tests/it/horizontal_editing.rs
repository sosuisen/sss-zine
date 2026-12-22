use std::{collections::HashSet, path::PathBuf};

use freya::prelude::*;
use freya_testing::prelude::*;
use image::RgbaImage;
use tempfile::TempDir;

use super::format_dialog::close_dialog;
use super::object_opacity::{rendered, zine};
use super::opening::press_open;
use super::saving::FakeDialog;
use super::selection::{click_item, show_caret};
use super::sheet_view::{Area, area_of, sheet_area, show_sheet_with_dialogs};
use super::text::{click, text_areas};
use super::typing::{compose_with_focus, press, shown_text_objects, shown_texts};
use super::vertical_editing::{paper_red, weighted_center};
use super::vertical_text::press_with_shift;

const JAPANESE: &str =
    "きょうはがっこうでしゅくだいをだしたよ。ロケットがとんでいったー、とおもったら「おちた」。";

fn opened(dir: &TempDir, text: &str, extra: &str) -> TestingRunner {
    opened_on_display(dir, text, extra, 1.)
}

fn opened_on_display(dir: &TempDir, text: &str, extra: &str, display: f32) -> TestingRunner {
    let object = format!(
        r##"{{"type": "text", "x": 150, "y": 40, "width": 300, "height": 300, "font_size": 32, "text": "{text}"{extra}}}"##
    );
    let file: PathBuf = zine(dir.path(), "", &[object], &[]);
    let dialog = FakeDialog::opening(file);
    let mut runner = show_sheet_with_dialogs(
        dir.path(),
        (1024. * display, 768. * display),
        (600, 400),
        f64::from(display),
        dialog.dialogs(),
    );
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

const PUSHED_OUT: &str = "あいうえおかきくけっこさしすせそ";

fn assert_only_a_caret_is_added(text: &str, extra: &str) {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, text, extra);
    let before = dark_pixels(&sheet_picture(&mut runner));

    click_item(&mut runner, 0);
    close_dialog(&mut runner);
    show_caret(&mut runner);
    let after = dark_pixels(&sheet_picture(&mut runner));

    assert!(before.len() > 500, "{extra}: {}", before.len());
    let moved = before.iter().filter(|at| !after.contains(at)).count();
    assert_eq!(moved, 0, "{extra}: the ink of {moved} pixels moved");
    let is_vertical = extra.contains("vertical-rl");
    let added: Vec<u32> = after
        .iter()
        .filter(|at| !before.contains(at))
        .map(|at| if is_vertical { at.1 } else { at.0 })
        .collect();
    let near = added.iter().min().expect("the caret is drawn");
    let far = added.iter().max().expect("the caret is drawn");
    assert!(far - near <= 2, "{extra}: {near} {far}");
}

// 横書きのテキストを選んでも、字は1つも動かない。画面に増えるのは、キャレットだけである。枠のハンドルが重なる所は、比べない。キャレットが描かれないときも、失敗である。小さいかなや句読点が行の頭に来る文でも、文字の間隔を空けた中央揃えでも、均等配置でも同じである。追い出しで短くなった行のある文でも、その行を均等配置で広げたときでも同じである。キャレットが枠の右のハンドルに重ならないように、文の最後に、1字だけの行を足す。句読点の空きを詰めた行は、画面のテストではフォントを決められないので、描画のクレートのテストが、字の箱で確かめる。
#[test]
fn selecting_a_horizontal_text_moves_no_character() {
    let japanese = format!("{JAPANESE}\\nあ");
    let pushed_out = format!("{PUSHED_OUT}\\nあ");

    assert_only_a_caret_is_added(&japanese, "");
    assert_only_a_caret_is_added(&japanese, r#", "letter_spacing": 10, "align": "center""#);
    assert_only_a_caret_is_added(&japanese, r#", "align": "justify""#);
    assert_only_a_caret_is_added(&pushed_out, "");
    assert_only_a_caret_is_added(&pushed_out, r#", "align": "justify""#);
}

// 縦書きのテキストを選んでも、字は1つも動かない。画面に増えるのは、列を横切るキャレットの棒だけである。均等配置でも、文字の間隔を空けた中央揃えでも、追い出しで短くなった列のある文でも同じである。キャレットが枠の下のハンドルに重ならないように、文の最後に、1字だけの列を足す。
#[test]
fn selecting_a_vertical_text_moves_no_character() {
    let vertical = |extra: &str| format!(r#", "writing_mode": "vertical-rl"{extra}"#);
    let japanese = format!("{JAPANESE}\\nあ");
    let pushed_out = format!("{PUSHED_OUT}\\nあ");

    assert_only_a_caret_is_added(&japanese, &vertical(""));
    assert_only_a_caret_is_added(&japanese, &vertical(r#", "align": "justify""#));
    assert_only_a_caret_is_added(
        &japanese,
        &vertical(r#", "letter_spacing": 20, "align": "center""#),
    );
    assert_only_a_caret_is_added(&pushed_out, &vertical(r#", "align": "justify""#));
}

fn editing(dir: &TempDir, text: &str) -> TestingRunner {
    editing_on_display(dir, text, 1.)
}

fn editing_on_display(dir: &TempDir, text: &str, display: f32) -> TestingRunner {
    let mut runner = opened_on_display(dir, text, "", display);
    click_item(&mut runner, 0);
    close_dialog(&mut runner);
    show_caret(&mut runner);
    runner
}

fn caret(runner: &TestingRunner) -> usize {
    shown_texts(runner)[0].cursor.expect("missing the caret")
}

fn caret_after(runner: &mut TestingRunner, key: NamedKey) -> usize {
    press(runner, key);
    caret(runner)
}

// 横書きのテキストで上と下のキーを押すと、キャレットは、前の行と次の行の、同じ横の位置へ動く。短い行では、その行の末尾に止まるが、横の位置は覚えていて、次の長い行では元の位置に戻る。最初の行で上を押すとテキストの先頭へ、最後の行で下を押すとテキストの末尾へ動く。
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

    assert_eq!(up, [7, 4, 0]);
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

// 上下のキーが覚えた横の位置は、クリックでキャレットを置くと、その位置に変わる。行の末尾から上を押したあとで、最初の行の頭をクリックして下を2回押すと、キャレットは行の頭を動く。
#[test]
fn click_between_the_line_keys_sets_the_remembered_place_again() {
    let dir = TempDir::new().unwrap();
    let mut runner = editing(&dir, "aaaa\\naa\\naaaa");
    assert_eq!(caret_after(&mut runner, NamedKey::ArrowUp), 7);
    let area = text_areas(&runner)[0];

    click(&mut runner, (area.left + 2., area.top + 5.));
    assert_eq!(caret(&runner), 0);
    let moved = [
        caret_after(&mut runner, NamedKey::ArrowDown),
        caret_after(&mut runner, NamedKey::ArrowDown),
    ];

    assert_eq!(moved, [5, 8]);
}

fn highlights(runner: &TestingRunner) -> Vec<(usize, usize)> {
    shown_texts(runner)[0].highlights.clone()
}

// 字を選んでいるときに、Shiftなしで上のキーを押すと、選択が外れ、キャレットは、選択の動く側の端から1行上へ動く。そのあとShiftと上のキーを押すと、新しいキャレットの位置から選択が広がる。
#[test]
fn line_key_with_a_selection_drops_it_and_moves_from_its_moving_end() {
    let dir = TempDir::new().unwrap();
    let mut runner = editing(&dir, "aaaa\\naaaa\\naaaa");
    press_with_shift(&mut runner, NamedKey::ArrowLeft);
    press_with_shift(&mut runner, NamedKey::ArrowLeft);
    assert_eq!(highlights(&runner), [(12, 14)]);

    assert_eq!(caret_after(&mut runner, NamedKey::ArrowUp), 7);
    assert_eq!(highlights(&runner), []);

    press_with_shift(&mut runner, NamedKey::ArrowUp);
    assert_eq!(highlights(&runner), [(2, 7)]);
}

// 字を選んでいるときに、Shiftなしで右のキーを押すと、キャレットは選択の終わりへ動き、左のキーを押すと、選択の始まりへ動く。どちらも、選択は外れる。
#[test]
fn left_and_right_keys_with_a_selection_go_to_its_ends() {
    let dir = TempDir::new().unwrap();
    let mut runner = editing(&dir, "aaaa\\naaaa\\naaaa");
    press_with_shift(&mut runner, NamedKey::ArrowLeft);
    press_with_shift(&mut runner, NamedKey::ArrowLeft);

    assert_eq!(caret_after(&mut runner, NamedKey::ArrowRight), 14);
    assert_eq!(highlights(&runner), []);

    press_with_shift(&mut runner, NamedKey::ArrowLeft);
    press_with_shift(&mut runner, NamedKey::ArrowLeft);
    press_with_shift(&mut runner, NamedKey::ArrowRight);
    assert_eq!(highlights(&runner), [(13, 14)]);
    assert_eq!(caret_after(&mut runner, NamedKey::ArrowLeft), 13);
    assert_eq!(highlights(&runner), []);
}

fn has_a_caret_bar(runner: &mut TestingRunner) -> bool {
    let picture = sheet_picture(runner);
    let is_dark = |x: u32, y: u32| {
        !is_under_a_handle(x, y)
            && picture.get_pixel(x, y).0[..3]
                .iter()
                .all(|&channel| channel < 100)
    };
    (0..picture.width())
        .any(|x| (0..picture.height() - 24).any(|top| (top..top + 24).all(|y| is_dark(x, y))))
}

// 字を選んでいる間は、キャレットの棒を描かない。選択が外れると、また描く。
#[test]
fn caret_bar_is_hidden_while_characters_are_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = editing(&dir, "aaaa");
    assert!(has_a_caret_bar(&mut runner));

    press_with_shift(&mut runner, NamedKey::ArrowLeft);
    assert_eq!(highlights(&runner), [(3, 4)]);
    assert!(!has_a_caret_bar(&mut runner));

    press(&mut runner, NamedKey::ArrowLeft);
    assert_eq!(highlights(&runner), []);
    assert!(has_a_caret_bar(&mut runner));
}

fn dark_points(runner: &mut TestingRunner) -> HashSet<(u32, u32)> {
    rendered(runner)
        .enumerate_pixels()
        .filter(|(_, _, pixel)| pixel.0.iter().all(|&channel| channel < 100))
        .map(|(x, y, _)| (x, y))
        .collect()
}

fn input_area(runner: &TestingRunner) -> Area {
    runner.find_many(|node, element| {
        (element.accessibility().builder.role() == AccessibilityRole::MultilineTextInput)
            .then(|| area_of(&node))
    })[0]
}

// 画面の倍率が1.5でも、IMEの候補の位置になる入力の部品は、キャレットの棒の位置に、棒の高さで置かれる。キャレットが3行目の末尾にあるときに確かめる。
#[test]
fn input_part_for_the_ime_sits_on_the_caret_bar_on_a_scaled_display() {
    let dir = TempDir::new().unwrap();
    let mut runner = editing_on_display(&dir, "aaaa\\naa\\naaaa", 1.5);
    assert_eq!(caret(&runner), 12);
    let text = text_areas(&runner)[0];
    let input = input_area(&runner);
    let with_the_bar = dark_points(&mut runner);

    press(&mut runner, NamedKey::Home);
    let without_the_bar = dark_points(&mut runner);

    let bar: Vec<&(u32, u32)> = with_the_bar.difference(&without_the_bar).collect();
    let left = bar.iter().map(|at| at.0).min().expect("no caret bar") as f32;
    let top = bar.iter().map(|at| at.1).min().expect("no caret bar") as f32;
    let bottom = bar.iter().map(|at| at.1).max().expect("no caret bar") as f32 + 1.;
    assert!(left > text.left + 50., "{left} {text:?}");
    assert!(top > text.top + 50., "{top} {text:?}");
    assert!((input.left - left).abs() <= 2., "{input:?} {left}");
    assert!((input.top - top).abs() <= 2., "{input:?} {top}");
    assert!(
        (input.height - (bottom - top)).abs() <= 2.,
        "{input:?} {top} {bottom}"
    );
}

fn line_thicknesses(runner: &mut TestingRunner, characters: &[(usize, usize)]) -> Vec<f32> {
    let area = text_areas(runner)[0];
    let picture = rendered(runner);
    let paper = paper_red(runner, &picture);
    characters
        .iter()
        .map(|&ends| {
            let (left, top, right, _) = shown_text_objects(runner, |shown| {
                shown.layout().geometry().underlines(ends)[0]
            })[0];
            let from = (area.left + (left + right) / 2., area.top + top - 3.);
            weighted_center(&picture, paper, from, (0, 1), 7).0
        })
        .collect()
}

fn assert_thicknesses(actual: &[f32], expected: &[f32]) {
    let is_near = actual.len() == expected.len()
        && actual
            .iter()
            .zip(expected)
            .all(|(actual, expected)| (actual - expected).abs() <= 0.2);
    assert!(is_near, "{actual:?} {expected:?}");
}

// 横書きの変換中の字のうち、注目している文節の下線は2px、残りの下線は1pxの太さで引かれる。文節の前に、UTF-16で2つに数える絵文字があっても、文節の位置はずれない。
#[test]
fn underline_of_the_focused_clause_is_thick_and_the_rest_is_thin() {
    let dir = TempDir::new().unwrap();
    let mut runner = editing(&dir, "あ");

    compose_with_focus(&mut runner, "😀・・・", Some((7, 10)));

    let lines = line_thicknesses(&mut runner, &[(3, 4), (4, 5), (5, 6)]);
    assert_thicknesses(&lines, &[1., 2., 1.]);
}

// IMEが、注目している文節の代わりに、両端が同じカーソルの位置だけを送るときは、変換中の字の全体に、1pxの細い下線が引かれる。前の文節の太い下線は残らない。
#[test]
fn underline_is_thin_when_the_ime_sends_only_a_caret() {
    let dir = TempDir::new().unwrap();
    let mut runner = editing(&dir, "あ");
    compose_with_focus(&mut runner, "・・・", Some((3, 6)));

    compose_with_focus(&mut runner, "・・・", Some((3, 3)));

    let lines = line_thicknesses(&mut runner, &[(1, 2), (2, 3), (3, 4)]);
    assert_thicknesses(&lines, &[1., 1., 1.]);
}

// IMEが送った文節の端が、変換中の字の外か、字の途中にあるときは、文節がないものとして、全体に1pxの細い下線が引かれる。
#[test]
fn underline_is_thin_when_an_end_of_the_focused_clause_is_not_a_place_between_characters() {
    let dir = TempDir::new().unwrap();
    let mut runner = editing(&dir, "あ");

    for focus in [(3, 100), (100, 200), (3, 7), (1, 6)] {
        compose_with_focus(&mut runner, "・・・", Some((3, 6)));
        compose_with_focus(&mut runner, "・・・", Some(focus));

        let lines = line_thicknesses(&mut runner, &[(1, 2), (2, 3), (3, 4)]);
        assert_thicknesses(&lines, &[1., 1., 1.]);
    }
}

// 次行（NEL、U+0085）も、改行と同じに行を分ける。末尾から上のキーで前の行へ動き、そこでのEndは、NELの前で止まる。
#[test]
fn next_line_character_breaks_a_line_for_the_caret() {
    let dir = TempDir::new().unwrap();
    let mut runner = editing(&dir, "aaaa\\u0085aa");

    assert_eq!(caret_after(&mut runner, NamedKey::ArrowUp), 2);
    assert_eq!(caret_after(&mut runner, NamedKey::End), 4);
    assert_eq!(caret_after(&mut runner, NamedKey::ArrowDown), 7);
}
