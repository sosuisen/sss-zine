use image::DynamicImage;
use tempfile::TempDir;

use super::exporting::export;
use super::object_opacity::{
    BACK, BACKGROUND_IMAGE, Color, KINDS, Kind, LOWER, OVER_BACK, OVER_LOWER, THUMBNAIL, UPPER,
    assert_near_color, deselect_by_clicking_the_lower, file_with_look, mix, opened, png_bytes,
    rendered, sheet_colors, top_color, upper_with, zine,
};
use super::saving::FakeDialog;
use super::selection::{click_item, show_caret};
use super::sheet_view::{painted_color, sheet_area};
use super::text::labelled_areas;
use super::zooming::press_with_shortcut_key;

#[derive(Clone, Copy, Debug)]
enum Blend {
    Multiply,
    Screen,
}

const BLENDS: [Blend; 2] = [Blend::Multiply, Blend::Screen];

impl Blend {
    fn name(self) -> &'static str {
        match self {
            Self::Multiply => "multiply",
            Self::Screen => "screen",
        }
    }

    fn of(self, top: Color, under: Color) -> Color {
        let channel = |i: usize| {
            let (a, b) = (f32::from(top[i]), f32::from(under[i]));
            match self {
                Self::Multiply => a * b / 255.,
                Self::Screen => 255. - (255. - a) * (255. - b) / 255.,
            }
            .round() as u8
        };
        [0, 1, 2].map(channel)
    }

    fn look(self, opacity: u32) -> String {
        format!(r#""opacity": {opacity}, "blend": "{}""#, self.name())
    }
}

fn assert_blended(colors: (Color, Color), blend: Blend, case: &str) {
    let (over_lower, over_back) = colors;
    assert_near_color(
        over_lower,
        blend.of(UPPER, LOWER),
        &format!("{case} {blend:?} over the lower"),
    );
    assert_near_color(
        over_back,
        blend.of(UPPER, BACK),
        &format!("{case} {blend:?} over the back"),
    );
}

// 合成方法が乗算のオブジェクトは、下の色と掛け合わせた色（a×b÷255）で描かれ、スクリーンのオブジェクトは、255−(255−a)×(255−b)÷255の色で描かれる。下のオブジェクトの上でも、台紙の背景の色の上でも同じである。画像、描画オブジェクト、テキストオブジェクトのどれも同じである。
#[test]
fn object_is_blended_with_what_is_under_it_on_the_sheet() {
    for kind in KINDS {
        for blend in BLENDS {
            let dir = TempDir::new().unwrap();
            let file = file_with_look(dir.path(), kind, &blend.look(100));
            let mut runner = opened(&dir, file, &FakeDialog::default());

            let colors = sheet_colors(&mut runner, 1.);

            assert_blended(colors, blend, &format!("{kind:?}"));
        }
    }
}

// 乗算で不透明度が50%のオブジェクトは、乗算の色と下の色が、半分ずつ混ざって描かれる。スクリーンでも同じである。
#[test]
fn blend_mode_and_opacity_work_together() {
    for blend in BLENDS {
        let dir = TempDir::new().unwrap();
        let file = file_with_look(dir.path(), Kind::Image, &blend.look(50));
        let mut runner = opened(&dir, file, &FakeDialog::default());

        let (over_lower, over_back) = sheet_colors(&mut runner, 1.);

        let half = |under| mix(blend.of(UPPER, under), under, 0.5);
        assert_near_color(
            over_lower,
            half(LOWER),
            &format!("{blend:?} over the lower"),
        );
        assert_near_color(over_back, half(BACK), &format!("{blend:?} over the back"));
    }
}

// 台紙の表示の倍率が1でないときも、合成方法は同じに効く。125%で確かめる。
#[test]
fn blend_mode_works_on_a_zoomed_sheet() {
    let dir = TempDir::new().unwrap();
    let file = file_with_look(dir.path(), Kind::Drawing, &Blend::Screen.look(100));
    let mut runner = opened(&dir, file, &FakeDialog::default());

    press_with_shortcut_key(&mut runner, "+");

    assert_blended(sheet_colors(&mut runner, 1.25), Blend::Screen, "zoomed");
}

// 合成方法は、台紙の背景の画像とも合成する。
#[test]
fn object_is_blended_with_the_background_image() {
    for blend in BLENDS {
        let dir = TempDir::new().unwrap();
        let (object, file) = upper_with(Kind::Image, &blend.look(100));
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
            blend.of(UPPER, BACKGROUND_IMAGE),
            &format!("{blend:?} over the background image"),
        );
    }
}

// 書き出したPNGでも、オブジェクトは、乗算とスクリーンで下の色と合成される。画像、描画オブジェクト、テキストオブジェクトのどれも同じである。
#[test]
fn object_is_blended_in_the_exported_png() {
    for kind in KINDS {
        for blend in BLENDS {
            let dir = TempDir::new().unwrap();
            let dialog = FakeDialog::default();
            dialog.export(Some(dir.path().join("sample.png")));
            let file = file_with_look(dir.path(), kind, &blend.look(100));
            let mut runner = opened(&dir, file, &dialog);

            let picture = DynamicImage::ImageRgba8(export(&mut runner, &dir)).to_rgb8();

            let over_lower = top_color(&picture, (0., 0.), 1., OVER_LOWER, LOWER).expect("nothing");
            let over_back = top_color(&picture, (0., 0.), 1., OVER_BACK, BACK).expect("nothing");
            assert_blended(
                (over_lower, over_back),
                blend,
                &format!("{kind:?} in the png"),
            );
        }
    }
}

// テキストオブジェクトを選択し、ハンドルを押してカーソルを出して編集している間も、テキストオブジェクトは、決めた合成方法で描かれる。選択を外しても、同じである。
#[test]
fn text_being_edited_is_drawn_with_its_blend_mode() {
    let dir = TempDir::new().unwrap();
    let file = file_with_look(dir.path(), Kind::Text, &Blend::Multiply.look(100));
    let mut runner = opened(&dir, file, &FakeDialog::default());
    click_item(&mut runner, 0);
    show_caret(&mut runner);

    let (editing, _) = sheet_colors(&mut runner, 1.);
    deselect_by_clicking_the_lower(&mut runner);
    let (after, _) = sheet_colors(&mut runner, 1.);

    let expected = Blend::Multiply.of(UPPER, LOWER);
    assert_near_color(editing, expected, "while editing");
    assert_near_color(after, expected, "after editing");
}

// オブジェクトパネルのサムネイルには、合成方法が効かない。乗算の画像も、サムネイルでは、その色で見える。
#[test]
fn thumbnail_shows_a_blended_object_as_it_is() {
    let dir = TempDir::new().unwrap();
    let file = file_with_look(dir.path(), Kind::Image, &Blend::Multiply.look(100));
    let mut runner = opened(&dir, file, &FakeDialog::default());

    let colors: Vec<Color> = labelled_areas(&runner, THUMBNAIL)
        .into_iter()
        .map(|thumbnail| {
            let at = (thumbnail.left + thumbnail.height / 2., thumbnail.center().1);
            painted_color(&mut runner, at)
        })
        .collect();

    assert_eq!(colors, [UPPER, LOWER]);
}
