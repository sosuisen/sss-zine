use std::{
    collections::HashMap,
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

use image::{DynamicImage, ImageFormat, RgbImage};
use tempfile::TempDir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use freya::prelude::*;
use freya_testing::prelude::*;

use super::dragging::drag;
use super::exporting::export;
use super::language::tr;
use super::leaving::press_discard;
use super::saving::{FakeDialog, show};
use super::selection::{click_item, frame_areas, show_caret};
use super::sheet_view::{image_areas, label_area, painted_color, sheet_area};
use super::text::{click, labelled_areas};
use super::typing::{ShownText, compose, press, shown_texts, type_characters};
use super::zooming::press_with_shortcut_key;

pub(super) type Color = [u8; 3];

pub(super) const BACK: Color = [200, 100, 50];
pub(super) const LOWER: Color = [120, 220, 200];
pub(super) const UPPER: Color = [100, 200, 255];
pub(super) const BACKGROUND_IMAGE: Color = [40, 60, 160];
const SHADOW: Color = [0, 0, 255];
const FRAME_COLOR: Color = [0, 120, 255];
const OPEN: &str = "開く";
pub(super) const THUMBNAIL: &str = "サムネイル";
// The sheet is 600x400. The lower image covers x 100..300 and y 100..350. The upper object
// covers x 150..450 and y 150..270, so its left part is over the lower image and its right
// part is over the sheet.
pub(super) const OVER_LOWER: (u32, u32, u32, u32) = (155, 155, 295, 265);
pub(super) const OVER_BACK: (u32, u32, u32, u32) = (305, 155, 445, 265);

#[derive(Clone, Copy, Debug)]
pub(super) enum Kind {
    Image,
    Drawing,
    Text,
}

pub(super) const KINDS: [Kind; 3] = [Kind::Image, Kind::Drawing, Kind::Text];

pub(super) fn mix(top: Color, under: Color, alpha: f32) -> Color {
    [0, 1, 2]
        .map(|i| (f32::from(top[i]) * alpha + f32::from(under[i]) * (1. - alpha)).round() as u8)
}

pub(super) fn near(actual: Color, expected: Color) -> bool {
    (0..3).all(|i| (i32::from(actual[i]) - i32::from(expected[i])).abs() <= 2)
}

pub(super) fn assert_near_color(actual: Color, expected: Color, case: &str) {
    assert!(
        near(actual, expected),
        "{case}: {actual:?} is not {expected:?}"
    );
}

fn hex(color: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2])
}

