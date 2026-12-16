use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::SHORTCUT_KEY;
use super::leaving::has_label;
use super::sheet_settings::show_settings;
use super::sheet_view::{assert_near, label_area, sheet_area, show_sheet, toolbar_area};
use super::text::press_add_text;
use super::typing::shown_texts;

const WINDOW: (f32, f32) = (1024., 768.);
const FIT: &str = "ウィンドウに合わせる";

fn key_down(runner: &mut TestingRunner, key: Key, modifiers: Modifiers) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key,
        code: Code::Unidentified,
        modifiers,
    });
    runner.sync_and_update();
    runner.sync_and_update();
}

pub(super) fn press_with_shortcut_key(runner: &mut TestingRunner, character: &str) {
    key_down(runner, Key::Character(character.to_owned()), SHORTCUT_KEY);
}

// ショートカットのキー（macOSではCmd、ほかのOSではCtrl）を押しながら「+」を打つと、台紙が1段大きく表示される。100%の台紙は125%になり、パネルの倍率も125%になる。
#[test]
fn shortcut_key_and_plus_zoom_in() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (300, 200));

    press_with_shortcut_key(&mut runner, "+");

    assert_near(sheet_area(&runner).width, 375.);
    assert!(has_label(&runner, "125%"));
}

// ショートカットのキーを押しながら「=」（USキーボードの「+」のキー）か「;」（JISキーボードの「+」のキー）を打っても、台紙が1段大きく表示される。
#[test]
fn shortcut_key_and_the_keys_of_plus_zoom_in() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (300, 200));

    press_with_shortcut_key(&mut runner, "=");
    assert_near(sheet_area(&runner).width, 375.);

    press_with_shortcut_key(&mut runner, ";");
    assert_near(sheet_area(&runner).width, 450.);
}

// ショートカットのキーを押しながら「-」を打つと、台紙が1段小さく表示される。100%の台紙は75%になる。
#[test]
fn shortcut_key_and_minus_zoom_out() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (300, 200));

    press_with_shortcut_key(&mut runner, "-");

    assert_near(sheet_area(&runner).width, 225.);
    assert!(has_label(&runner, "75%"));
}

// ショートカットのキーを押しながら「0」を打つと、台紙が100%で表示される。
#[test]
fn shortcut_key_and_zero_show_the_sheet_at_100_percent() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (1192, 1684));
    assert!(sheet_area(&runner).width < 1192.);

    press_with_shortcut_key(&mut runner, "0");

    assert_near(sheet_area(&runner).width, 1192.);
}

// ショートカットのキーを押しながら「9」を打つと、台紙が、全体の収まる倍率に戻る。100%にした1192px×1684pxの台紙は、初めの幅に戻る。
#[test]
fn shortcut_key_and_nine_fit_the_sheet_to_the_view() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (1192, 1684));
    let fitted = sheet_area(&runner).width;
    press_with_shortcut_key(&mut runner, "0");
    assert_near(sheet_area(&runner).width, 1192.);

    press_with_shortcut_key(&mut runner, "9");

    assert_near(sheet_area(&runner).width, fitted);
}

// ショートカットのキーを押さずに「9」を打っても、倍率は変わらない。
#[test]
fn nine_without_the_shortcut_key_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (1192, 1684));
    press_with_shortcut_key(&mut runner, "0");

    key_down(
        &mut runner,
        Key::Character("9".to_owned()),
        Modifiers::default(),
    );

    assert_near(sheet_area(&runner).width, 1192.);
}

// ショートカットのキーを押さずに「+」「-」「0」を打っても、倍率は変わらない。
#[test]
fn keys_without_the_shortcut_key_change_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (300, 200));

    for character in ["+", "-", "0"] {
        key_down(
            &mut runner,
            Key::Character(character.to_owned()),
            Modifiers::default(),
        );
    }

    assert_near(sheet_area(&runner).width, 300.);
}

// 台紙の設定のダイアログのような、モーダルなダイアログが出ている間は、ショートカットのキーと「+」を打っても、倍率は変わらない。
#[test]
fn keys_change_nothing_while_a_modal_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);

    press_with_shortcut_key(&mut runner, "+");

    assert_near(sheet_area(&runner).width, 600.);
}

fn shortcut_key() -> Key {
    if SHORTCUT_KEY == Modifiers::META {
        Key::Named(NamedKey::Meta)
    } else {
        Key::Named(NamedKey::Control)
    }
}

fn hold_shortcut_key(runner: &mut TestingRunner) {
    key_down(runner, shortcut_key(), SHORTCUT_KEY);
}

pub(super) fn release_shortcut_key(runner: &mut TestingRunner) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyUp,
        key: shortcut_key(),
        code: Code::Unidentified,
        modifiers: SHORTCUT_KEY,
    });
    runner.sync_and_update();
}

fn turn_wheel(runner: &mut TestingRunner, at: (f32, f32), delta_y: f64) {
    runner.scroll((f64::from(at.0), f64::from(at.1)), (0., delta_y));
    runner.sync_and_update();
}

