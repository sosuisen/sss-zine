use std::{
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};

use drawing_function_preview::{model::Plugin, screen};
use drawing_function_sdk::{Argument, Arguments, Draw, Field, Invalid, Text};
use freya::prelude::*;
use freya_testing::prelude::*;

const WINDOW: (f32, f32) = (840., 640.);
const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const BLACK: [u8; 3] = [0, 0, 0];
const WHITE: [u8; 3] = [255, 255, 255];
const FRAME_LEFT: f32 = 12.;
const FRAME_WIDTH: f32 = 576.;
const KEPT_FRAME_TOP: f32 = 176.;
const KEPT_FRAME_HEIGHT: f32 = 288.;
const FREE_SIZE_FRAME_TOP: f32 = 12.;
const FREE_SIZE_FRAME_HEIGHT: f32 = 616.;

const RED_AND_BLUE: u8 = 0;
const OVER_THE_LIMIT: u8 = 1;
const AT_THE_LIMIT: u8 = 2;
const OUTSIDE_FILE: u8 = 3;
const OUTSIDE_PATH: u8 = 4;
const NO_DATA: u8 = 5;
const TEXT: u8 = 6;

struct Embedded<const CASE: u8>;

impl<const CASE: u8> Arguments for Embedded<CASE> {
    const NAMESPACE: &'static str = "example";
    const NAME: &'static [Text] = &[Text::new("en", "embedded")];
    const DESCRIPTION: &'static [Text] =
        &[Text::new("en", "画像を埋め込んだ絵を返す描画関数です。")];
    const PLUGIN_VERSION: u32 = 1;

    fn fields() -> Vec<Field> {
        Vec::new()
    }

    fn read(_: &[Argument]) -> Option<Self> {
        Some(Self)
    }
}

impl<const CASE: u8> Draw for Embedded<CASE> {
    fn draw(&self) -> Result<String, Invalid> {
        Ok(match CASE {
            RED_AND_BLUE => svg(&format!(
                r#"<image x="50" width="50" height="25" xlink:href="{}"/>"#,
                data_url(&red_and_blue_png())
            )),
            OVER_THE_LIMIT => black_image_beside_a_red_rect(4097, 4096),
            AT_THE_LIMIT => black_image_beside_a_red_rect(4096, 4096),
            OUTSIDE_FILE => image_beside_a_red_rect(&file_url(&red_png_path(CASE))),
            OUTSIDE_PATH => image_beside_a_red_rect(&red_png_path(CASE).display().to_string()),
            TEXT => svg(r##"<text x="0" y="40" font-size="40" fill="#ff0000">MW</text>"##),
            _ => svg(
                r##"<image width="50" height="50" xlink:href="data:image/png;base64"/><rect x="50" width="50" height="50" fill="#ff0000"/>"##,
            ),
        })
    }
}

fn svg(content: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="100" height="50" viewBox="0 0 100 50">{content}</svg>"#
    )
}

fn data_url(png: &[u8]) -> String {
    format!("data:image/png;base64,{}", base64(png))
}

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    bytes
        .chunks(3)
        .flat_map(|chunk| {
            let group = chunk.iter().enumerate().fold(0u32, |group, (i, byte)| {
                group | u32::from(*byte) << (16 - 8 * i)
            });
            (0..4).map(move |i| {
                if i <= chunk.len() {
                    char::from(LETTERS[(group >> (18 - 6 * i) & 63) as usize])
                } else {
                    '='
                }
            })
        })
        .collect()
}

fn red_and_blue_png() -> Vec<u8> {
    let picture =
        image::RgbImage::from_fn(20, 10, |x, _| image::Rgb(if x < 10 { RED } else { BLUE }));
    let mut png = std::io::Cursor::new(Vec::new());
    picture.write_to(&mut png, image::ImageFormat::Png).unwrap();
    png.into_inner()
}

fn red_png_path(case: u8) -> PathBuf {
    std::env::temp_dir().join(format!(
        "sss-zine-preview-red-{}-{case}.png",
        std::process::id()
    ))
}

fn file_url(path: &Path) -> String {
    let path = path.display().to_string().replace('\\', "/");
    if path.starts_with('/') {
        format!("file://{path}")
    } else {
        format!("file:///{path}")
    }
}

