use freya_testing::prelude::*;
use sss_zine_document::RgbColor;
use sss_zine_ui::{AppExit, MenuBar, MenuCommand};
use tempfile::TempDir;

use super::color_panel::{panel_area, square_at};
use super::format_dialog::{drag, press_choice};
use super::format_shadow::{input, saved_one, show_one, show_one_with_shadow, type_into};
use super::format_spacing::dialog_area;
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, label_area, painted_color, show_sheet,
    show_sheet_with_menu_bar,
};
use super::text::{add_sample_text, click};
use super::waiting::{settle, shown_label_area, wait_until};

const SHADOW: &str = "影";
const SHADOW_COLOR: &str = "影の色";
const COLOR_CODE: &str = "影の色のコード";
const GREY: [u8; 3] = [0x99, 0x99, 0x99];
const RED: [u8; 3] = [200, 30, 40];
const HEX: &str = "HEX";

fn swatch(runner: &TestingRunner) -> Area {
    runner
        .find(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::Button
                && accessibility.builder.label() == Some(SHADOW_COLOR))
            .then(|| area_of(&node))
        })
        .expect("missing the shadow color swatch")
}

fn is_swatch_disabled(runner: &TestingRunner) -> bool {
    runner
        .find(|_, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::Button
                && accessibility.builder.label() == Some(SHADOW_COLOR))
            .then(|| accessibility.builder.is_disabled())
        })
        .expect("missing the shadow color swatch")
}

fn picker(runner: &TestingRunner) -> Option<Area> {
    panel_area(runner)
}

pub(super) fn picker_code(runner: &TestingRunner) -> Option<String> {
    panel_area(runner).map(|_| input(runner, HEX).text)
}

fn press_title(runner: &mut TestingRunner) {
    let dialog = dialog_area(runner);
    click(runner, (dialog.left + 40., dialog.top + 16.));
}

// 影の色の見本のボタンは、影の色のコードの欄の左に、同じ行にある。見本は影の色で塗られ、色のコードの欄に打つと、その色になる。
#[test]
fn swatch_is_left_of_the_code_field_in_the_shadow_color() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_one_with_shadow(&dir);

    let swatch = swatch(&runner);
    let code = input(&runner, COLOR_CODE).area;
    assert!(swatch.right() <= code.left, "{swatch:?} {code:?}");
    assert!(
        (code.top..=code.bottom()).contains(&swatch.center().1),
        "{swatch:?} {code:?}"
    );
    assert_eq!(painted_color(&mut runner, swatch.center()), GREY);

    type_into(&mut runner, COLOR_CODE, "c81e28");

    assert_eq!(painted_color(&mut runner, swatch.center()), RED);
}

// 影がオフの間、影の色の見本のボタンは使えず、影の色より薄く描かれる。薄い色は、影の色と暗いダイアログの背景の間の色である。押しても、色を選ぶ部品は開かない。影をオンにすると、見本は使えるようになる。
#[test]
fn swatch_is_pale_and_opens_no_picker_while_the_shadow_is_off() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_one(&dir);
    let swatch = swatch(&runner);
    assert!(is_swatch_disabled(&runner));
    let dialog = dialog_area(&runner);
    let background = painted_color(&mut runner, (dialog.left + 4., dialog.center().1));
    let painted = painted_color(&mut runner, swatch.center());
    assert!(
        painted
            .iter()
            .zip(GREY)
            .all(|(pale, full)| *pale + 30 < full),
        "{painted:?}"
    );
    assert!(
        painted
            .iter()
            .zip(background)
            .all(|(pale, dialog)| *pale > dialog),
        "{painted:?} {background:?}"
    );

    click(&mut runner, swatch.center());

    assert!(picker(&runner).is_none());
    press_choice(&mut runner, SHADOW);
    assert!(!is_swatch_disabled(&runner));
}

// 影がオフの間も、影の色の見本にマウスを乗せると、「影の色」の名前が出る。乗せる前は、出ていない。
#[test]
fn hovering_the_swatch_shows_its_name_while_the_shadow_is_off() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_one(&dir);
    assert!(is_swatch_disabled(&runner));
    assert!(shown_label_area(&runner, SHADOW_COLOR).is_none());

    let center = swatch(&runner).center();
    runner.move_cursor((f64::from(center.0), f64::from(center.1)));

    wait_until(
        &mut runner,
        "shown: the name of the shadow color",
        |runner| shown_label_area(runner, SHADOW_COLOR).is_some(),
    );
}

// 影の色の見本のボタンを押すと、色を選ぶ部品が開く。色を選ぶと、その場で影の色になり、色のコードの欄も、その色のコードになる。部品の外を押すと、閉じる。
#[test]
fn picked_color_changes_the_shadow_color_and_the_code_field() {
    let dir = TempDir::new().unwrap();
    let (mut runner, saved) = show_one_with_shadow(&dir);
    let swatch = swatch(&runner);
    click(&mut runner, swatch.center());
    picker(&runner).expect("the picker is not open");

    let at = square_at(&runner, (0.95, 0.05));
    click(&mut runner, at);

    let shown = RgbColor::parse(&input(&runner, COLOR_CODE).text).unwrap();
    assert!(
        is_reddish([shown.red(), shown.green(), shown.blue()]),
        "{shown:?}"
    );
    assert_eq!(
        painted_color(&mut runner, swatch.center()),
        [shown.red(), shown.green(), shown.blue()]
    );
    press_title(&mut runner);
    assert!(self::picker(&runner).is_none());
    assert_eq!(saved_one(&mut runner, &saved).4, shown);
}

