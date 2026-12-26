use std::{
    fs,
    path::{Path, PathBuf},
};

use color_picker::EyedropperCursor;
use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_dispatcher::Dispatcher;
use sss_zine_infra::Infra;
use sss_zine_ui::{
    AppExit, Browser, Clock, FileDialogs, FontFamilies, MenuBar, RotateCursor, WindowFrame,
    WindowTitle,
};
use tempfile::TempDir;

use super::language::tr;
use super::text::labelled_areas;
use super::waiting::wait_until;

const CREATE: &str = "作成";
pub(super) const NEW_SHEET: &str = "新規作成";
const SHEET: &str = "台紙";
const IMAGE: &str = "画像";
pub(super) const FONT_FAMILIES: [&str; 3] = ["Sample Serif", "another Sans", "Mono Sample"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Area {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

impl Area {
    pub(super) fn center(&self) -> (f32, f32) {
        (self.left + self.width / 2., self.top + self.height / 2.)
    }

    pub(super) fn right(&self) -> f32 {
        self.left + self.width
    }

    pub(super) fn contains(&self, (x, y): (f32, f32)) -> bool {
        self.left <= x && x <= self.right() && self.top <= y && y <= self.bottom()
    }

    pub(super) fn bottom(&self) -> f32 {
        self.top + self.height
    }
}

pub(super) fn area_of(node: &freya_testing::TestingNode) -> Area {
    let area = node.layout().area;
    Area {
        left: area.min_x(),
        top: area.min_y(),
        width: area.width(),
        height: area.height(),
    }
}

pub(super) fn cancelled_dialogs() -> FileDialogs {
    FileDialogs::new(
        |_| async { None },
        || async { None },
        |_, _| async { None },
        || async { None },
    )
}

pub(super) fn start(settings_dir: &Path, window: (f32, f32), display_scale: f64) -> TestingRunner {
    start_with_dialogs(settings_dir, window, display_scale, cancelled_dialogs())
}

pub(super) fn start_with_dialogs(
    settings_dir: &Path,
    window: (f32, f32),
    display_scale: f64,
    dialogs: FileDialogs,
) -> TestingRunner {
    let families = FontFamilies::new(FONT_FAMILIES.map(str::to_owned));
    start_with_fonts(
        settings_dir,
        (window, display_scale),
        dialogs,
        families,
        Clock::system(),
        AppExit::platform(),
        None,
    )
}

fn start_with_fonts(
    settings_dir: &Path,
    (window, display_scale): ((f32, f32), f64),
    dialogs: FileDialogs,
    families: FontFamilies,
    clock: Clock,
    exit: AppExit,
    menu_bar: Option<MenuBar>,
) -> TestingRunner {
    start_with_infra(
        (Infra::new(settings_dir), None, WindowContexts::default()),
        (window, display_scale),
        dialogs,
        families,
        clock,
        exit,
        menu_bar,
    )
}

#[derive(Default)]
struct WindowContexts {
    frame: Option<WindowFrame>,
    browser: Option<Browser>,
    rotate_cursor: Option<RotateCursor>,
    eyedropper_cursor: Option<EyedropperCursor>,
    title: Option<WindowTitle>,
}

fn start_with_infra(
    (infra, file, contexts): (Infra, Option<PathBuf>, WindowContexts),
    (window, display_scale): ((f32, f32), f64),
    dialogs: FileDialogs,
    families: FontFamilies,
    clock: Clock,
    exit: AppExit,
    menu_bar: Option<MenuBar>,
) -> TestingRunner {
    let dispatcher = Dispatcher::new(infra).with_os_language(Some(tr("ja-JP", "en-US").to_owned()));
    let store = dispatcher.start_with(file);
    let (mut runner, _) = TestingRunner::new(
        move || {
            sss_zine_ui::root(
                store.clone(),
                dispatcher.clone(),
                dialogs.clone(),
                families.clone(),
                clock.clone(),
                exit.clone(),
                menu_bar.clone(),
            )
        },
        window.into(),
        move |runner| {
            if let Some(frame) = contexts.frame {
                runner.provide_root_context(move || frame);
            }
            if let Some(browser) = contexts.browser {
                runner.provide_root_context(move || browser);
            }
            if let Some(rotate_cursor) = contexts.rotate_cursor {
                runner.provide_root_context(move || rotate_cursor);
            }
            if let Some(eyedropper_cursor) = contexts.eyedropper_cursor {
                runner.provide_root_context(move || eyedropper_cursor);
            }
            if let Some(title) = contexts.title {
                runner.provide_root_context(move || title);
            }
        },
        display_scale,
    );
    runner.animation_clock().disable();
    runner
}

pub(super) fn start_with_frame(
    settings_dir: &Path,
    window: (f32, f32),
    frame: WindowFrame,
) -> TestingRunner {
    let families = FontFamilies::new(FONT_FAMILIES.map(str::to_owned));
    let mut runner = start_with_infra(
        (
            Infra::new(settings_dir),
            None,
            WindowContexts {
                frame: Some(frame),
                ..Default::default()
            },
        ),
        (window, 1.),
        cancelled_dialogs(),
        families,
        Clock::system(),
        AppExit::platform(),
        None,
    );
    runner.sync_and_update();
    runner
}

pub(super) fn start_opening(
    settings_dir: &Path,
    window: (f32, f32),
    file: PathBuf,
) -> TestingRunner {
    let families = FontFamilies::new(FONT_FAMILIES.map(str::to_owned));
    let mut runner = start_with_infra(
        (
            Infra::new(settings_dir),
            Some(file),
            WindowContexts::default(),
        ),
        (window, 1.),
        cancelled_dialogs(),
        families,
        Clock::system(),
        AppExit::platform(),
        None,
    );
    runner.sync_and_update();
    runner
}

pub(super) fn start_with_title(
    settings_dir: &Path,
    file: Option<PathBuf>,
    dialogs: FileDialogs,
    title: WindowTitle,
) -> TestingRunner {
    let families = FontFamilies::new(FONT_FAMILIES.map(str::to_owned));
    let mut runner = start_with_infra(
        (
            Infra::new(settings_dir),
            file,
            WindowContexts {
                title: Some(title),
                ..Default::default()
            },
        ),
        ((1024., 768.), 1.),
        dialogs,
        families,
        Clock::system(),
        AppExit::platform(),
        None,
    );
    runner.sync_and_update();
    runner
}

pub(super) fn start_opening_with_rotate_cursor(
    settings_dir: &Path,
    file: PathBuf,
    rotate_cursor: RotateCursor,
) -> TestingRunner {
    let families = FontFamilies::new(FONT_FAMILIES.map(str::to_owned));
    let mut runner = start_with_infra(
        (
            Infra::new(settings_dir),
            Some(file),
            WindowContexts {
                rotate_cursor: Some(rotate_cursor),
                ..Default::default()
            },
        ),
        ((1024., 768.), 1.),
        cancelled_dialogs(),
        families,
        Clock::system(),
        AppExit::platform(),
        None,
    );
    runner.sync_and_update();
    runner
}

pub(super) fn show_sheet(
    settings_dir: &Path,
    window: (f32, f32),
    sheet: (u32, u32),
) -> TestingRunner {
    show_sheet_at_display_scale(settings_dir, window, sheet, 1.)
}

pub(super) fn show_sheet_at_display_scale(
    settings_dir: &Path,
    window: (f32, f32),
    sheet: (u32, u32),
    display_scale: f64,
) -> TestingRunner {
    show_sheet_with_dialogs(
        settings_dir,
        window,
        sheet,
        display_scale,
        cancelled_dialogs(),
    )
}

pub(super) fn show_sheet_with_dialogs(
    settings_dir: &Path,
    window: (f32, f32),
    sheet: (u32, u32),
    display_scale: f64,
    dialogs: FileDialogs,
) -> TestingRunner {
    write_settings(settings_dir, sheet);
    let mut runner = start_new_sheet(settings_dir, window, display_scale, dialogs);
    press_label(&mut runner, tr(CREATE, "Create"));
    runner
}

pub(super) fn show_sheet_with_infra(settings_dir: &Path, infra: Infra) -> TestingRunner {
    show_sheet_with_contexts(settings_dir, infra, WindowContexts::default())
}

pub(super) fn show_sheet_with_eyedropper_cursor(
    settings_dir: &Path,
    eyedropper_cursor: EyedropperCursor,
) -> TestingRunner {
    show_sheet_with_contexts(
        settings_dir,
        Infra::new(settings_dir),
        WindowContexts {
            eyedropper_cursor: Some(eyedropper_cursor),
            ..Default::default()
        },
    )
}

fn show_sheet_with_contexts(
    settings_dir: &Path,
    infra: Infra,
    contexts: WindowContexts,
) -> TestingRunner {
    write_settings(settings_dir, (600, 400));
    let families = FontFamilies::new(FONT_FAMILIES.map(str::to_owned));
    let mut runner = start_with_infra(
        (infra, None, contexts),
        ((1024., 768.), 1.),
        cancelled_dialogs(),
        families,
        Clock::system(),
        AppExit::platform(),
        None,
    );
    runner.sync_and_update();
    press_label(&mut runner, tr(NEW_SHEET, "New"));
    press_label(&mut runner, tr(CREATE, "Create"));
    runner
}

pub(super) fn show_sheet_with_browser(settings_dir: &Path, browser: Browser) -> TestingRunner {
    write_settings(settings_dir, (600, 400));
    let families = FontFamilies::new(FONT_FAMILIES.map(str::to_owned));
    let mut runner = start_with_infra(
        (
            Infra::new(settings_dir),
            None,
            WindowContexts {
                browser: Some(browser),
                ..Default::default()
            },
        ),
        ((1024., 768.), 1.),
        cancelled_dialogs(),
        families,
        Clock::system(),
        AppExit::platform(),
        None,
    );
    runner.sync_and_update();
    press_label(&mut runner, tr(NEW_SHEET, "New"));
    press_label(&mut runner, tr(CREATE, "Create"));
    runner
}

pub(super) fn show_sheet_with_fonts(settings_dir: &Path, families: FontFamilies) -> TestingRunner {
    show_sheet_with_fonts_in(settings_dir, (1024., 768.), families)
}

pub(super) fn show_sheet_with_fonts_in(
    settings_dir: &Path,
    window: (f32, f32),
    families: FontFamilies,
) -> TestingRunner {
    show_sheet_with_fonts_and_clock(settings_dir, window, families, Clock::system())
}

pub(super) fn show_sheet_with_clock(settings_dir: &Path, clock: Clock) -> TestingRunner {
    let families = FontFamilies::new(FONT_FAMILIES.map(str::to_owned));
    show_sheet_with_fonts_and_clock(settings_dir, (1024., 768.), families, clock)
}

fn show_sheet_with_fonts_and_clock(
    settings_dir: &Path,
    window: (f32, f32),
    families: FontFamilies,
    clock: Clock,
) -> TestingRunner {
    write_settings(settings_dir, (600, 400));
    let mut runner = start_with_fonts(
        settings_dir,
        (window, 1.),
        cancelled_dialogs(),
        families,
        clock,
        AppExit::platform(),
        None,
    );
    runner.sync_and_update();
    press_label(&mut runner, tr(NEW_SHEET, "New"));
    press_label(&mut runner, tr(CREATE, "Create"));
    runner
}

pub(super) fn show_sheet_with_exit(
    settings_dir: &Path,
    dialogs: FileDialogs,
    exit: AppExit,
) -> TestingRunner {
    write_settings(settings_dir, (600, 400));
    let families = FontFamilies::new(FONT_FAMILIES.map(str::to_owned));
    let mut runner = start_with_fonts(
        settings_dir,
        ((1024., 768.), 1.),
        dialogs,
        families,
        Clock::system(),
        exit,
        None,
    );
    runner.sync_and_update();
    press_label(&mut runner, tr(NEW_SHEET, "New"));
    press_label(&mut runner, tr(CREATE, "Create"));
    runner
}

pub(super) fn start_with_menu_bar(
    settings_dir: &Path,
    dialogs: FileDialogs,
    exit: AppExit,
    menu_bar: MenuBar,
) -> TestingRunner {
    write_settings(settings_dir, (600, 400));
    let families = FontFamilies::new(FONT_FAMILIES.map(str::to_owned));
    let mut runner = start_with_fonts(
        settings_dir,
        ((1024., 768.), 1.),
        dialogs,
        families,
        Clock::system(),
        exit,
        Some(menu_bar),
    );
    runner.sync_and_update();
    runner
}

pub(super) fn start_empty(
    settings_dir: &Path,
    dialogs: FileDialogs,
    exit: AppExit,
    menu_bar: Option<MenuBar>,
) -> TestingRunner {
    write_settings_without_the_start_screen(settings_dir);
    let families = FontFamilies::new(FONT_FAMILIES.map(str::to_owned));
    let mut runner = start_with_fonts(
        settings_dir,
        ((1024., 768.), 1.),
        dialogs,
        families,
        Clock::system(),
        exit,
        menu_bar,
    );
    runner.sync_and_update();
    runner
}

pub(super) fn write_settings_without_the_start_screen(settings_dir: &Path) {
    fs::write(
        settings_dir.join("settings.json"),
        r##"{"sheet_width": 600, "sheet_height": 400, "background": "#000080", "shows_start_screen": false}"##,
    )
    .unwrap();
}

pub(super) fn show_sheet_with_menu_bar(
    settings_dir: &Path,
    dialogs: FileDialogs,
    exit: AppExit,
    menu_bar: MenuBar,
) -> TestingRunner {
    let mut runner = start_with_menu_bar(settings_dir, dialogs, exit, menu_bar);
    press_label(&mut runner, tr(NEW_SHEET, "New"));
    press_label(&mut runner, tr(CREATE, "Create"));
    runner
}

fn write_settings(settings_dir: &Path, sheet: (u32, u32)) {
    fs::write(
        settings_dir.join("settings.json"),
        format!(
            r#"{{"sheet_width": {}, "sheet_height": {}}}"#,
            sheet.0, sheet.1
        ),
    )
    .unwrap();
}

pub(super) fn start_new_sheet(
    settings_dir: &Path,
    window: (f32, f32),
    display_scale: f64,
    dialogs: FileDialogs,
) -> TestingRunner {
    let mut runner = start_with_dialogs(settings_dir, window, display_scale, dialogs);
    runner.sync_and_update();
    press_label(&mut runner, tr(NEW_SHEET, "New"));
    runner
}

pub(super) fn press_label(runner: &mut TestingRunner, text: &str) {
    let area = label_area(runner, |label| label == text)
        .unwrap_or_else(|| panic!("missing label: {text}"));
    runner.click_cursor((area.center().0 as f64, area.center().1 as f64));
    runner.sync_and_update();
    runner.sync_and_update();
}

pub(super) fn label_area(runner: &TestingRunner, is_wanted: impl Fn(&str) -> bool) -> Option<Area> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        let is_icon = accessibility.builder.role() == AccessibilityRole::SvgRoot
            && accessibility.builder.label().is_some_and(&is_wanted);
        let is_label = Label::try_downcast(element).is_some_and(|label| is_wanted(&label.text));
        (is_icon || is_label).then(|| area_of(&node))
    })
}

