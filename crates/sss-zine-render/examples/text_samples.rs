//! Draws sample texts as PNG files, to compare the look of the text before and after a change.
//!
//! `cargo run -p sss-zine-render --example text_samples -- render <folder>` writes one PNG
//! for each sample. The fonts are those of this machine.
//!
//! `cargo run -p sss-zine-render --example text_samples -- compare <before> <after> <out>`
//! writes, for each sample, one PNG with the picture before, the picture after, and both
//! laid over each other. It prints whether the two files have the same bytes.
//!
//! `cargo run -p sss-zine-render --example text_samples -- measure` prints, for each
//! horizontal sample, how far the characters of our own layout are from those that the
//! paragraph of Skia gives. The app does not draw with that paragraph any more. The old
//! view of an edited text did.
//!
//! `cargo run -p sss-zine-render --example text_samples -- gaps` prints, for each line of
//! each sample, where its last cell ends and how wide the gaps between its cells are.

use std::{collections::HashMap, env, fs, num::NonZeroU32, path::Path};

use image::{Rgba, RgbaImage};
use skia_safe::{
    FontMgr, FontStyle,
    font_style::{Slant, Weight, Width},
    textlayout::{
        FontCollection, Paragraph, ParagraphBuilder, ParagraphStyle, TextAlign as SkTextAlign,
        TextStyle,
    },
};
use sss_zine_document::{
    DrawingObject, Frame, Hundredths, LetterSpacing, LineHeight, Object, ObjectId, RgbColor,
    ShadowBlur, ShadowOffset, Sheet, SheetSize, TextAlign, TextFormat, TextObject, TextShadow,
    WritingMode,
};
use sss_zine_render::{Resources, render_sheet_png};

const JAPANESE: &str = "吾輩は猫である。名前はまだ無い。どこで生れたかとんと見当がつかぬ。何でも薄暗いじめじめした所で、ニャーニャー泣いていた事だけは記憶している。「吾輩」はここで始めて人間というものを見た。";
const ENGLISH: &str = "The quick brown fox jumps over the lazy dog. Pack my box with five dozen liquor jugs, and wait for the well-known answer. How vexingly quick daft zebras jump!";
const VERTICAL_MIXED: &str =
    "縦書きの文字は、上から下へ並ぶ。English 123 も入る。\n2列目「かっこ」ー";
const KANA: &str = "むかしむかしあるところにおじいさんとおばあさんがすんでいました。おじいさんはやまへしばかりに、おばあさんはかわへせんたくにいきました。ちょっとまって、とおばあさんがいいました。";
const PUSHED_OUT: &str = "一二三四五六七八九十一二三四五六七八っ九十一二三四五六七八九十一二三四五六ー七八九十一二三四五六七八九十一二三四ゃ五";
const MIXED: &str = "sss-zineは、台紙の上にオブジェクトを置き、1枚のPNGの画像として書き出すアプリである。Text objects wrap at the width of the frame, 横書きでも縦書きでも。";

