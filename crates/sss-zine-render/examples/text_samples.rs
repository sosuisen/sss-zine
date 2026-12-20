//! Draws sample texts as PNG files, to compare the look of the text before and after a change.
//!
//! `cargo run -p sss-zine-render --example text_samples -- render <folder>` writes one PNG
//! for each sample. The fonts are those of this machine.
//!
//! `cargo run -p sss-zine-render --example text_samples -- compare <before> <after> <out>`
//! writes, for each sample, one PNG with the picture before, the picture after, and both
//! laid over each other. It prints whether the two files have the same bytes.

use std::{env, fs, num::NonZeroU32, path::Path};

use image::{Rgba, RgbaImage};
use sss_zine_document::{
    DrawingObject, Frame, LetterSpacing, LineHeight, Object, ObjectId, RgbColor, ShadowBlur,
    ShadowOffset, Sheet, SheetSize, TextAlign, TextFormat, TextObject, TextShadow, WritingMode,
};
use sss_zine_render::render_sheet_png;

const JAPANESE: &str = "吾輩は猫である。名前はまだ無い。どこで生れたかとんと見当がつかぬ。何でも薄暗いじめじめした所で、ニャーニャー泣いていた事だけは記憶している。「吾輩」はここで始めて人間というものを見た。";
const ENGLISH: &str = "The quick brown fox jumps over the lazy dog. Pack my box with five dozen liquor jugs, and wait for the well-known answer. How vexingly quick daft zebras jump!";
const MIXED: &str = "sss-zineは、台紙の上にオブジェクトを置き、1枚のPNGの画像として書き出すアプリである。Text objects wrap at the width of the frame, 横書きでも縦書きでも。";

struct Sample {
    name: &'static str,
    text: &'static str,
    font_size: u32,
    scale: f32,
    mode: WritingMode,
    font_family: Option<&'static str>,
    format: TextFormat,
    has_shadow: bool,
}

impl Sample {
    fn new(name: &'static str, text: &'static str) -> Self {
        Self {
            name,
            text,
            font_size: 24,
            scale: 1.,
            mode: WritingMode::HorizontalTb,
            font_family: None,
            format: TextFormat::default(),
            has_shadow: false,
        }
    }

    fn size(self, font_size: u32) -> Self {
        Self { font_size, ..self }
    }

    fn scale(self, scale: f32) -> Self {
        Self { scale, ..self }
    }

    fn font(self, family: &'static str) -> Self {
        Self {
            font_family: Some(family),
            ..self
        }
    }

    fn format(mut self, change: impl FnOnce(&mut TextFormat)) -> Self {
        change(&mut self.format);
        self
    }

    fn align(self, align: TextAlign) -> Self {
        self.format(|format| format.align = align)
    }

    fn sheet(&self) -> Sheet {
        let frame = Frame::whole(20, 20, 440, 120);
        let mut text = TextObject::new(
            ObjectId::new(2),
            frame,
            NonZeroU32::new(self.font_size).expect("the font size of a sample is not 0"),
            self.mode,
        );
        text.set_text(self.text.to_owned());
        text.set_font_family(self.font_family.map(str::to_owned));
        text.set_format(self.format);
        if self.has_shadow {
            text.set_shadow(TextShadow::new(
                true,
                ShadowOffset::new(8).expect("the offset is in the range"),
                ShadowOffset::new(8).expect("the offset is in the range"),
                ShadowBlur::new(10).expect("the blur is in the range"),
                RgbColor::new(255, 0, 0),
            ));
        }
        let back = DrawingObject::new(
            ObjectId::new(1),
            "sample/frame.wasm".to_owned(),
            1,
            Vec::new(),
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10" viewBox="0 0 10 10"><rect width="10" height="10" fill="#dde8ff"/></svg>"##.to_owned(),
            frame,
        );
        Sheet::new(
            SheetSize::new(480, 420).expect("the size of the sheet of a sample is valid"),
            vec![Object::Drawing(back), Object::Text(text)],
            RgbColor::WHITE,
            None,
        )
    }
}