pub(super) fn named_areas(runner: &TestingRunner, name: &str) -> Vec<Area> {
    runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        let is_icon = accessibility.builder.role() == AccessibilityRole::SvgRoot
            && accessibility.builder.label() == Some(name);
        let is_label = Label::try_downcast(element).is_some_and(|label| label.text == name);
        (is_icon || is_label).then(|| area_of(&node))
    })
}

pub(super) fn sheet_area(runner: &TestingRunner) -> Area {
    runner
        .find(|node, element| {
            (element.accessibility().builder.label() == Some(SHEET)).then(|| area_of(&node))
        })
        .expect("missing the sheet")
}

pub(super) fn toolbar_area(runner: &TestingRunner) -> Area {
    labelled_areas(runner, tr("ツールバー", "Toolbar"))[0]
}

fn toolbar_bottom(runner: &TestingRunner) -> f32 {
    toolbar_area(runner).bottom()
}

fn scale_percent(runner: &TestingRunner) -> u32 {
    scale_label(runner).1
}

pub(super) fn scale_label(runner: &TestingRunner) -> (Area, u32) {
    let buttons = runner.find_many(|node, element| {
        (element.accessibility().builder.role() == AccessibilityRole::Button)
            .then(|| area_of(&node))
    });
    runner
        .find_many(|node, element| {
            let label = Label::try_downcast(element)?;
            let percent = label.text.strip_suffix('%')?.parse::<u32>().ok()?;
            Some((area_of(&node), percent))
        })
        .into_iter()
        .find(|(area, _)| !buttons.iter().any(|button| is_within(*area, *button)))
        .expect("missing the scale")
}