pub(super) fn png_bytes(color: Color) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(8, 8, image::Rgba([color[0], color[1], color[2], 255]))
        .write_to(&mut bytes, ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

pub(super) fn zine(
    dir: &Path,
    sheet_extra: &str,
    objects: &[String],
    files: &[(&str, Vec<u8>)],
) -> PathBuf {
    let manifest = format!(
        r#"{{"version": 1, "sheet": {{"width": 600, "height": 400, "background": "{}"{sheet_extra}}}, "objects": [{}]}}"#,
        hex(BACK),
        objects.join(",")
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    for (name, bytes) in files {
        zip.start_file(*name, options).unwrap();
        zip.write_all(bytes).unwrap();
    }
    let path = dir.join("sample.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn lower_image() -> String {
    r#"{"type": "image", "x": 100, "y": 100, "width": 200, "height": 250, "file": "images/1.png", "name": "lower.png"}"#.to_owned()
}

fn upper(kind: Kind, opacity: u32) -> (String, Option<(&'static str, Vec<u8>)>) {
    upper_with(kind, &format!(r#""opacity": {opacity}"#))
}

pub(super) fn upper_with(kind: Kind, look: &str) -> (String, Option<(&'static str, Vec<u8>)>) {
    match kind {
        Kind::Image => (
            format!(
                r#"{{"type": "image", "x": 150, "y": 150, "width": 300, "height": 120, "file": "images/2.png", "name": "upper.png", {look}}}"#
            ),
            Some(("images/2.png", png_bytes(UPPER))),
        ),
        Kind::Drawing => (
            format!(
                r#"{{"type": "drawing", "x": 150, "y": 150, "width": 300, "height": 120, "plugin": "shapes/sample.wasm", "plugin_version": 1, "arguments": [], "file": "drawings/1.svg", {look}}}"#
            ),
            Some((
                "drawings/1.svg",
                format!(
                    r##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10" viewBox="0 0 10 10"><rect width="10" height="10" fill="{}"/></svg>"##,
                    hex(UPPER)
                )
                .into_bytes(),
            )),
        ),
        Kind::Text => (
            format!(
                r#"{{"type": "text", "x": 150, "y": 150, "width": 300, "height": 120, "font_size": 96, "bold": true, "color": "{}", "text": "HHHH", {look}}}"#,
                hex(UPPER)
            ),
            None,
        ),
    }
}

pub(super) fn file_with(dir: &Path, kind: Kind, opacity: u32) -> PathBuf {
    file_with_look(dir, kind, &format!(r#""opacity": {opacity}"#))
}

pub(super) fn file_with_look(dir: &Path, kind: Kind, look: &str) -> PathBuf {
    let (object, file) = upper_with(kind, look);
    let mut files = vec![("images/1.png", png_bytes(LOWER))];
    files.extend(file);
    zine(dir, "", &[lower_image(), object], &files)
}

pub(super) fn opened(dir: &TempDir, file: PathBuf, dialog: &FakeDialog) -> TestingRunner {
    dialog.open(Some(file));
    let mut runner = show(dir, dialog);
    let open =
        label_area(&runner, |text| text == tr(OPEN, "Open")).expect("missing the open button");
    click(&mut runner, open.center());
    press_discard(&mut runner);
    runner.sync_and_update();
    runner.sync_and_update();
    runner
}

pub(super) fn rendered(runner: &mut TestingRunner) -> RgbImage {
    image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8()
}

pub(super) fn top_color(
    picture: &RgbImage,
    origin: (f32, f32),
    scale: f32,
    region: (u32, u32, u32, u32),
    under: Color,
) -> Option<Color> {
    let (left, top, right, bottom) = region;
    let mut counts: HashMap<Color, usize> = HashMap::new();
    for y in top..bottom {
        for x in left..right {
            let at = |value: u32, start: f32| (value as f32 * scale + start) as u32;
            let pixel = picture.get_pixel(at(x, origin.0), at(y, origin.1)).0;
            if !near(pixel, under) {
                *counts.entry(pixel).or_default() += 1;
            }
        }
    }
    counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map(|(color, _)| color)
}

pub(super) fn sheet_colors(runner: &mut TestingRunner, scale: f32) -> (Color, Color) {
    let sheet = sheet_area(runner);
    let picture = rendered(runner);
    let origin = (sheet.left, sheet.top);
    let over_lower =
        top_color(&picture, origin, scale, OVER_LOWER, LOWER).expect("nothing is painted");
    let over_back =
        top_color(&picture, origin, scale, OVER_BACK, BACK).expect("nothing is painted");
    (over_lower, over_back)
}

// 不透明度が50%のオブジェクトは、下のオブジェクトの上でも、台紙の背景の色の上でも、下の色と半分ずつ混ざって描かれる。画像、描画オブジェクト、テキストオブジェクトのどれも同じである。
#[test]
fn half_opaque_object_is_mixed_with_what_is_under_it_on_the_sheet() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let mut runner = opened(
            &dir,
            file_with(dir.path(), kind, 50),
            &FakeDialog::default(),
        );

        let (over_lower, over_back) = sheet_colors(&mut runner, 1.);

        assert_near_color(
            over_lower,
            mix(UPPER, LOWER, 0.5),
            &format!("{kind:?} over the lower"),
        );
        assert_near_color(
            over_back,
            mix(UPPER, BACK, 0.5),
            &format!("{kind:?} over the back"),
        );
    }
}

// 不透明度が100%のオブジェクトは、下の色と混ざらない。
#[test]
fn fully_opaque_object_hides_what_is_under_it() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let mut runner = opened(
            &dir,
            file_with(dir.path(), kind, 100),
            &FakeDialog::default(),
        );

        let (over_lower, over_back) = sheet_colors(&mut runner, 1.);

        assert_near_color(over_lower, UPPER, &format!("{kind:?} over the lower"));
        assert_near_color(over_back, UPPER, &format!("{kind:?} over the back"));
    }
}

// 台紙の表示の倍率が1でないときも、不透明度は同じに効く。125%で確かめる。
#[test]
fn opacity_works_on_a_zoomed_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(
        &dir,
        file_with(dir.path(), Kind::Image, 30),
        &FakeDialog::default(),
    );

    press_with_shortcut_key(&mut runner, "+");

    let (over_lower, over_back) = sheet_colors(&mut runner, 1.25);
    assert_near_color(over_lower, mix(UPPER, LOWER, 0.3), "over the lower");
    assert_near_color(over_back, mix(UPPER, BACK, 0.3), "over the back");
}

// 不透明度は、台紙の背景の画像の上でも、背景の画像と混ざって描かれる。
#[test]
fn half_opaque_object_is_mixed_with_the_background_image() {
    let dir = TempDir::new().unwrap();
    let (object, file) = upper(Kind::Image, 50);
    let path = zine(
        dir.path(),
        r#", "background_image": {"file": "images/background.png", "name": "back.png", "placement": "fit"}"#,
        &[object],
        &[
            ("images/background.png", png_bytes(BACKGROUND_IMAGE)),
            file.unwrap(),
        ],
    );
    let mut runner = opened(&dir, path, &FakeDialog::default());
    let sheet = sheet_area(&runner);
    let picture = rendered(&mut runner);

    let color = top_color(
        &picture,
        (sheet.left, sheet.top),
        1.,
        OVER_BACK,
        BACKGROUND_IMAGE,
    )
    .expect("nothing is painted");

    assert_near_color(
        color,
        mix(UPPER, BACKGROUND_IMAGE, 0.5),
        "over the background image",
    );
}

// 書き出したPNGでも、不透明度が50%のオブジェクトは、下の色と半分ずつ混ざる。画像、描画オブジェクト、テキストオブジェクトのどれも同じである。
#[test]
fn half_opaque_object_is_mixed_in_the_exported_png() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let dialog = FakeDialog::default();
        dialog.export(Some(dir.path().join("sample.png")));
        let mut runner = opened(&dir, file_with(dir.path(), kind, 50), &dialog);

        let picture = DynamicImage::ImageRgba8(export(&mut runner, &dir)).to_rgb8();

        let over_lower = top_color(&picture, (0., 0.), 1., OVER_LOWER, LOWER).expect("nothing");
        let over_back = top_color(&picture, (0., 0.), 1., OVER_BACK, BACK).expect("nothing");
        assert_near_color(
            over_lower,
            mix(UPPER, LOWER, 0.5),
            &format!("{kind:?} over the lower"),
        );
        assert_near_color(
            over_back,
            mix(UPPER, BACK, 0.5),
            &format!("{kind:?} over the back"),
        );
    }
}

fn text_with_shadow(dir: &Path) -> PathBuf {
    zine(
        dir,
        "",
        &[r##"{"type": "text", "x": 100, "y": 100, "width": 400, "height": 60, "font_size": 48, "bold": true, "color": "#000000", "shadow": true, "shadow_x": 0, "shadow_y": 100, "shadow_blur": 0, "shadow_color": "#0000ff", "text": "HHHH", "opacity": 50}"##.to_owned()],
        &[],
    )
}

// 不透明度が100%でないテキストオブジェクトでも、枠の外にはみ出す文字の影は切れずに描かれる。影は文字の真下に、フォントサイズの分だけずらす。
#[test]
fn shadow_outside_the_frame_of_a_half_opaque_text_is_not_cut() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(&dir, text_with_shadow(dir.path()), &FakeDialog::default());
    let sheet = sheet_area(&runner);
    let picture = rendered(&mut runner);
    let expected = mix(SHADOW, BACK, 0.5);

    let below_the_frame = (100..500)
        .flat_map(|x| (161..220).map(move |y| (x, y)))
        .filter(|&(x, y)| {
            let pixel = picture
                .get_pixel(
                    (sheet.left + x as f32) as u32,
                    (sheet.top + y as f32) as u32,
                )
                .0;
            near(pixel, expected)
        })
        .count();

    assert!(below_the_frame > 100, "{below_the_frame}");
}

// 書き出したPNGでも、不透明度が100%でないテキストオブジェクトの、枠の外の影は切れずに描かれる。
#[test]
fn shadow_outside_the_frame_of_a_half_opaque_text_is_not_cut_in_the_png() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    dialog.export(Some(dir.path().join("sample.png")));
    let mut runner = opened(&dir, text_with_shadow(dir.path()), &dialog);

    let picture = DynamicImage::ImageRgba8(export(&mut runner, &dir)).to_rgb8();

    let expected = mix(SHADOW, BACK, 0.5);
    let below_the_frame = (100..500)
        .flat_map(|x| (161..220).map(move |y| (x, y)))
        .filter(|&(x, y)| near(picture.get_pixel(x, y).0, expected))
        .count();
    assert!(below_the_frame > 100, "{below_the_frame}");
}

#[derive(Clone, Copy)]
enum Place {
    Sheet,
    Png,
}

fn picture_of_the_sheet(dir: &TempDir, object: String, place: Place) -> (RgbImage, (f32, f32)) {
    let path = zine(dir.path(), "", &[object], &[]);
    let dialog = FakeDialog::default();
    dialog.export(Some(dir.path().join("sample.png")));
    let mut runner = opened(dir, path, &dialog);
    match place {
        Place::Sheet => {
            let sheet = sheet_area(&runner);
            (rendered(&mut runner), (sheet.left, sheet.top))
        }
        Place::Png => (
            DynamicImage::ImageRgba8(export(&mut runner, dir)).to_rgb8(),
            (0., 0.),
        ),
    }
}

fn ink_rows(text: &str, opacity: u32, place: Place) -> (u32, u32) {
    let dir = TempDir::new().unwrap();
    let object = format!(
        r##"{{"type": "text", "x": 100, "y": 100, "width": 400, "height": 60, "font_size": 48, "italic": true, "color": "#000000", {text}, "opacity": {opacity}}}"##
    );
    let (picture, (left, top)) = picture_of_the_sheet(&dir, object, place);
    let rows: Vec<u32> = (0..400)
        .filter(|&y| {
            (0..600).any(|x| {
                let pixel = picture
                    .get_pixel((left + x as f32) as u32, (top + y as f32) as u32)
                    .0;
                (0..3).any(|i| (i32::from(pixel[i]) - i32::from(BACK[i])).abs() > 40)
            })
        })
        .collect();
    (rows[0], rows[rows.len() - 1])
}

fn assert_same_rows(text: &str, place: Place) {
    let (top, bottom) = ink_rows(text, 100, place);

    let (half_top, half_bottom) = ink_rows(text, 50, place);

    assert!(half_top <= top + 2, "{half_top} {top}");
    assert!(half_bottom + 2 >= bottom, "{half_bottom} {bottom}");
}

const SHORT_LINES: &str = r#""line_height": 50, "text": "Hgjq""#;
const OVERFLOWING_LINES: &str = r#""text": "H\nH\nH\nHgjq""#;

// 行の高さが50%で、字の上や下が枠の外にはみ出すテキストオブジェクトも、不透明度が50%のとき、100%のときと同じ高さまで描かれる。
#[test]
fn glyphs_outside_the_frame_of_a_half_opaque_text_are_not_cut() {
    assert_same_rows(SHORT_LINES, Place::Sheet);
}

// 枠の高さより行が多く、枠の下に2行以上はみ出すテキストオブジェクトも、不透明度が50%のとき、100%のときと同じ行まで描かれる。台紙でも、書き出したPNGでも同じである。
#[test]
fn lines_below_the_frame_of_a_half_opaque_text_are_drawn() {
    assert_same_rows(OVERFLOWING_LINES, Place::Sheet);
    assert_same_rows(OVERFLOWING_LINES, Place::Png);
}

pub(super) fn deselect_by_clicking_the_lower(runner: &mut TestingRunner) {
    click_item(runner, 1);
    runner.sync_and_update();
}

// テキストオブジェクトを選択し、ハンドルを押してカーソルを出して編集している間も、テキストオブジェクトは、決めた不透明度で描かれる。選択を外しても、同じである。
#[test]
fn text_being_edited_is_drawn_with_its_opacity() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(
        &dir,
        file_with(dir.path(), Kind::Text, 50),
        &FakeDialog::default(),
    );
    click_item(&mut runner, 0);
    show_caret(&mut runner);

    let (editing, _) = sheet_colors(&mut runner, 1.);
    deselect_by_clicking_the_lower(&mut runner);
    let (after, _) = sheet_colors(&mut runner, 1.);

    assert_near_color(editing, mix(UPPER, LOWER, 0.5), "while editing");
    assert_near_color(after, mix(UPPER, LOWER, 0.5), "after editing");
}