fn image_beside_a_red_rect(href: &str) -> String {
    svg(&format!(
        r##"<image width="50" height="50" xlink:href="{href}"/><rect x="50" width="50" height="50" fill="#ff0000"/>"##
    ))
}

fn show_with_a_red_png_file<const CASE: u8>() -> TestingRunner {
    let path = red_png_path(CASE);
    image::RgbImage::from_pixel(10, 10, image::Rgb(RED))
        .save(&path)
        .unwrap();
    let runner = show::<Embedded<CASE>>();
    std::fs::remove_file(&path).unwrap();
    runner
}

fn chunk(png: &mut Vec<u8>, kind: &[u8], data: &[u8]) {
    let mut crc = flate2::Crc::new();
    crc.update(kind);
    crc.update(data);
    png.extend(u32::try_from(data.len()).unwrap().to_be_bytes());
    png.extend(kind);
    png.extend(data);
    png.extend(crc.sum().to_be_bytes());
}

fn black_png(width: u32, height: u32) -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let header = [width.to_be_bytes(), height.to_be_bytes()].concat();
    chunk(&mut png, b"IHDR", &[&header[..], &[1, 0, 0, 0, 0]].concat());
    let row = vec![0; width.div_ceil(8) as usize + 1];
    let mut pixels = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    for _ in 0..height {
        pixels.write_all(&row).unwrap();
    }
    chunk(&mut png, b"IDAT", &pixels.finish().unwrap());
    chunk(&mut png, b"IEND", &[]);
    png
}

fn black_image_beside_a_red_rect(width: u32, height: u32) -> String {
    image_beside_a_red_rect(&data_url(&black_png(width, height)))
}

fn show<T>() -> TestingRunner
where
    T: drawing_function_sdk::Arguments + drawing_function_sdk::Draw + 'static,
{
    let plugin = Plugin::of::<T>();
    let (mut runner, ()) =
        TestingRunner::new(move || screen(&plugin, None), WINDOW.into(), |_| (), 1.);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
    runner
}

fn painted_color(runner: &mut TestingRunner, at: (f32, f32)) -> [u8; 3] {
    let picture = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    picture.get_pixel(at.0 as u32, at.1 as u32).0
}

fn red_pixels_in_kept_frame(runner: &mut TestingRunner) -> usize {
    let picture = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    picture
        .enumerate_pixels()
        .filter(|(x, y, pixel)| {
            (FRAME_LEFT..FRAME_LEFT + FRAME_WIDTH).contains(&(*x as f32))
                && (KEPT_FRAME_TOP..KEPT_FRAME_TOP + KEPT_FRAME_HEIGHT).contains(&(*y as f32))
                && pixel.0[0] > 128
                && pixel.0[1] < 128
        })
        .count()
}

fn in_kept_frame(x: f32, y: f32) -> (f32, f32) {
    (
        FRAME_LEFT + FRAME_WIDTH * x,
        KEPT_FRAME_TOP + KEPT_FRAME_HEIGHT * y,
    )
}

fn press_free_size(runner: &mut TestingRunner) {
    let at = runner
        .find(|node, element| {
            Label::try_downcast(element)
                .is_some_and(|label| label.text == "Free size")
                .then(|| {
                    let area = node.layout().area;
                    (f64::from(area.center().x), f64::from(area.center().y))
                })
        })
        .expect("missing the free size button");
    runner.press_cursor(at);
    runner.sync_and_update();
    runner.release_cursor(at);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
}

// `data:`で埋め込んだPNGの画像は、枠の中の、SVGが置いた位置に描かれる。左半分が赤、右半分が青の20×10の画像をSVGの右上に置くと、枠の右上が赤と青になり、ほかは白い。
#[test]
fn an_embedded_png_is_drawn_where_the_svg_places_it_in_the_frame() {
    let mut runner = show::<Embedded<RED_AND_BLUE>>();

    for y in [0.05, 0.45] {
        assert_eq!(painted_color(&mut runner, in_kept_frame(0.55, y)), RED);
        assert_eq!(painted_color(&mut runner, in_kept_frame(0.7, y)), RED);
        assert_eq!(painted_color(&mut runner, in_kept_frame(0.8, y)), BLUE);
        assert_eq!(painted_color(&mut runner, in_kept_frame(0.95, y)), BLUE);
        assert_eq!(painted_color(&mut runner, in_kept_frame(0.25, y)), WHITE);
    }
    assert_eq!(painted_color(&mut runner, in_kept_frame(0.75, 0.75)), WHITE);
}