fn is_within(inner: Area, outer: Area) -> bool {
    inner.left >= outer.left
        && inner.top >= outer.top
        && inner.right() <= outer.right()
        && inner.bottom() <= outer.bottom()
}

pub(super) fn image_areas(runner: &TestingRunner) -> Vec<Area> {
    runner.find_many(|node, element| {
        (element.accessibility().builder.label() == Some(IMAGE)).then(|| area_of(&node))
    })
}

pub(super) fn sheet_is_highlighted(runner: &TestingRunner) -> bool {
    runner
        .find(|_, element| {
            (element.accessibility().builder.label() == Some(SHEET))
                .then(|| !element.style().borders.is_empty())
        })
        .expect("missing the sheet")
}

pub(super) fn send_shift(
    runner: &mut TestingRunner,
    name: KeyboardEventName,
    modifiers: Modifiers,
) {
    runner.send_event(PlatformEvent::Keyboard {
        name,
        key: Key::Named(NamedKey::Shift),
        code: Code::ShiftLeft,
        modifiers,
    });
    runner.sync_and_update();
}

pub(super) fn png(dir: &Path, name: &str, width: u32, height: u32) -> PathBuf {
    let path = dir.join(name);
    image::RgbImage::new(width, height).save(&path).unwrap();
    path
}