fn edited_text(runner: &TestingRunner) -> ShownText {
    shown_texts(runner).remove(0)
}

// 不透明度が50%のテキストオブジェクトも、パネルで選択してハンドルを押すと、いつもどおり編集できる。打った文字が入り、矢印のキーでカーソルが動き、変換中の文字には下線が付き、文字を押すと、押した所にカーソルが動く。
#[test]
fn half_opaque_text_is_edited_as_usual() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(
        &dir,
        file_with(dir.path(), Kind::Text, 50),
        &FakeDialog::default(),
    );
    click_item(&mut runner, 0);
    show_caret(&mut runner);
    let before = edited_text(&runner);
    assert!(before.cursor.is_some(), "the text is not edited");

    type_characters(&mut runner, "a");
    let typed = edited_text(&runner);
    press(&mut runner, NamedKey::ArrowLeft);
    let moved = edited_text(&runner);
    compose(&mut runner, "にほ");
    let composing = edited_text(&runner);
    compose(&mut runner, "");
    click(&mut runner, (before.area.left + 2., before.area.top + 20.));
    let clicked = edited_text(&runner);

    assert_eq!(
        typed.characters.chars().count(),
        before.characters.chars().count() + 1
    );
    assert_eq!(typed.cursor, before.cursor.map(|cursor| cursor + 1));
    assert_eq!(moved.cursor, before.cursor);
    assert_eq!(composing.underlined, "にほ");
    assert_eq!(clicked.cursor, Some(0));
}

