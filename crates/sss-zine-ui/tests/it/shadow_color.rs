use freya_testing::prelude::*;
use sss_zine_core::RgbColor;
use sss_zine_ui::{AppExit, MenuBar, MenuCommand};
use tempfile::TempDir;

use super::format_shadow::{input, saved_one, show_one, type_into};
use super::format_spacing::dialog_area;
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, label_area, painted_color, show_sheet,
    show_sheet_with_menu_bar,
};
use super::text::{add_sample_text, click};
use super::waiting::{settle, wait_until};

const SHADOW_COLOR: &str = "影の色";
const COLOR_CODE: &str = "影の色のコード";
const GREY: [u8; 3] = [0x99, 0x99, 0x99];
const RED: [u8; 3] = [200, 30, 40];
const PICKER_WIDTH: f32 = 220.;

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

fn picker(runner: &TestingRunner) -> Option<Area> {
    let code = label_area(runner, |text| text.starts_with('#') && text.len() == 7)?;
    runner
        .find_many(|node, _| {
            let area = area_of(&node);
            (area.width == PICKER_WIDTH && area.contains(code.center())).then_some(area)
        })
        .into_iter()
        .next()
}

pub(super) fn picker_code(runner: &TestingRunner) -> Option<String> {
    runner.find(|_, element| {
        Label::try_downcast(element)
            .filter(|label| label.text.starts_with('#') && label.text.len() == 7)
            .map(|label| label.text.to_string())
    })
}

fn press_title(runner: &mut TestingRunner) {
    let dialog = dialog_area(runner);
    click(runner, (dialog.left + 40., dialog.top + 16.));
}

// 影の色の見本のボタンは、影の色のコードの欄の左に、同じ行にある。見本は影の色で塗られ、色のコードの欄に打つと、その色になる。
#[test]
fn swatch_is_left_of_the_code_field_in_the_shadow_color() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_one(&dir);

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

// 影の色の見本のボタンを押すと、色を選ぶ部品が開く。色を選ぶと、その場で影の色になり、色のコードの欄も、その色のコードになる。部品の外を押すと、閉じる。
#[test]
fn picked_color_changes_the_shadow_color_and_the_code_field() {
    let dir = TempDir::new().unwrap();
    let (mut runner, saved) = show_one(&dir);
    let swatch = swatch(&runner);
    click(&mut runner, swatch.center());
    let picker = picker(&runner).expect("the picker is not open");

    click(&mut runner, (picker.right() - 18., picker.top + 18.));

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

// 低い窓で、書式のダイアログの中身をホイールで送り、影の色の見本のボタンを押すと、色を選ぶ部品は窓の中に描かれ、押して色を選べる。
#[test]
fn shadow_picker_opens_inside_a_low_window_and_is_pressed() {
    let dir = TempDir::new().unwrap();
    let window = (1024., 400.);
    let mut runner = show_sheet(dir.path(), window, (600, 400));
    add_sample_text(&mut runner);
    let dialog = dialog_area(&runner);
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
    let at = (picker.right() - 18., picker.top + 18.);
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

// アプリの設定のダイアログが出ている間も、影の色の見本のボタンは同じ場所に同じ大きさで残り、色のコードの欄も動かない。見本を押しても、色を選ぶ部品は開かない。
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
    let (mut runner, _) = show_one(&dir);
    type_into(&mut runner, COLOR_CODE, "0000ff");

    let swatch = swatch(&runner);
    click(&mut runner, swatch.center());

    assert_eq!(picker_code(&runner).as_deref(), Some("#0000FF"));
}

// 色を選ぶ部品で続けて2回色を選んでも、部品は開いたままで、部品の中の色のコードは、色のコードの欄と同じである。
#[test]
fn picker_stays_open_and_follows_the_picks() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_one(&dir);
    let swatch = swatch(&runner);
    click(&mut runner, swatch.center());
    let picker = picker(&runner).expect("the picker is not open");

    click(&mut runner, (picker.right() - 18., picker.top + 18.));
    click(&mut runner, (picker.left + 18., picker.top + 130.));

    let code = input(&runner, COLOR_CODE).text.to_uppercase();
    assert_eq!(picker_code(&runner), Some(code));
}

// 部品で色を選んで閉じたあと、色のコードの欄に元の色を打ち、部品を開き直すと、部品は、その元の色から始まる。
#[test]
fn picker_starts_from_the_first_color_typed_back_after_a_pick() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_one(&dir);
    let swatch = swatch(&runner);
    click(&mut runner, swatch.center());
    let picker = picker(&runner).expect("the picker is not open");
    click(&mut runner, (picker.right() - 18., picker.top + 18.));
    press_title(&mut runner);

    type_into(&mut runner, COLOR_CODE, "999999");
    click(&mut runner, swatch.center());

    assert_eq!(picker_code(&runner).as_deref(), Some("#999999"));
}