pub(super) fn plain_png(dir: &Path, name: &str, size: u32, color: [u8; 3]) -> PathBuf {
    let path = dir.join(name);
    image::RgbImage::from_pixel(size, size, image::Rgb(color))
        .save(&path)
        .unwrap();
    path
}

pub(super) fn painted_color(runner: &mut TestingRunner, at: (f32, f32)) -> [u8; 3] {
    let picture = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    picture.get_pixel(at.0 as u32, at.1 as u32).0
}

pub(super) fn wait_for_color(runner: &mut TestingRunner, at: (f32, f32), color: [u8; 3]) {
    wait_until(runner, &format!("{color:?} painted at {at:?}"), |runner| {
        painted_color(runner, at) == color
    });
}

pub(super) fn send_files(
    runner: &mut TestingRunner,
    name: FileEventName,
    files: &[PathBuf],
    at: (f32, f32),
) {
    runner.send_event(PlatformEvent::File {
        name,
        cursor: (at.0 as f64, at.1 as f64).into(),
        file_paths: files.to_vec(),
    });
    runner.sync_and_update();
    runner.sync_and_update();
}

pub(super) fn drop_files(runner: &mut TestingRunner, files: &[PathBuf], at: (f32, f32)) {
    send_files(runner, FileEventName::FileDrop, files, at);
}

