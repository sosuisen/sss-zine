use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::SHORTCUT_KEY;
use super::leaving::has_label;
use super::sheet_settings::show_settings;
use super::sheet_view::{assert_near, sheet_area, show_sheet};

const WINDOW: (f32, f32) = (1024., 768.);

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

fn press_with_shortcut_key(runner: &mut TestingRunner, character: &str) {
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