// ショートカットのキーを押したままホイールを奥へ回すと、台紙が1段大きく表示され、マウスポインターの下の台紙の点は動かない。手前へ回すと、1段小さくなり、元の位置に戻る。
#[test]
fn shortcut_key_and_wheel_zoom_at_the_pointer() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (3000, 2000));
    press_with_shortcut_key(&mut runner, "0");
    let before = sheet_area(&runner);
    let pointer = (before.center().0 + 100., before.center().1 + 80.);
    hold_shortcut_key(&mut runner);

    turn_wheel(&mut runner, pointer, 53.);

    let zoomed = sheet_area(&runner);
    assert_near(zoomed.width, 3750.);
    assert_near(zoomed.left, pointer.0 - (pointer.0 - before.left) * 1.25);
    assert_near(zoomed.top, pointer.1 - (pointer.1 - before.top) * 1.25);

    turn_wheel(&mut runner, pointer, -53.);

    let back = sheet_area(&runner);
    assert_near(back.width, 3000.);
    assert_near(back.left, before.left);
    assert_near(back.top, before.top);
}

// ショートカットのキーを押したことは、修飾キーの印がまだ付いていない知らせでも覚え、ホイールで倍率が変わる。macOSでは、修飾キーの印があとから付くためである。
#[test]
fn shortcut_key_pressed_without_its_modifier_still_zooms_with_the_wheel() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (300, 200));
    let center = sheet_area(&runner).center();
    key_down(&mut runner, shortcut_key(), Modifiers::empty());

    turn_wheel(&mut runner, center, 53.);

    assert!(sheet_area(&runner).width > 300.);
}

// ショートカットのキーを押さずにホイールを回しても、倍率は変わらない。キーを離した後に回しても、変わらない。
#[test]
fn wheel_without_the_shortcut_key_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (300, 200));
    let center = sheet_area(&runner).center();

    turn_wheel(&mut runner, center, 53.);
    assert_near(sheet_area(&runner).width, 300.);

    hold_shortcut_key(&mut runner);
    release_shortcut_key(&mut runner);
    turn_wheel(&mut runner, center, 53.);
    assert_near(sheet_area(&runner).width, 300.);
}

// ショートカットのキーを押したまま、ほかのキーを押して離しても、ホイールで倍率を変えられる。
#[test]
fn wheel_zooms_after_another_key_is_released_with_the_shortcut_key_held() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (300, 200));
    let center = sheet_area(&runner).center();
    hold_shortcut_key(&mut runner);
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyUp,
        key: Key::Character("a".to_owned()),
        code: Code::KeyA,
        modifiers: SHORTCUT_KEY,
    });
    runner.sync_and_update();

    turn_wheel(&mut runner, center, 53.);

    assert_near(sheet_area(&runner).width, 375.);
}

// キーで倍率を変えると、表示の領域の中央の下の台紙の点は動かない。ホイールで中央から外れた所を拡大してから、キーで拡大して確かめる。
#[test]
fn keys_zoom_around_the_center_of_the_view() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (3000, 2000));
    press_with_shortcut_key(&mut runner, "0");
    let start = sheet_area(&runner);
    hold_shortcut_key(&mut runner);
    turn_wheel(
        &mut runner,
        (start.center().0 + 100., start.center().1 + 80.),
        53.,
    );
    release_shortcut_key(&mut runner);
    let toolbar = toolbar_area(&runner);
    let center = (toolbar.center().0, (toolbar.bottom() + WINDOW.1) / 2.);
    let before = sheet_area(&runner);

    press_with_shortcut_key(&mut runner, "+");

    let after = sheet_area(&runner);
    assert_near(after.width, 4500.);
    assert_near(after.left, center.0 - (center.0 - before.left) * 1.5 / 1.25);
    assert_near(after.top, center.1 - (center.1 - before.top) * 1.5 / 1.25);
}

// テキストオブジェクトの文字を打っている間も、ショートカットのキーと「=」で拡大する。文字は入らない。
#[test]
fn shortcut_key_and_equals_zoom_in_while_a_text_is_typed() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    press_add_text(&mut runner);

    press_with_shortcut_key(&mut runner, "=");

    assert_near(sheet_area(&runner).width, 750.);
    assert_eq!(shown_texts(&runner)[0].characters, "");
}

// テキストオブジェクトの文字を打っている間も、ショートカットのキーと「9」で、全体の収まる倍率に戻る。文字は入らない。
#[test]
fn shortcut_key_and_nine_fit_the_sheet_while_a_text_is_typed() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (600, 400));
    press_add_text(&mut runner);
    press_with_shortcut_key(&mut runner, "=");
    assert_near(sheet_area(&runner).width, 750.);

    press_with_shortcut_key(&mut runner, "9");

    assert_near(sheet_area(&runner).width, 600.);
    assert_eq!(shown_texts(&runner)[0].characters, "");
}

fn press_button(runner: &mut TestingRunner, text: &str) {
    let (x, y) = label_area(runner, |label| label == text)
        .unwrap_or_else(|| panic!("missing button: {text}"))
        .center();
    runner.click_cursor((f64::from(x), f64::from(y)));
    runner.sync_and_update();
    runner.sync_and_update();
}