pub(super) fn assert_near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 1.,
        "{actual} is not near {expected}"
    );
}

// ウィンドウより大きい台紙は、全体がウィンドウの中に、ツールバーの下に表示される。
#[test]
fn sheet_larger_than_the_window_is_shown_whole() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (1192, 1684));

    let sheet = sheet_area(&runner);
    assert!(sheet.left >= 0. && sheet.right() <= 1024., "{sheet:?}");
    assert!(
        sheet.top >= toolbar_bottom(&runner) && sheet.bottom() <= 768.,
        "{sheet:?}"
    );
}

// 縮小された台紙は、縦横の比を保つ。
#[test]
fn shrunk_sheet_keeps_its_aspect_ratio() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (1192, 1684));

    let sheet = sheet_area(&runner);
    assert_near(sheet.height, sheet.width * 1684. / 1192.);
}

// オブジェクトパネルに、今の倍率が表示される。台紙は、その倍率の大きさで表示される。
#[test]
fn scale_in_the_panel_is_the_scale_of_the_sheet() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (1192, 1684));

    let percent = scale_percent(&runner);
    let sheet = sheet_area(&runner);
    assert!(percent < 100, "{percent}");
    assert!(
        (sheet.width - 1192. * percent as f32 / 100.).abs() <= 6.,
        "{percent}% and {sheet:?}"
    );
}

