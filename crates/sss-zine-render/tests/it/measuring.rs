//! Measures the time and the memory of drawing a sheet as a PNG (#93) and of comparing the SVGs
//! of the drawing objects (#268). These tests are ignored, and print their numbers.
//!
//! Run them one at a time, in a release build, on Linux:
//!
//! ```text
//! cargo test -p sss-zine-render --release --test it measuring:: -- --ignored --nocapture --test-threads=1
//! ```
//!
//! The export is measured as `render_sheet_png` does it. The time of drawing is the time of
//! `render_sheet_png` less the time of encoding the same pixels as a PNG again.
//!
//! The memory is the peak of the resident memory of the test process above the memory it had
//! before the step. It is read from `/proc/self/status`, after the peak is reset through
//! `/proc/self/clear_refs`, so it is only measured on Linux.

use std::{
    fs,
    hint::black_box,
    time::{Duration, Instant},
};

use image::{Rgba, RgbaImage};
use skia_safe::{Data, EncodedImageFormat, Image};
use sss_zine_document::{DrawingObject, Frame, Object, Sheet, WritingMode};
use sss_zine_render::{Resources, render_sheet_png};

use super::support::{drawing_object, image_object, sheet_of, text_object};

const MIB: f64 = 1024. * 1024.;

fn resident_kib(field: &str) -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with(field))?;
    line.split_whitespace().nth(1)?.parse().ok()
}

fn reset_peak() {
    let _ = fs::write("/proc/self/clear_refs", "5");
}

struct Step {
    time: Duration,
    peak_mib: Option<f64>,
}

fn measured<T>(work: impl FnOnce() -> T) -> (T, Step) {
    let before = resident_kib("VmRSS:");
    reset_peak();
    let start = Instant::now();
    let value = work();
    let time = start.elapsed();
    let peak = resident_kib("VmHWM:");
    let peak_mib = before
        .zip(peak)
        .map(|(before, peak)| peak.saturating_sub(before) as f64 * 1024. / MIB);
    (value, Step { time, peak_mib })
}

fn shown(step: &Step) -> String {
    let memory = step
        .peak_mib
        .map_or_else(|| "-".to_owned(), |mib| format!("{mib:.0}"));
    format!("{:.0} | {memory}", step.time.as_secs_f64() * 1000.)
}

fn heavy_svg() -> String {
    let rects: String = (0..600)
        .map(|index| {
            format!(
                r#"<rect x="{}" y="{}" width="3" height="3" fill="rgb({},{},200)"/>"#,
                index % 30,
                index / 30,
                index % 256,
                (index * 7) % 256,
            )
        })
        .collect();
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="30" height="20" viewBox="0 0 30 20">{rects}</svg>"#
    )
}

fn noise(side: u32) -> RgbaImage {
    RgbaImage::from_fn(side, side, |x, y| {
        let seed = x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503);
        let [red, green, blue, _] = seed.to_le_bytes();
        Rgba([red, green, blue, 255])
    })
}

#[derive(Clone, Copy)]
enum Frames {
    Sheet,
    HalfOutside,
}

fn drawings(count: u64, side: u32, frames: Frames) -> Vec<Object> {
    let side = i64::from(side);
    let frame = match frames {
        Frames::Sheet => Frame::whole(0, 0, side, side),
        Frames::HalfOutside => Frame::whole(-side / 2, -side / 2, side * 2, side * 2),
    };
    let svg = heavy_svg();
    (1..=count)
        .map(|id| drawing_object(id, frame, &svg))
        .collect()
}

fn with_image_and_text(mut objects: Vec<Object>, side: u32) -> Vec<Object> {
    let quarter = i64::from(side / 4);
    objects.push(image_object(
        100,
        Frame::whole(quarter, quarter, quarter * 2, quarter * 2),
        &noise(2048),
    ));
    objects.push(Object::Text(text_object(
        101,
        Frame::whole(0, 0, quarter * 4, quarter),
        (side / 32).max(12),
        WritingMode::HorizontalTb,
        &"sss-zine の書き出しを測る。".repeat(20),
    )));
    objects
}

fn export(sheet: &Sheet, label: &str) {
    let (rendered, exporting) = measured(|| render_sheet_png(sheet, 1.).unwrap());
    let image = Image::from_encoded(Data::new_copy(rendered.png())).unwrap();
    let image = image.make_raster_image(None, None).unwrap();
    let (png, encoding) = measured(|| image.encode(None, EncodedImageFormat::PNG, None).unwrap());
    let drawing = exporting.time.saturating_sub(encoding.time);
    println!(
        "\n| {} | {label} | {:.0} | {} | {} | {:.1} |",
        rendered.width(),
        drawing.as_secs_f64() * 1000.,
        shown(&encoding),
        shown(&exporting),
        png.size() as f64 / MIB,
    );
    black_box(rendered);
}