fn samples() -> Vec<Sample> {
    let spacing = |percent| LetterSpacing::new(percent).expect("the spacing is in the range");
    let height = |percent| LineHeight::new(percent).expect("the line height is in the range");
    vec![
        Sample::new("japanese", JAPANESE),
        Sample::new("english", ENGLISH),
        Sample::new("mixed", MIXED),
        Sample::new("align_left", MIXED).align(TextAlign::Left),
        Sample::new("align_center", MIXED).align(TextAlign::Center),
        Sample::new("align_right", MIXED).align(TextAlign::Right),
        Sample::new("align_justify", MIXED).align(TextAlign::Justify),
        Sample::new("align_justify_english", ENGLISH).align(TextAlign::Justify),
        Sample::new("letter_spacing_wide", MIXED)
            .format(|format| format.letter_spacing = spacing(20)),
        Sample::new("letter_spacing_narrow", MIXED)
            .format(|format| format.letter_spacing = spacing(-10)),
        Sample::new("line_height_200", MIXED).format(|format| format.line_height = height(200)),
        Sample::new("line_height_80", MIXED).format(|format| format.line_height = height(80)),
        Sample::new("size_large", "大きな字 Large 64px").size(64),
        Sample::new("size_small", MIXED).size(10),
        Sample::new("bold", MIXED).format(|format| format.bold = true),
        Sample::new("italic", MIXED).format(|format| format.italic = true),
        Sample::new("bold_italic", MIXED).format(|format| {
            format.bold = true;
            format.italic = true;
        }),
        Sample::new(
            "long_word",
            "A word: Pneumonoultramicroscopicsilicovolcanoconiosis-and-more-letters-without-a-space end.",
        ),
        Sample::new(
            "newlines",
            "1行目\n\n3行目 after an empty line\n  two spaces lead this line\n最後の行のあとに改行\n",
        ),
        Sample {
            has_shadow: true,
            ..Sample::new("shadow", MIXED)
        },
        Sample::new("font_mincho", JAPANESE).font("Yu Mincho"),
        Sample::new("font_serif", ENGLISH).font("Times New Roman"),
        Sample::new(
            "emoji",
            "絵文字😀とfallback🎉の字が混ざる行。Hello 🌏 world, ①②③ ♪",
        ),
        Sample::new(
            "right_to_left",
            "English مرحبا بالعالم and שלום עולם together in one line.",
        ),
        Sample::new("scale_double", MIXED).size(12).scale(2.),
        Sample::new("scale_half", MIXED).size(48).scale(0.5),
        Sample {
            mode: WritingMode::VerticalRl,
            ..Sample::new(
                "vertical",
                "縦書きの文字は、上から下へ並ぶ。English 123 も入る。\n2列目「かっこ」ー",
            )
        },
    ]
}

fn render(folder: &Path) {
    fs::create_dir_all(folder).expect("the folder of the pictures can be made");
    for sample in samples() {
        let rendered = render_sheet_png(&sample.sheet(), sample.scale)
            .expect("the sheet of a sample can be drawn");
        fs::write(folder.join(format!("{}.png", sample.name)), rendered.png())
            .expect("the picture can be written");
    }
}

fn overlay(before: &RgbaImage, after: &RgbaImage) -> RgbaImage {
    RgbaImage::from_fn(before.width(), before.height(), |x, y| {
        let old = before.get_pixel(x, y).0;
        let new = if x < after.width() && y < after.height() {
            after.get_pixel(x, y).0
        } else {
            [255; 4]
        };
        let darkness = |pixel: [u8; 4]| {
            255 - ((u32::from(pixel[0]) + u32::from(pixel[1]) + u32::from(pixel[2])) / 3) as u8
        };
        let (old, new) = (darkness(old), darkness(new));
        Rgba([255 - new, 255 - old.max(new), 255 - old, 255])
    })
}

fn compare(before: &Path, after: &Path, out: &Path) {
    fs::create_dir_all(out).expect("the folder of the pictures can be made");
    for sample in samples() {
        let file = format!("{}.png", sample.name);
        let old_bytes = fs::read(before.join(&file)).expect("the picture before can be read");
        let new_bytes = fs::read(after.join(&file)).expect("the picture after can be read");
        let old = image::load_from_memory(&old_bytes)
            .expect("the picture before is a PNG")
            .to_rgba8();
        let new = image::load_from_memory(&new_bytes)
            .expect("the picture after is a PNG")
            .to_rgba8();
        let both = overlay(&old, &new);
        let (width, height) = old.dimensions();
        let mut sheet = RgbaImage::from_pixel(width * 3 + 20, height, Rgba([128, 128, 128, 255]));
        image::imageops::replace(&mut sheet, &old, 0, 0);
        image::imageops::replace(&mut sheet, &new, i64::from(width) + 10, 0);
        image::imageops::replace(&mut sheet, &both, i64::from(width) * 2 + 20, 0);
        sheet
            .save(out.join(&file))
            .expect("the picture can be written");
        let differing = old
            .pixels()
            .zip(new.pixels())
            .filter(|(old, new)| old != new)
            .count();
        println!(
            "{}\t{}\t{differing} pixels differ",
            sample.name,
            if old_bytes == new_bytes {
                "same bytes"
            } else {
                "different"
            }
        );
    }
}

fn main() {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match arguments.as_slice() {
        ["render", folder] => render(Path::new(folder)),
        ["compare", before, after, out] => {
            compare(Path::new(before), Path::new(after), Path::new(out));
        }
        _ => eprintln!("usage: text_samples render <folder> | compare <before> <after> <out>"),
    }
}