// 縦長の台紙は、ツールバーの下の領域の高さいっぱいに表示される。台紙の上と下には、16pxの余白がある。
#[test]
fn tall_sheet_has_a_margin_of_16px_above_and_below() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (1192, 1684));

    let sheet = sheet_area(&runner);
    assert_near(sheet.top - toolbar_bottom(&runner), 16.);
    assert_near(768. - sheet.bottom(), 16.);
}

// 横長の台紙は、オブジェクトパネルの左の領域の、幅いっぱいに表示される。台紙の左と右には、16pxの余白がある。幅1024pxのウィンドウでは、領域の幅は784pxである。
#[test]
fn wide_sheet_has_a_margin_of_16px_on_the_left_and_right() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (3000, 1000));

    let sheet = sheet_area(&runner);
    assert_near(sheet.left, 16.);
    assert_near(784. - sheet.right(), 16.);
}

// 横長の台紙は、ツールバーの下の領域の、上下の中央に置かれる。上と下の余白は等しい。
#[test]
fn wide_sheet_is_centred_vertically_under_the_toolbar() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (3000, 1000));

    let sheet = sheet_area(&runner);
    assert_near(sheet.top - toolbar_bottom(&runner), 768. - sheet.bottom());
}

// ウィンドウより小さい台紙は、拡大されず、100%で表示される。
#[test]
fn sheet_smaller_than_the_window_is_shown_at_full_size() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (300, 200));

    let sheet = sheet_area(&runner);
    assert_near(sheet.width, 300.);
    assert_near(sheet.height, 200.);
    assert_eq!(scale_percent(&runner), 100);
}

// 倍率は、ウィンドウの大きさで決まる。同じ台紙でも、大きいウィンドウでは大きく表示される。
#[test]
fn sheet_is_larger_in_a_larger_window() {
    let small_dir = TempDir::new().unwrap();
    let large_dir = TempDir::new().unwrap();

    let small = show_sheet(small_dir.path(), (800., 600.), (1192, 1684));
    let large = show_sheet(large_dir.path(), (1600., 1200.), (1192, 1684));

    assert!(sheet_area(&large).width > sheet_area(&small).width * 1.5);
}

// 縦長の台紙は、オブジェクトパネルの左の領域の、左右の中央に置かれる。左と右の余白は等しい。幅1024pxのウィンドウでは、領域の幅は784pxである。
#[test]
fn tall_sheet_is_centred_horizontally() {
    let dir = TempDir::new().unwrap();

    let runner = show_sheet(dir.path(), (1024., 768.), (1192, 1684));

    let sheet = sheet_area(&runner);
    assert_near(sheet.left, 784. - sheet.right());
}

// 台紙の上に画像ファイルをドロップすると、画像が、元のピクセルの大きさで、中心をドロップした位置に合わせて表示される。台紙は100%で表示されている。
#[test]
fn image_dropped_on_the_sheet_is_shown_centred_at_the_drop_point() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 200, 100);
    let sheet = sheet_area(&runner);
    let point = (sheet.left + 350., sheet.top + 120.);

    drop_files(&mut runner, &[file], point);

    let images = image_areas(&runner);
    assert_eq!(images.len(), 1);
    assert_near(images[0].width, 200.);
    assert_near(images[0].height, 100.);
    assert_near(images[0].center().0, point.0);
    assert_near(images[0].center().1, point.1);
}