fn export_cases(side: u32, counts: &[u64]) {
    println!(
        "| side | objects | draw ms | encode ms | encode MiB | render_sheet_png ms | render_sheet_png MiB | PNG MiB |"
    );
    println!("|---|---|---|---|---|---|---|---|");
    for &count in counts {
        export(
            &sheet_of(side, side, drawings(count, side, Frames::Sheet)),
            &format!("{count} drawings"),
        );
    }
    for &count in counts.iter().filter(|count| **count > 0) {
        export(
            &sheet_of(side, side, drawings(count, side, Frames::HalfOutside)),
            &format!("{count} drawings, half of each side outside"),
        );
    }
    let count = counts
        .iter()
        .copied()
        .min_by_key(|count| count.abs_diff(1))
        .unwrap_or(0);
    export(
        &sheet_of(
            side,
            side,
            with_image_and_text(drawings(count, side, Frames::Sheet), side),
        ),
        &format!("{count} drawings, an image of 2048², a text"),
    );
}

// 1024pxの台紙のPNGの書き出しの時間とメモリーを測る。描画オブジェクトは0、1、10個である。
#[test]
#[ignore = "measures the export, and prints the numbers"]
fn measure_png_export_of_1024() {
    export_cases(1024, &[0, 1, 10]);
}

// 4096pxの台紙のPNGの書き出しの時間とメモリーを測る。描画オブジェクトは0、1、10個である。
#[test]
#[ignore = "measures the export, and prints the numbers"]
fn measure_png_export_of_4096() {
    export_cases(4096, &[0, 1, 10]);
}

// 8192pxの台紙のPNGの書き出しの時間とメモリーを測る。描画オブジェクトは0、1、10個である。
#[test]
#[ignore = "measures the export, and prints the numbers"]
fn measure_png_export_of_8192() {
    export_cases(8192, &[0, 1, 10]);
}

// いちばん大きい16384pxの台紙のPNGの書き出しの時間とメモリーを測る。描画オブジェクトは0個と1個である。
#[test]
#[ignore = "measures the export, and prints the numbers"]
fn measure_png_export_of_16384() {
    export_cases(16384, &[0, 1]);
}

// いちばん大きい16384pxの台紙に、台紙いっぱいの描画オブジェクトを10個置いたときの、PNGの書き出しの時間とメモリーを測る。
#[test]
#[ignore = "measures the export, and prints the numbers"]
fn measure_png_export_of_16384_with_ten_drawings() {
    let side = 16384;
    export(
        &sheet_of(side, side, drawings(10, side, Frames::Sheet)),
        "10 drawings",
    );
}

fn svg_of_length(length: usize, variant: usize) -> String {
    let head = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10" viewBox="0 0 10 10"><rect width="{}" height="10" fill="red"/><!--"#,
        variant % 10 + 1
    );
    let tail = "--></svg>";
    let padding = "x".repeat(length.saturating_sub(head.len() + tail.len()));
    format!("{head}{padding}{tail}")
}

fn remade(object: &Object) -> Object {
    let Object::Drawing(drawing) = object else {
        unreachable!()
    };
    Object::Drawing(DrawingObject::new(
        drawing.id(),
        drawing.plugin().to_owned(),
        drawing.plugin_version(),
        Vec::new(),
        drawing.svg().unwrap().to_owned(),
        drawing.frame(),
    ))
}

fn prepare_time(first: &Sheet, next: &Sheet) -> Duration {
    let resources = Resources::with_system_fonts();
    resources.prepare(first);
    let start = Instant::now();
    for _ in 0..100 {
        resources.prepare(black_box(next));
    }
    start.elapsed() / 100
}

// 描画オブジェクトのSVGを比べて、描き直すかを決める処理（`Resources::prepare`）の時間を測る。SVGは最大1MiBで、描画オブジェクトは1、10、50個である。台紙を複製したときと、同じSVGの文字列から作り直したときを測る。
#[test]
#[ignore = "measures the comparison, and prints the numbers"]
fn measure_svg_comparison() {
    println!(
        "| drawings | SVG KiB | prepare µs, copy of the sheet | prepare µs, sheet made again |"
    );
    println!("|---|---|---|---|");
    for count in [1_u64, 10, 50] {
        for kib in [1_usize, 64, 1023] {
            let objects: Vec<Object> = (1..=count)
                .map(|id| {
                    drawing_object(
                        id,
                        Frame::whole(0, 0, 100, 100),
                        &svg_of_length(kib * 1024, id as usize),
                    )
                })
                .collect();
            let sheet = sheet_of(1000, 1000, objects.clone());
            let copy = sheet.clone();
            let again = sheet_of(1000, 1000, objects.iter().map(remade).collect());
            println!(
                "| {count} | {kib} | {:.1} | {:.1} |",
                prepare_time(&sheet, &copy).as_secs_f64() * 1_000_000.,
                prepare_time(&sheet, &again).as_secs_f64() * 1_000_000.,
            );
        }
    }
}
