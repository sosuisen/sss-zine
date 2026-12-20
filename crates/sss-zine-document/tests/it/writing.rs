use serde_json::json;
use sss_zine_document::{
    BlendMode, MAX_SAVE_FILE_SIZE, Object, RgbColor, Sheet, WritingMode, read_zine, write_zine,
};

use super::support::{pixels_png, svg, zip_of};

fn rich_file() -> Vec<u8> {
    let manifest = json!({
        "version": 1,
        "sheet": {
            "width": 640, "height": 480,
            "background": "#ffe4e1",
            "background_image": {
                "file": "images/background.png", "name": "sample.png", "placement": "actual"
            }
        },
        "objects": [
            {
                "type": "image",
                "x": 40, "y": 60, "width": 4, "height": 3,
                "file": "images/1.png", "name": "sample.png",
                "rotation": 30, "flip_horizontal": true,
                "opacity": 40, "blend": "multiply"
            },
            {
                "type": "text",
                "x": 0, "y": 0, "width": 400, "height": 120,
                "font_size": 32, "bold": true, "color": "#112233",
                "letter_spacing": 10, "line_height": 150,
                "rotation": -45, "flip_vertical": true, "blend": "screen",
                "text": "sample"
            },
            {
                "type": "text",
                "x": 100, "y": 20, "width": 120, "height": 320,
                "font_size": 48, "writing_mode": "vertical-rl",
                "visible": false,
                "text": "縦\n書き"
            },
            {
                "type": "drawing",
                "x": 1.5, "y": 2.25, "width": 20, "height": 10,
                "plugin": "shapes/star.wasm", "plugin_version": 2,
                "arguments": [{ "name": "fill", "type": "color", "value": "ffd700" }],
                "file": "drawings/1.svg",
                "rotation": 90, "flip_horizontal": true, "flip_vertical": true,
                "opacity": 75
            }
        ]
    });
    zip_of(&[
        ("manifest.json", manifest.to_string().into_bytes()),
        ("images/background.png", pixels_png(8, 6)),
        ("images/1.png", pixels_png(4, 3)),
        ("drawings/1.svg", svg(20, 10).into_bytes()),
    ])
}

fn looks_of(sheet: &Sheet) -> Vec<(f64, bool, bool, u32, BlendMode, bool)> {
    sheet
        .objects()
        .iter()
        .map(|object| {
            (
                object.rotation().degrees(),
                object.is_flipped_horizontally(),
                object.is_flipped_vertically(),
                object.opacity().get(),
                object.blend(),
                object.is_visible(),
            )
        })
        .collect()
}

// `write_zine`で書いた保存のファイルを`read_zine`で読み戻すと、同じ台紙になる。背景色と背景画像、画像、横書きと縦書きのテキスト、描画オブジェクトを含み、回転、反転、不透明度、合成方法、表示しないことも戻る。
#[test]
fn written_sheet_is_read_back_as_it_was() {
    let sheet = read_zine(&rich_file(), MAX_SAVE_FILE_SIZE).unwrap();
    assert_eq!(
        looks_of(&sheet),
        [
            (30., true, false, 40, BlendMode::Multiply, true),
            (-45., false, true, 100, BlendMode::Screen, true),
            (0., false, false, 100, BlendMode::Normal, false),
            (90., true, true, 75, BlendMode::Normal, true),
        ]
    );
    assert_eq!(sheet.background(), RgbColor::new(255, 228, 225));
    assert!(sheet.background_image().is_some());
    let writing_modes: Vec<_> = sheet
        .objects()
        .iter()
        .filter_map(Object::as_text)
        .map(|text| text.writing_mode())
        .collect();
    assert_eq!(
        writing_modes,
        [WritingMode::HorizontalTb, WritingMode::VerticalRl]
    );

    let written = write_zine(&sheet, None);

    assert_eq!(read_zine(&written, MAX_SAVE_FILE_SIZE).unwrap(), sheet);
}