// 画面の拡大率が150%でも、画像の中心はドロップした位置に来る。画像は、台紙と同じく1.5倍の大きさで表示される。
#[test]
fn image_is_centred_at_the_drop_point_on_a_display_scaled_to_150_percent() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_at_display_scale(dir.path(), (1536., 1152.), (600, 400), 1.5);
    let file = png(dir.path(), "sample.png", 200, 100);
    let sheet = sheet_area(&runner);
    assert_near(sheet.width, 900.);
    let point = (sheet.left + 525., sheet.top + 180.);

    drop_files(&mut runner, &[file], point);

    let images = image_areas(&runner);
    assert_eq!(images.len(), 1);
    assert_near(images[0].width, 300.);
    assert_near(images[0].height, 150.);
    assert_near(images[0].center().0, point.0);
    assert_near(images[0].center().1, point.1);
}

// 縮小された台紙では、画像も同じ倍率で縮小され、中心はドロップした位置に来る。
#[test]
fn image_on_a_shrunk_sheet_is_shrunk_at_the_same_scale() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (1192, 1684));
    let file = png(dir.path(), "sample.png", 400, 200);
    let sheet = sheet_area(&runner);
    let scale = sheet.width / 1192.;
    let point = (sheet.left + sheet.width / 4., sheet.top + sheet.height / 3.);

    drop_files(&mut runner, &[file], point);

    let images = image_areas(&runner);
    assert_eq!(images.len(), 1);
    assert_near(images[0].width, 400. * scale);
    assert_near(images[0].height, 200. * scale);
    assert_near(images[0].center().0, point.0);
    assert_near(images[0].center().1, point.1);
}

// 台紙の外にドロップした画像は、台紙の中央に表示される。ツールバーの上と、台紙の左の背景の上で確かめる。
#[test]
fn image_dropped_outside_the_sheet_is_shown_at_the_center_of_the_sheet() {
    let dir = TempDir::new().unwrap();
    let file = png(dir.path(), "sample.png", 200, 100);

    for point in [(500., 5.), (5., 400.)] {
        let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
        let sheet = sheet_area(&runner);

        drop_files(&mut runner, std::slice::from_ref(&file), point);

        let images = image_areas(&runner);
        assert_eq!(images.len(), 1, "{point:?}");
        assert_near(images[0].center().0, sheet.center().0);
        assert_near(images[0].center().1, sheet.center().1);
    }
}

// 重なった画像は、後からドロップした画像が上に描かれる。色の違う5枚の画像（200px×200px）を、40pxずつ右下へずらしてドロップする。それぞれの画像の左上の角の近くでは、その画像と、先にドロップしたすべての画像が重なる。そこに描かれるのは、その画像の色である。
#[test]
fn image_dropped_later_is_painted_over_the_earlier_images() {
    let colors = [
        [255, 0, 0],
        [0, 255, 0],
        [0, 0, 255],
        [255, 255, 0],
        [255, 0, 255],
    ];
    let shifts = [-80., -40., 0., 40., 80.];
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let (x, y) = sheet_area(&runner).center();

    for (index, (color, shift)) in colors.into_iter().zip(shifts).enumerate() {
        let file = plain_png(dir.path(), &format!("sample{index}.png"), 200, color);
        drop_files(&mut runner, &[file], (x + shift, y + shift));
    }
    for (color, shift) in colors.into_iter().zip(shifts) {
        wait_for_color(&mut runner, (x + shift + 90., y + shift - 90.), color);
    }

    for (color, shift) in colors.into_iter().zip(shifts) {
        let corner = (x + shift - 90., y + shift - 90.);
        assert_eq!(painted_color(&mut runner, corner), color, "at {corner:?}");
    }
}

// 半透明の画像は、台紙の色と混ざって描かれる。色が(200, 100, 0)で不透明度が128の画像を、白い台紙にドロップする。重なった所の色は、画像の色と白のほぼ中間の(227, 177, 127)である。
#[test]
fn translucent_image_is_blended_with_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = dir.path().join("sample.png");
    image::RgbaImage::from_pixel(100, 100, image::Rgba([200, 100, 0, 128]))
        .save(&file)
        .unwrap();
    let point = sheet_area(&runner).center();

    drop_files(&mut runner, &[file], point);

    let [red, green, blue] = painted_color(&mut runner, point);
    assert_near(f32::from(red), 227.);
    assert_near(f32::from(green), 177.);
    assert_near(f32::from(blue), 127.);
}

