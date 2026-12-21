use std::{io::Cursor, path::PathBuf};

use accesskit::Toggled;
use freya::prelude::*;
use freya_testing::prelude::*;
use image::ImageFormat;
use tempfile::TempDir;

use super::format_dialog::choice;
use super::format_spacing::input;
use super::language::{in_each_language, tr};
use super::object_opacity::{KINDS, Kind, opened, zine};
use super::saving::FakeDialog;
use super::selection::click_item;
use super::sheet_view::{Area, area_of, show_sheet, toolbar_area};
use super::size_fields::{ROW_HEIGHT, height_name, is_inside, opened_with, sizes, toolbar_label};
use super::text::click;
use super::waiting::settle;

fn original_size_name() -> &'static str {
    tr("元画像へ戻す", "Original size")
}

fn flip_horizontally_name() -> &'static str {
    tr("左右反転", "Flip horizontally")
}

fn flip_vertically_name() -> &'static str {
    tr("上下反転", "Flip vertically")
}

fn angle_name() -> &'static str {
    tr("角度", "Angle")
}

struct Control {
    area: Area,
    is_disabled: bool,
    toggled: Option<Toggled>,
}

fn button(runner: &TestingRunner, name: &str) -> Control {
    runner
        .find(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::Button
                && accessibility.builder.label() == Some(name))
            .then(|| Control {
                area: area_of(&node),
                is_disabled: accessibility.builder.is_disabled(),
                toggled: accessibility.builder.toggled(),
            })
        })
        .unwrap_or_else(|| panic!("missing the button: {name}"))
}

fn press(runner: &mut TestingRunner, name: &str) {
    let at = button(runner, name).area.center();
    click(runner, at);
    settle(runner);
}

fn png_of_size(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(width, height, image::Rgba([200, 60, 60, 255]))
        .write_to(&mut bytes, ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

fn resized_image_file(dir: &TempDir) -> PathBuf {
    let object = r#"{"type": "image", "x": 60, "y": 80, "width": 300, "height": 120, "rotation": 30, "flip_horizontal": true, "file": "images/1.png", "name": "sample.png"}"#;
    zine(
        dir.path(),
        "",
        &[object.to_owned()],
        &[("images/1.png", png_of_size(40, 24))],
    )
}

// ツールバーの下の段では、「縦横比固定」の右に「元画像へ戻す」のボタンがある。ボタンの左の端は、上の段の「左右反転」の左の端とそろい、反転のトグルはボタンより上にある。ボタンは1行でツールバーに収まり、段の高さを超えない。日本語と英語で確かめる。
#[test]
fn original_size_button_sits_right_of_keep_ratio_under_the_flip_toggles() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, Kind::Image);
        click_item(&mut runner, 0);

        let toolbar = toolbar_area(&runner);
        let original = button(&runner, original_size_name()).area;
        let text = toolbar_label(&runner, original_size_name());
        let keep_ratio = choice(&runner, tr("縦横比固定", "Keep ratio"))
            .expect("missing the keep ratio check box")
            .area;
        let horizontal = button(&runner, flip_horizontally_name()).area;
        let vertical = button(&runner, flip_vertically_name()).area;
        let height = input(&runner, height_name()).area;

        assert!(
            keep_ratio.right() <= original.left,
            "{keep_ratio:?} {original:?}"
        );
        assert_eq!(
            horizontal.left, original.left,
            "{horizontal:?} {original:?}"
        );
        for toggle in [horizontal, vertical] {
            assert!(
                toggle.bottom() <= original.top + 1.,
                "{toggle:?} {original:?}"
            );
        }
        let (_, middle) = original.center();
        assert!(
            height.top <= middle && middle <= height.bottom(),
            "{height:?} {original:?}"
        );
        assert!(is_inside(toolbar, original), "{toolbar:?} {original:?}");
        assert!(is_inside(original, text), "{original:?} {text:?}");
        assert!(original.height <= ROW_HEIGHT, "{original:?}");
        assert!(text.height <= ROW_HEIGHT, "{text:?}");
    });
}

// 最小の大きさのウィンドウでも、ツールバーの右の端にある「上下反転」と「元画像へ戻す」は、ツールバーの中に収まる。日本語と英語で確かめる。
#[test]
fn right_end_of_the_toolbar_fits_in_the_smallest_window_in_each_language() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let runner = show_sheet(dir.path(), sss_zine_ui::MIN_WINDOW_SIZE, (600, 400));

        let toolbar = toolbar_area(&runner);
        for name in [flip_vertically_name(), original_size_name()] {
            let area = button(&runner, name).area;
            assert!(is_inside(toolbar, area), "{name} {toolbar:?} {area:?}");
        }
    });
}

// 「元画像へ戻す」は、何も選択していないときと、描画オブジェクトやテキストオブジェクトを選択しているときは押せず、画像を選択しているときだけ押せる。
#[test]
fn original_size_button_is_enabled_only_for_a_selected_image() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let mut runner = opened_with(&dir, kind);
        assert!(
            button(&runner, original_size_name()).is_disabled,
            "{kind:?}"
        );

        click_item(&mut runner, 0);

        let is_disabled = button(&runner, original_size_name()).is_disabled;
        assert_eq!(is_disabled, !matches!(kind, Kind::Image), "{kind:?}");
    }
}

// 台紙の中心から外れた位置にある、回して反転した画像を選択して「元画像へ戻す」を押すと、幅と高さの欄は画像のピクセル数になり、角度の欄と反転のトグルは変わらない。
#[test]
fn pressing_original_size_shows_the_pixel_size_and_keeps_the_angle_and_flip() {
    let dir = TempDir::new().unwrap();
    let file = resized_image_file(&dir);
    let mut runner = opened(&dir, file, &FakeDialog::default());
    click_item(&mut runner, 0);
    assert_eq!(sizes(&runner), ("300".into(), "120".into()));
    let angle = input(&runner, angle_name()).text;

    press(&mut runner, original_size_name());

    assert_eq!(sizes(&runner), ("40".into(), "24".into()));
    assert_eq!(input(&runner, angle_name()).text, angle);
    let horizontal = button(&runner, flip_horizontally_name()).toggled;
    let vertical = button(&runner, flip_vertically_name()).toggled;
    assert_eq!(horizontal, Some(Toggled::True));
    assert_eq!(vertical, Some(Toggled::False));
}