const FRAME: Frame = Frame {
    x: Hundredths::from_pixels(20),
    y: Hundredths::from_pixels(20),
    width: Hundredths::from_pixels(440),
    height: Hundredths::from_pixels(120),
};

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

    fn vertical(self) -> Self {
        Self {
            mode: WritingMode::VerticalRl,
            ..self
        }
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

    fn text_object(&self) -> TextObject {
        let mut text = TextObject::new(
            ObjectId::new(2),
            FRAME,
            NonZeroU32::new(self.font_size).expect("the font size of a sample is not 0"),
            self.mode,
        );
        text.set_text(self.text.to_owned());
        text.set_font_family(self.font_family.map(str::to_owned));
        text.set_format(self.format);
        text
    }

    fn sheet(&self) -> Sheet {
        let frame = FRAME;
        let mut text = self.text_object();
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

fn plain_samples() -> Vec<Sample> {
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
    ]
}

fn samples() -> Vec<Sample> {
    let mut samples = plain_samples();
    samples.extend(samples_of_marks_and_spacing());
    samples.extend(samples_of_squeezed_marks());
    samples.extend(samples_of_columns_like_lines());
    samples
}

const SMALL_KANA: &str = "きょうはがっこうでしゅくだいをだしたよ。ロケットがびゅーんととんでいったー、とおもったら、ちょっとしてからおっこちちゃった。";
const LATIN_WORDS: &str = "Vertical text wraps between English words now, and Pneumonoultramicroscopicsilicovolcanoconiosis is one long word. 日本語 with a half-width space も混ざる。";

fn samples_of_columns_like_lines() -> Vec<Sample> {
    let spaced = |name, align| {
        Sample::new(name, JAPANESE)
            .size(16)
            .vertical()
            .align(align)
            .format(|format| {
                format.letter_spacing =
                    LetterSpacing::new(20).expect("the spacing is in the range");
            })
    };
    vec![
        spaced("vertical_spacing_top", TextAlign::Left),
        spaced("vertical_spacing_center", TextAlign::Center),
        spaced("vertical_spacing_bottom", TextAlign::Right),
        Sample::new("vertical_latin_words", LATIN_WORDS)
            .size(16)
            .vertical(),
        Sample::new("justify_small_kana", SMALL_KANA).align(TextAlign::Justify),
        Sample::new("vertical_justify_small_kana", SMALL_KANA)
            .size(16)
            .vertical()
            .align(TextAlign::Justify),
    ]
}

fn samples_of_squeezed_marks() -> Vec<Sample> {
    vec![
        Sample::new(
            "oikomi_drop_blank",
            "一二三四五六七八九十一二三四五六七。八九十一二三四五六七八九十",
        )
        .size(25)
        .font("Yu Mincho"),
        Sample::new(
            "oikomi_comma_and_full_stop",
            "一二三四五、七八九十一二三四五六七八。九十一二三四五六七八九十",
        )
        .font("Yu Mincho"),
        Sample::new(
            "oikomi_run_of_marks",
            "一二三四五、七八九十一二三四五六七」。八九十一二三四五六七八九十",
        )
        .font("Yu Mincho"),
        Sample::new(
            "oikomi_small_kana",
            "一二、四五六、八九十一二三四五六七八っ九十一二三四五六七八九十",
        )
        .font("Yu Mincho"),
        Sample::new(
            "oikomi_end_bracket",
            "一二、四五六、八九十一二三四五六七「八九十」一二三四五六七八九十",
        )
        .font("Yu Mincho"),
        Sample::new(
            "oidashi_end_bracket",
            "一二三四五六七八九十一二三四五六七「八九十」一二三四五六七八九十",
        ),
        Sample::new(
            "vertical_oikomi_drop_blank",
            "あいうえお。かきくけこさしすせそ",
        )
        .size(21)
        .vertical(),
        Sample::new(
            "vertical_oikomi_full_stop",
            "あ、う、お。かきく、こ。さしすせそ",
        )
        .vertical(),
        Sample::new(
            "vertical_oikomi_run_of_marks",
            "あ、う、」。かきくけこさしすせそ",
        )
        .vertical(),
        Sample::new(
            "vertical_oikomi_end_bracket",
            "あ、う、「おか」きくけこさしすせそ",
        )
        .vertical(),
        Sample::new(
            "vertical_oidashi_small_kana",
            "あいうえおっかきくけこさしすせそ",
        )
        .vertical(),
    ]
}

fn samples_of_marks_and_spacing() -> Vec<Sample> {
    let spacing = |percent| LetterSpacing::new(percent).expect("the spacing is in the range");
    vec![
        Sample::new(
            "line_start_marks",
            "一二三四五六七八九十一二三四五六七八。九十一二三四五六七八九十一二三四五「六」七八九十、一二三四五六七八九十一二三四五六七ー八っ九",
        ),
        Sample::new(
            "url_and_numbers",
            "See https://example.com/path/to/a-long/file-name.html (about 1,000,000 files, 3.14% of them) and [more] e-mail@example.com.",
        ),
        Sample::new(
            "line_start_small_kana",
            "一二三四五六七八九十一二三四五六七八っ九十一二三四五六七八九十一二三四五六ー七八九十一二三四五六七八九十一二三四ゃ五",
        ),
        Sample::new(
            "line_start_run_of_marks",
            "一二三四五六七八九十一二三四五六七八」。九十一二三四五六七八九十一二三四五六！？七八九十一二三四五六七八九十一二…」八",
        ),
        Sample::new("spacing_center", MIXED)
            .align(TextAlign::Center)
            .format(|format| format.letter_spacing = spacing(20)),
        Sample::new("spacing_right", MIXED)
            .align(TextAlign::Right)
            .format(|format| format.letter_spacing = spacing(20)),
        Sample::new("spacing_justify", MIXED)
            .align(TextAlign::Justify)
            .format(|format| format.letter_spacing = spacing(20)),
        Sample::new("spacing_narrow_right", MIXED)
            .align(TextAlign::Right)
            .format(|format| format.letter_spacing = spacing(-10)),
        Sample::new("scale_double", MIXED).size(12).scale(2.),
        Sample::new("scale_half", MIXED).size(48).scale(0.5),
        Sample::new(
            "vertical_start_full_stop",
            "あいうえお。かきくけこ、さしすせそ",
        )
        .vertical(),
        Sample::new(
            "vertical_start_bracket",
            "あいう「え」かきくけ（こ）さしすせそ",
        )
        .vertical(),
        Sample::new(
            "vertical_start_small_kana",
            "あいうえおっかきくけこーさしすせそ",
        )
        .vertical(),
        Sample::new(
            "vertical_end_bracket",
            "あいうえ「お」かきく『け』こさしすせそ",
        )
        .vertical(),
        Sample::new("vertical_paragraph", JAPANESE)
            .size(16)
            .vertical(),
        Sample {
            mode: WritingMode::VerticalRl,
            ..Sample::new("vertical", VERTICAL_MIXED)
        },
        Sample::new("justify_kana", KANA).align(TextAlign::Justify),
        Sample::new("justify_oidashi", PUSHED_OUT).align(TextAlign::Justify),
        Sample::new("vertical_paragraph_center", JAPANESE)
            .size(16)
            .vertical()
            .align(TextAlign::Center),
        Sample::new("vertical_paragraph_bottom", JAPANESE)
            .size(16)
            .vertical()
            .align(TextAlign::Right),
        Sample::new("vertical_paragraph_justify", JAPANESE)
            .size(16)
            .vertical()
            .align(TextAlign::Justify),
        Sample::new("vertical_center", VERTICAL_MIXED)
            .vertical()
            .align(TextAlign::Center),
        Sample::new("vertical_bottom", VERTICAL_MIXED)
            .vertical()
            .align(TextAlign::Right),
        Sample::new("vertical_justify", VERTICAL_MIXED)
            .vertical()
            .align(TextAlign::Justify),
        Sample::new(
            "vertical_justify_oidashi",
            "あいうえおっかきくけこさしすせそ",
        )
        .vertical()
        .align(TextAlign::Justify),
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
        let Ok(old_bytes) = fs::read(before.join(&file)) else {
            println!("{}\tno picture before", sample.name);
            continue;
        };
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

fn skia_paragraph(sample: &Sample) -> Paragraph {
    let size = sample.font_size as f32 * sample.scale;
    let mut fonts = FontCollection::new();
    fonts.set_default_font_manager(FontMgr::default(), None);
    let resources = Resources::with_system_fonts();
    let mut names: Vec<&str> = sample.font_family.into_iter().collect();
    names.extend(resources.fallback_families().iter().map(String::as_str));
    let mut style = TextStyle::new();
    style.set_font_families(&names);
    style.set_font_size(size);
    style.set_font_style(FontStyle::new(
        if sample.format.bold {
            Weight::BOLD
        } else {
            Weight::NORMAL
        },
        Width::NORMAL,
        if sample.format.italic {
            Slant::Italic
        } else {
            Slant::Upright
        },
    ));
    style.set_letter_spacing(size * sample.format.letter_spacing.get() as f32 / 100.);
    if let Some(percent) = sample.format.line_height.get() {
        style.set_height_override(true);
        style.set_height(percent as f32 / 100.);
    }
    let mut paragraph_style = ParagraphStyle::default();
    paragraph_style.set_text_style(&style);
    paragraph_style.set_text_align(match sample.format.align {
        TextAlign::Left => SkTextAlign::Left,
        TextAlign::Center => SkTextAlign::Center,
        TextAlign::Right => SkTextAlign::Right,
        TextAlign::Justify => SkTextAlign::Justify,
    });
    let mut builder = ParagraphBuilder::new(&paragraph_style, fonts);
    builder.push_style(&style);
    builder.add_text(sample.text);
    let mut paragraph = builder.build();
    paragraph.layout(440. * sample.scale + 1.);
    paragraph
}

struct Placed {
    line: usize,
    x: f32,
    baseline: f32,
}

fn skia_places(sample: &Sample) -> HashMap<usize, Placed> {
    let mut places = HashMap::new();
    skia_paragraph(sample).visit(|line, info| {
        let Some(info) = info else { return };
        for (start, position) in info.utf8_starts().iter().zip(info.positions()) {
            let index = sample.text[..*start as usize].encode_utf16().count();
            places.entry(index).or_insert(Placed {
                line,
                x: info.origin().x + position.x,
                baseline: info.origin().y,
            });
        }
    });
    places
}

fn own_places(sample: &Sample) -> HashMap<usize, Placed> {
    let resources = Resources::with_system_fonts();
    let layout = resources.text_layout(&sample.text_object(), sample.scale);
    let geometry = layout.geometry();
    let mut places = HashMap::new();
    for line in 0..geometry.line_count() {
        let (first, last) = geometry.line_ends(line);
        let (_, baseline, _) = geometry.line_edges(line);
        for index in first..last {
            if let Some((left, ..)) = geometry.cell_boxes((index, last)).first() {
                places.entry(index).or_insert(Placed {
                    line,
                    x: *left,
                    baseline,
                });
            }
        }
    }
    places
}

fn measure() {
    println!("sample\tcharacters\ton another line\tlargest shift x\tlargest shift y");
    for sample in samples() {
        if sample.mode != WritingMode::HorizontalTb {
            continue;
        }
        let (old, new) = (skia_places(&sample), own_places(&sample));
        let pairs: Vec<(&Placed, &Placed)> = old
            .iter()
            .filter_map(|(index, old)| Some((old, new.get(index)?)))
            .collect();
        let moved = pairs
            .iter()
            .filter(|(old, new)| old.line != new.line)
            .count();
        let same_line = || pairs.iter().filter(|(old, new)| old.line == new.line);
        let shift_x = same_line()
            .map(|(old, new)| (old.x - new.x).abs())
            .fold(0., f32::max);
        let shift_y = same_line()
            .map(|(old, new)| (old.baseline - new.baseline).abs())
            .fold(0., f32::max);
        println!(
            "{}\t{}/{}\t{moved}\t{shift_x:.2}\t{shift_y:.2}",
            sample.name,
            pairs.len(),
            old.len()
        );
    }
}

fn gaps() {
    println!("sample\tline\tcells\tend\tgaps between the cells");
    for sample in samples() {
        let resources = Resources::with_system_fonts();
        let layout = resources.text_layout(&sample.text_object(), sample.scale);
        let geometry = layout.geometry();
        for line in 0..geometry.line_count() {
            let spans: Vec<(f32, f32)> = geometry
                .cell_boxes(geometry.line_ends(line))
                .iter()
                .map(|edges| {
                    if geometry.is_vertical() {
                        (edges.1, edges.3)
                    } else {
                        (edges.0, edges.2)
                    }
                })
                .collect();
            let gaps: Vec<String> = spans
                .windows(2)
                .map(|pair| format!("{:.2}", pair[1].0 - pair[0].1))
                .collect();
            let end = spans.last().map_or(0., |span| span.1);
            println!(
                "{}\t{line}\t{}\t{end:.2}\t{}",
                sample.name,
                spans.len(),
                gaps.join(" ")
            );
        }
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
        ["measure"] => measure(),
        ["gaps"] => gaps(),
        _ => eprintln!(
            "usage: text_samples render <folder> | compare <before> <after> <out> | measure | gaps"
        ),
    }
}