// 「Free size」にすると、埋め込んだ画像も、枠と同じに伸びる。SVGの右上に置いた、左半分が赤、右半分が青の画像は、伸びた枠の右上の4分の1を、上から下まで埋める。
#[test]
fn an_embedded_image_stretches_with_the_frame() {
    let mut runner = show::<Embedded<RED_AND_BLUE>>();

    press_free_size(&mut runner);

    let at = |x: f32, y: f32| {
        (
            FRAME_LEFT + FRAME_WIDTH * x,
            FREE_SIZE_FRAME_TOP + FREE_SIZE_FRAME_HEIGHT * y,
        )
    };
    for y in [0.03, 0.47] {
        assert_eq!(painted_color(&mut runner, at(0.55, y)), RED);
        assert_eq!(painted_color(&mut runner, at(0.7, y)), RED);
        assert_eq!(painted_color(&mut runner, at(0.8, y)), BLUE);
        assert_eq!(painted_color(&mut runner, at(0.95, y)), BLUE);
        assert_eq!(painted_color(&mut runner, at(0.25, y)), WHITE);
    }
    assert_eq!(painted_color(&mut runner, at(0.75, 0.53)), WHITE);
}

// 埋め込んだ画像の画素の数が上限（4096×4096）を超えると、その画像だけを描かず、SVGのほかの部分は描く。4097×4096の黒い画像の場所は白く、右の長方形は赤い。
#[test]
fn an_embedded_image_over_the_pixel_limit_is_not_drawn_but_the_rest_is() {
    let mut runner = show::<Embedded<OVER_THE_LIMIT>>();

    assert_eq!(painted_color(&mut runner, in_kept_frame(0.25, 0.5)), WHITE);
    assert_eq!(painted_color(&mut runner, in_kept_frame(0.75, 0.5)), RED);
}

// 埋め込んだ画像の画素の数が、ちょうど上限（4096×4096）なら、描く。黒い画像は、枠の左半分を黒くする。
#[test]
fn an_embedded_image_of_the_pixel_limit_is_drawn() {
    let mut runner = show::<Embedded<AT_THE_LIMIT>>();

    assert_eq!(painted_color(&mut runner, in_kept_frame(0.25, 0.5)), BLACK);
    assert_eq!(painted_color(&mut runner, in_kept_frame(0.75, 0.5)), RED);
}

// SVGが`file:`のURLで外のファイルを指す画像は、描かれず、SVGのほかの部分は描かれる。
#[test]
fn an_image_in_an_outside_file_url_is_not_drawn_but_the_rest_is() {
    let mut runner = show_with_a_red_png_file::<OUTSIDE_FILE>();

    assert_eq!(painted_color(&mut runner, in_kept_frame(0.25, 0.5)), WHITE);
    assert_eq!(painted_color(&mut runner, in_kept_frame(0.75, 0.5)), RED);
}

// SVGがファイルのパスで外のファイルを指す画像は、描かれず、SVGのほかの部分は描かれる。
#[test]
fn an_image_at_an_outside_path_is_not_drawn_but_the_rest_is() {
    let mut runner = show_with_a_red_png_file::<OUTSIDE_PATH>();

    assert_eq!(painted_color(&mut runner, in_kept_frame(0.25, 0.5)), WHITE);
    assert_eq!(painted_color(&mut runner, in_kept_frame(0.75, 0.5)), RED);
}

// `;base64`のあとにカンマもデータもない`data:`の画像は、描かれず、SVGのほかの部分は描かれる。プレビューは落ちない。
#[test]
fn an_embedded_image_without_its_data_is_not_drawn_but_the_rest_is() {
    let mut runner = show::<Embedded<NO_DATA>>();

    assert_eq!(painted_color(&mut runner, in_kept_frame(0.25, 0.5)), WHITE);
    assert_eq!(painted_color(&mut runner, in_kept_frame(0.75, 0.5)), RED);
}

// SVGの文字は、プレビューでも描かれない。アプリと同じに、Skiaにフォントを渡さない。
#[test]
fn text_in_the_svg_is_not_drawn() {
    let mut runner = show::<Embedded<TEXT>>();

    assert_eq!(red_pixels_in_kept_frame(&mut runner), 0);
}