// 不透明度が0%のテキストオブジェクトも、パネルで選択してハンドルを押すと、選択の枠が見え、打った文字が入る。
#[test]
fn invisible_text_shows_its_frame_and_takes_typing() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(
        &dir,
        file_with(dir.path(), Kind::Text, 0),
        &FakeDialog::default(),
    );
    click_item(&mut runner, 0);
    show_caret(&mut runner);
    let before = edited_text(&runner).characters;

    type_characters(&mut runner, "a");

    let frame = frame_areas(&runner)[0];
    let x = frame.left + frame.width / 4.;
    let colors: Vec<Color> = (-4..4)
        .map(|dy| painted_color(&mut runner, (x, frame.top + dy as f32)))
        .collect();
    assert!(colors.contains(&FRAME_COLOR), "{colors:?}");
    assert_eq!(edited_text(&runner).characters, format!("{before}a"));
}

// 不透明度が0%の画像は、台紙の上では見えないが、パネルで選択すると、台紙の上でドラッグして動かせる。
#[test]
fn invisible_object_is_dragged_on_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(
        &dir,
        file_with(dir.path(), Kind::Image, 0),
        &FakeDialog::default(),
    );
    let sheet = sheet_area(&runner);
    let at = (sheet.left + 400., sheet.top + 200.);
    assert_near_color(painted_color(&mut runner, at), BACK, "the invisible image");
    click_item(&mut runner, 0);
    let before = image_areas(&runner)[1];

    drag(&mut runner, at, (at.0 + 20., at.1 + 30.));

    let after = image_areas(&runner)[1];
    assert!(
        (after.left - before.left - 20.).abs() < 1.,
        "{after:?} {before:?}"
    );
    assert!(
        (after.top - before.top - 30.).abs() < 1.,
        "{after:?} {before:?}"
    );
}

// 不透明度が0%のオブジェクトを選択すると、選択の枠は、ふつうに見える。
#[test]
fn frame_of_an_invisible_object_is_shown() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(
        &dir,
        file_with(dir.path(), Kind::Image, 0),
        &FakeDialog::default(),
    );
    click_item(&mut runner, 0);
    let sheet = sheet_area(&runner);

    let below_the_object = (sheet.left + 400., sheet.top + 271.);

    assert_eq!(painted_color(&mut runner, below_the_object), FRAME_COLOR);
}

// オブジェクトパネルのサムネイルには、不透明度が効かない。0%の画像も、サムネイルでは、その色で見える。
#[test]
fn thumbnail_shows_an_invisible_object_as_it_is() {
    let dir = TempDir::new().unwrap();
    let mut runner = opened(
        &dir,
        file_with(dir.path(), Kind::Image, 0),
        &FakeDialog::default(),
    );
    let colors: Vec<Color> = labelled_areas(&runner, THUMBNAIL)
        .into_iter()
        .map(|thumbnail| {
            let at = (thumbnail.left + thumbnail.height / 2., thumbnail.center().1);
            painted_color(&mut runner, at)
        })
        .collect();

    assert_eq!(colors, [UPPER, LOWER]);
}