// 影の色を選ぶ部品を開いたまま、OSのメニューバーの「アプリの設定...」でアプリの設定のダイアログを出すと、部品は閉じる。
#[test]
fn open_shadow_picker_closes_when_a_modal_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = show_sheet_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    );
    add_sample_text(&mut runner);
    press_choice(&mut runner, SHADOW);
    let swatch = swatch(&runner);
    click(&mut runner, swatch.center());
    assert!(picker(&runner).is_some());

    menu_bar.press(MenuCommand::AppSettings);
    settle(&mut runner);

    assert!(label_area(&runner, |text| text == "アプリの設定").is_some());
    assert!(picker(&runner).is_none());
}

fn is_reddish([red, green, blue]: [u8; 3]) -> bool {
    red > 200 && green < 60 && blue < 60
}

// 最小の窓で、影をオンにして、書式のダイアログを300px下へ動かすと、影の色の見本のボタンはダイアログの下に隠れる。中身をホイールで送り、見本のボタンを押すと、色を選ぶパネルは窓の中に描かれ、押して色を選べる。
#[test]
fn shadow_picker_opens_inside_the_smallest_window_and_is_pressed() {
    let dir = TempDir::new().unwrap();
    let window = sss_zine_ui::MIN_WINDOW_SIZE;
    let mut runner = show_sheet(dir.path(), window, (600, 400));
    add_sample_text(&mut runner);
    press_choice(&mut runner, SHADOW);
    // Move the dialog down, so that the swatch is below the window with any font.
    let title = label_area(&runner, |text| text == "文字の書式").unwrap();
    let before = dialog_area(&runner);
    drag(&mut runner, title.center(), (0., 300.), true);
    let dialog = dialog_area(&runner);
    assert!(dialog.top >= before.top + 299., "{before:?} {dialog:?}");
    assert!(dialog.bottom() < swatch(&runner).bottom(), "{dialog:?}");
    for _ in 0..20 {
        if dialog.bottom() >= swatch(&runner).bottom() {
            break;
        }
        let at = (f64::from(dialog.left + 4.), f64::from(dialog.center().1));
        runner.scroll(at, (0., -40.));
        runner.sync_and_update();
    }
    let swatch = swatch(&runner);
    assert!(swatch.bottom() <= dialog.bottom(), "{swatch:?} {dialog:?}");

    click(&mut runner, swatch.center());

    let picker = picker(&runner).expect("the picker is not open");
    assert!(
        picker.left >= 0. && picker.right() <= window.0,
        "{picker:?} {window:?}"
    );
    assert!(
        picker.top >= 0. && picker.bottom() <= window.1,
        "{picker:?} {window:?}"
    );
    let at = square_at(&runner, (0.95, 0.05));
    let painted = painted_color(&mut runner, at);
    assert!(is_reddish(painted), "{painted:?} at {at:?}");
    click(&mut runner, at);
    press_title(&mut runner);
    let shown = RgbColor::parse(&input(&runner, COLOR_CODE).text).unwrap();
    assert!(
        is_reddish([shown.red(), shown.green(), shown.blue()]),
        "{shown:?}"
    );
}

// 影がオンのとき、アプリの設定のダイアログが出ている間も、影の色の見本のボタンは同じ場所に同じ大きさで残り、色のコードの欄も動かない。見本を押しても、色を選ぶ部品は開かない。
#[test]
fn swatch_stays_in_place_and_opens_nothing_while_a_modal_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = show_sheet_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    );
    add_sample_text(&mut runner);
    press_choice(&mut runner, SHADOW);
    let before = (swatch(&runner), input(&runner, COLOR_CODE).area);

    menu_bar.press(MenuCommand::AppSettings);
    wait_until(&mut runner, "the app settings shown", |runner| {
        label_area(runner, |text| text == "アプリの設定").is_some()
    });

    let during = (swatch(&runner), input(&runner, COLOR_CODE).area);
    assert_eq!(during, before);
    click(&mut runner, during.0.center());
    assert!(picker(&runner).is_none());
}

// 影の色のコードの欄に打った色のあとに、色を選ぶ部品を開くと、部品は、その色から始まる。部品の中の色のコードのボタンは、打った色のコードを示す。
#[test]
fn picker_starts_from_the_typed_shadow_color() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_one_with_shadow(&dir);
    type_into(&mut runner, COLOR_CODE, "0000ff");

    let swatch = swatch(&runner);
    click(&mut runner, swatch.center());

    assert_eq!(picker_code(&runner).as_deref(), Some("#0000ff"));
}

// 色を選ぶ部品で続けて2回色を選んでも、部品は開いたままで、部品の中の色のコードは、色のコードの欄と同じである。
#[test]
fn picker_stays_open_and_follows_the_picks() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_one_with_shadow(&dir);
    let swatch = swatch(&runner);
    click(&mut runner, swatch.center());
    picker(&runner).expect("the picker is not open");

    let at = square_at(&runner, (0.95, 0.05));
    click(&mut runner, at);
    let at = square_at(&runner, (0.05, 0.9));
    click(&mut runner, at);

    let code = input(&runner, COLOR_CODE).text;
    assert_eq!(picker_code(&runner), Some(code));
}

// 部品で色を選んで閉じたあと、色のコードの欄に元の色を打ち、部品を開き直すと、部品は、その元の色から始まる。
#[test]
fn picker_starts_from_the_first_color_typed_back_after_a_pick() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_one_with_shadow(&dir);
    let swatch = swatch(&runner);
    click(&mut runner, swatch.center());
    picker(&runner).expect("the picker is not open");
    let at = square_at(&runner, (0.95, 0.05));
    click(&mut runner, at);
    press_title(&mut runner);

    type_into(&mut runner, COLOR_CODE, "999999");
    click(&mut runner, swatch.center());

    assert_eq!(picker_code(&runner).as_deref(), Some("#999999"));
}