// オブジェクトパネルの「＋」と「－」のボタンで、台紙が1段ずつ大きく、小さく表示される。「100%」のボタンで、100%に戻る。
#[test]
fn zoom_buttons_in_the_panel_change_the_scale() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (300, 200));

    press_button(&mut runner, "＋");
    assert_near(sheet_area(&runner).width, 375.);
    press_button(&mut runner, "＋");
    assert_near(sheet_area(&runner).width, 450.);
    press_button(&mut runner, "－");
    assert_near(sheet_area(&runner).width, 375.);
    press_button(&mut runner, "100%");
    assert_near(sheet_area(&runner).width, 300.);
}

// オブジェクトパネルの「ウィンドウに合わせる」のボタンで、台紙が、全体の収まる倍率に戻る。
#[test]
fn fit_button_in_the_panel_fits_the_sheet_to_the_view() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (1192, 1684));
    let fitted = sheet_area(&runner).width;
    press_button(&mut runner, "100%");
    assert_near(sheet_area(&runner).width, 1192.);

    press_button(&mut runner, FIT);

    assert_near(sheet_area(&runner).width, fitted);
}

// モーダルなダイアログが出ている間は、ショートカットのキーを押したままホイールを回しても、倍率は変わらない。横に回したホイールでも、変わらない。
#[test]
fn wheel_changes_nothing_while_a_modal_dialog_is_shown_or_sideways() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    let center = sheet_area(&runner).center();
    hold_shortcut_key(&mut runner);

    turn_wheel(&mut runner, center, 53.);
    assert_near(sheet_area(&runner).width, 600.);

    press_button(&mut runner, "閉じる");
    hold_shortcut_key(&mut runner);
    runner.scroll((f64::from(center.0), f64::from(center.1)), (53., 0.));
    runner.sync_and_update();
    assert_near(sheet_area(&runner).width, 600.);
}

// オブジェクトパネルの今の倍率は、「－」のボタンの左に、同じ列で表示される。
#[test]
fn scale_is_shown_left_of_the_zoom_out_button_in_the_same_row() {
    let dir = TempDir::new().unwrap();
    let runner = show_sheet(dir.path(), WINDOW, (300, 200));

    let (scale, _) = super::sheet_view::scale_label(&runner);
    let zoom_out = label_area(&runner, |label| label == "－").unwrap();

    assert!(
        scale.left + scale.width <= zoom_out.left,
        "{scale:?} {zoom_out:?}"
    );
    let (_, scale_middle) = scale.center();
    let (_, button_middle) = zoom_out.center();
    assert_near(scale_middle, button_middle);
}

// 表示倍率がいちばん大きい800%でも、倍率の行は、オブジェクトパネルの中に収まる。
#[test]
fn zoom_row_fits_in_the_panel_at_800_percent() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (300, 200));
    for _ in 0..12 {
        press_button(&mut runner, "＋");
    }

    let (scale, percent) = super::sheet_view::scale_label(&runner);
    let fit = label_area(&runner, |label| label == "ウィンドウに合わせる").unwrap();
    let panel = super::object_panel::panel_area(&runner);
    assert_eq!(percent, 800);
    assert!(scale.left >= panel.left, "{scale:?} {panel:?}");
    assert!(
        fit.left + fit.width <= panel.left + panel.width,
        "{fit:?} {panel:?}"
    );
}

// 表示倍率の桁が変わっても、倍率の右のボタンは横に動かない。
#[test]
fn zoom_buttons_stay_in_place_when_the_scale_changes_its_digits() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (300, 200));
    let plus_left =
        |runner: &TestingRunner| label_area(runner, |label| label == "＋").unwrap().left;
    press_button(&mut runner, "－");
    press_button(&mut runner, "－");
    let (_, small) = super::sheet_view::scale_label(&runner);
    let before = plus_left(&runner);

    for _ in 0..12 {
        press_button(&mut runner, "＋");
    }

    let (_, large) = super::sheet_view::scale_label(&runner);
    assert!(small < 100 && large == 800, "{small} {large}");
    assert_near(plus_left(&runner), before);
}

// 倍率の行の「－」「＋」「100%」「ウィンドウに合わせる」のボタンは、上の端と下の端がそろい、パネルの中に収まる。文字は、ボタンの縦の真ん中にある。
#[test]
fn zoom_buttons_have_one_height_and_stay_in_the_panel() {
    use super::deselecting::button;
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (300, 200));
    for _ in 0..12 {
        press_button(&mut runner, "＋");
    }

    let panel = super::object_panel::panel_area(&runner);
    let fit = button(&runner, "ウィンドウに合わせる").area;
    for name in ["－", "＋", "100%"] {
        let area = button(&runner, name).area;
        let text = label_area(&runner, |label| label == name).unwrap();
        assert_near(area.top, fit.top);
        assert_near(area.height, fit.height);
        assert_near(text.center().1, area.center().1);
        assert!(area.left >= panel.left, "{name} {area:?} {panel:?}");
    }
    assert!(
        fit.left + fit.width <= panel.left + panel.width,
        "{fit:?} {panel:?}"
    );
}