// 2枚目の画像をドロップすると、画像は2つ表示される。
#[test]
fn two_dropped_images_are_both_shown() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let first = png(dir.path(), "first.png", 200, 100);
    let second = png(dir.path(), "second.png", 30, 40);
    let sheet = sheet_area(&runner);

    drop_files(&mut runner, &[first], sheet.center());
    drop_files(&mut runner, &[second], (sheet.left + 50., sheet.top + 50.));

    let images = image_areas(&runner);
    assert_eq!(images.len(), 2);
    assert_near(images[0].width, 200.);
    assert_near(images[1].width, 30.);
}

// 置ける形式（PNG、JPEG、BMP、GIF、WebP）でないファイルと、複数のファイルは、ドロップしても何も表示されない。
#[test]
fn files_that_are_not_accepted_show_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let text = dir.path().join("sample.txt");
    fs::write(&text, "sample").unwrap();
    let first = png(dir.path(), "first.png", 200, 100);
    let second = png(dir.path(), "second.png", 30, 40);
    let center = sheet_area(&runner).center();

    drop_files(&mut runner, &[text], center);
    drop_files(&mut runner, &[first, second], center);

    assert!(image_areas(&runner).is_empty());
}

// ファイルがウィンドウの上にドラッグされている間、台紙の枠が強調される。ドラッグの前は、強調されていない。
#[test]
fn sheet_is_highlighted_while_a_file_is_dragged_over_the_window() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 200, 100);
    assert!(!sheet_is_highlighted(&runner));

    send_files(&mut runner, FileEventName::FileHover, &[file], (5., 5.));

    assert!(sheet_is_highlighted(&runner));
}

// ファイルがウィンドウの外へ出ると、台紙の枠の強調は消える。
#[test]
fn highlight_ends_when_the_file_leaves_the_window() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 200, 100);
    send_files(&mut runner, FileEventName::FileHover, &[file], (5., 5.));

    send_files(
        &mut runner,
        FileEventName::FileHoverCancelled,
        &[],
        (5., 5.),
    );

    assert!(!sheet_is_highlighted(&runner));
}

// ファイルをドロップすると、台紙の枠の強調は消える。
#[test]
fn highlight_ends_when_the_file_is_dropped() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 200, 100);
    let center = sheet_area(&runner).center();
    send_files(
        &mut runner,
        FileEventName::FileHover,
        std::slice::from_ref(&file),
        center,
    );

    drop_files(&mut runner, &[file], center);

    assert!(!sheet_is_highlighted(&runner));
}

// オブジェクトパネルの台紙の行にファイルをドロップしても、台紙の枠の強調は消える。
#[test]
fn highlight_ends_when_the_file_is_dropped_on_the_sheet_row() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    let file = png(dir.path(), "sample.png", 200, 100);
    let row = label_area(&runner, |label| label == SHEET)
        .expect("missing the row of the sheet")
        .center();
    send_files(
        &mut runner,
        FileEventName::FileHover,
        std::slice::from_ref(&file),
        row,
    );
    assert!(sheet_is_highlighted(&runner));

    drop_files(&mut runner, &[file], row);

    assert!(!sheet_is_highlighted(&runner));
}

pub(super) fn has_sheet_size(runner: &TestingRunner, width: u32, height: u32) -> bool {
    [("W:", width), ("H:", height)]
        .into_iter()
        .all(|(name, value)| {
            let value = format!("{value}px");
            let row = |text: &str| {
                runner.find_many(|node, element| {
                    Label::try_downcast(element)
                        .filter(|label| label.text == text)
                        .map(|_| area_of(&node).center().1)
                })
            };
            let values = row(&value);
            row(name)
                .into_iter()
                .any(|y| values.iter().any(|other| (other - y).abs() < 1.))
        })
}
