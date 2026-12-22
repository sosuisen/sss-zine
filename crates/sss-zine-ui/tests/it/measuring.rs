//! Measures the time and the memory of one zoom step of the sheet with many drawing objects
//! (#268). These tests are ignored, and print their numbers.
//!
//! Run them one at a time, in a release build, on Linux:
//!
//! ```text
//! cargo test -p sss-zine-ui --release --test it measuring:: -- --ignored --nocapture --test-threads=1
//! ```
//!
//! The screen of the tests is drawn by the CPU, as freya-testing draws it. The app draws with
//! the GPU, so its numbers differ. The memory is the peak of the resident memory of the test
//! process above the memory it had before the step, read from `/proc/self/status` after the
//! peak is reset through `/proc/self/clear_refs`. It is only measured on Linux.

use std::{
    fs,
    time::{Duration, Instant},
};

use freya_testing::prelude::*;
use sss_zine_ui::{bitmap_draws, direct_paints};
use tempfile::TempDir;

use super::drawing_picture::{Frame, RED_SQUARE, file_with_drawings, heavy, svg_of};
use super::opening::press_open;
use super::saving::FakeDialog;
use super::sheet_view::{sheet_area, show_sheet_with_dialogs};
use super::zooming::press_with_shortcut_key;

const WINDOW: (f32, f32) = (1024., 768.);
const SHEET_SIDE: u32 = 4000;
const SEEN: u32 = 1700;
const AWAY: u32 = 0;

fn resident_kib(field: &str) -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with(field))?;
    line.split_whitespace().nth(1)?.parse().ok()
}

fn reset_peak() {
    let _ = fs::write("/proc/self/clear_refs", "5");
}

struct Zoomed {
    time: Duration,
    peak_mib: Option<f64>,
    bitmaps: usize,
    direct: usize,
}

fn opened(dir: &TempDir, drawings: &[(Frame, &str)]) -> TestingRunner {
    let path = file_with_drawings(dir.path(), (SHEET_SIDE, SHEET_SIDE), drawings);
    let dialog = FakeDialog::opening(path);
    let mut runner = show_sheet_with_dialogs(dir.path(), WINDOW, (600, 400), 1., dialog.dialogs());
    press_open(&mut runner);
    press_with_shortcut_key(&mut runner, "0");
    let bitmaps = bitmap_draws();
    runner.render();
    let sheet = sheet_area(&runner);
    assert!((sheet.width - SHEET_SIDE as f32).abs() < 1.);
    println!(
        "sheet at ({:.0}, {:.0}), {} bitmaps drawn at 100%",
        sheet.left,
        sheet.top,
        bitmap_draws() - bitmaps
    );
    runner
}

fn zoom_in_once(runner: &mut TestingRunner) -> Zoomed {
    let (bitmaps, direct) = (bitmap_draws(), direct_paints());
    let before = resident_kib("VmRSS:");
    reset_peak();
    let start = Instant::now();
    press_with_shortcut_key(runner, "+");
    runner.render();
    let time = start.elapsed();
    let peak = resident_kib("VmHWM:");
    Zoomed {
        time,
        peak_mib: before
            .zip(peak)
            .map(|(before, peak)| peak.saturating_sub(before) as f64 / 1024.),
        bitmaps: bitmap_draws() - bitmaps,
        direct: direct_paints() - direct,
    }
}

fn frames(count: u32, side: u32, origin: u32) -> Vec<Frame> {
    (0..count)
        .map(|index| Frame {
            x: origin + (index % 10) * 40,
            y: origin + (index / 10) * 40,
            width: side,
            height: side,
        })
        .collect()
}

fn measure(label: &str, frames: &[Frame], svg: &str) {
    let dir = TempDir::new().unwrap();
    let drawings: Vec<(Frame, &str)> = frames.iter().map(|frame| (*frame, svg)).collect();
    let mut runner = opened(&dir, &drawings);
    let zoomed = zoom_in_once(&mut runner);
    let memory = zoomed
        .peak_mib
        .map_or_else(|| "-".to_owned(), |mib| format!("{mib:.0}"));
    println!(
        "| {label} | {} | {:.0} | {memory} | {} | {} |",
        frames.len(),
        zoomed.time.as_secs_f64() * 1000.,
        zoomed.bitmaps,
        zoomed.direct,
    );
}

// 描画オブジェクトの数、大きさ、見えるかを変えて、台紙を100%から125%に1段拡大する時間とメモリーを測る。重い描画オブジェクトである。
#[test]
#[ignore = "measures the zoom, and prints the numbers"]
fn measure_zoom_step_with_heavy_drawings() {
    let svg = heavy(&svg_of(RED_SQUARE));
    println!("| drawings | count | ms | MiB | bitmaps drawn | painted directly |");
    println!("|---|---|---|---|---|---|");
    for count in [1, 10, 50] {
        for (size, side) in [("100px", 100), ("800px", 800)] {
            measure(&format!("{size}, seen"), &frames(count, side, SEEN), &svg);
            measure(
                &format!("{size}, out of the window"),
                &frames(count, side, AWAY),
                &svg,
            );
        }
    }
}

// SVGが1MiB近い重い描画オブジェクトで、台紙を1段拡大する時間とメモリーを測る。SVGの文字列を比べる分が、時間に入る。
#[test]
#[ignore = "measures the zoom, and prints the numbers"]
fn measure_zoom_step_with_svgs_of_one_mib() {
    let padding = format!("<!--{}-->", "x".repeat(1000 * 1024));
    let svg = heavy(&svg_of(&format!("{RED_SQUARE}{padding}")));
    println!("| drawings | count | ms | MiB | bitmaps drawn | painted directly |");
    println!("|---|---|---|---|---|---|");
    for count in [1, 10, 50] {
        measure(
            "100px, SVG of 1000KiB, seen",
            &frames(count, 100, SEEN),
            &svg,
        );
        measure(
            "100px, SVG of 1000KiB, out of the window",
            &frames(count, 100, AWAY),
            &svg,
        );
    }
}
