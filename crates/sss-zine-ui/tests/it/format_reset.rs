use freya_testing::prelude::*;
use tempfile::TempDir;

use super::delete_key::has_caret;
use super::format_dialog::{
    BOLD, CENTER, ITALIC, PLAIN, SETTINGS, STYLED, press_choice, show_with_text, shown_format,
};
use super::format_spacing::{dialog_area, input, replace};
use super::keyboard;
use super::language::{in_each_language, tr};
use super::saving::FakeDialog;
use super::selection::click_item;
use super::sheet_size_dialog::group_area;
use super::sheet_view::{Area, area_of, label_area};
use super::text::click;
use super::undo_keys::undo;
use super::waiting::{click_into_field, focused_role};

const SPACING: &str = "文字の間隔";
const FONT_SIZE: &str = "フォントサイズ";

struct Reset {
    area: Area,
    is_disabled: bool,
}

fn reset_button(runner: &TestingRunner) -> Reset {
    let name = tr("書式リセット", "Reset format");
    let label = label_area(runner, |text| text == name).expect("missing the reset button");
    runner
        .find_many(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::Button).then(|| Reset {
                area: area_of(&node),
                is_disabled: accessibility.builder.is_disabled(),
            })
        })
        .into_iter()
        .filter(|button| button.area.contains(label.center()))
        .min_by(|a, b| a.area.width.total_cmp(&b.area.width))
        .expect("the label of the reset button is not in a button")
}

fn press_reset(runner: &mut TestingRunner) {
    let at = reset_button(runner).area.center();
    click(runner, at);
}

fn styled(runner: &mut TestingRunner) {
    for name in [BOLD, ITALIC, CENTER] {
        press_choice(runner, name);
    }
    assert_eq!(shown_format(runner), STYLED);
}

// 「書式リセット」ボタンは、書式のダイアログの中で、サイズの欄の右隣りにある。日本語でも英語でも、ダイアログの幅に収まる。
#[test]
fn reset_button_is_right_of_the_size_field_inside_the_dialog() {
    in_each_language(|| {
        let dir = TempDir::new().unwrap();
        let runner = show_with_text(&dir, &FakeDialog::default());

        let button = reset_button(&runner).area;
        let size = group_area(&runner, tr("フォントサイズ", "Font size")).unwrap();
        let dialog = dialog_area(&runner);
        assert!(size.right() <= button.left, "{size:?} {button:?}");
        assert!(button.right() <= dialog.right(), "{button:?} {dialog:?}");
        assert!(
            size.top < button.center().1 && button.center().1 < size.bottom(),
            "{size:?} {button:?}"
        );
    });
}

// 「書式リセット」を押すと、太字、斜体、揃えの欄は、初めの値に戻る。取り消すと、押す前の書式に戻る。
#[test]
fn pressing_the_reset_button_returns_the_format_and_undo_brings_it_back() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    styled(&mut runner);

    press_reset(&mut runner);
    assert_eq!(shown_format(&runner), PLAIN);

    undo(&mut runner);
    assert_eq!(shown_format(&runner), STYLED);
}

// 台紙の設定のダイアログが出ている間は、「書式リセット」は押せない形である。
#[test]
fn reset_button_is_disabled_while_the_settings_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    assert!(!reset_button(&runner).is_disabled);

    let settings = label_area(&runner, |text| text == SETTINGS).unwrap();
    click(&mut runner, settings.center());

    assert!(reset_button(&runner).is_disabled);
}

// 文字の間隔の欄に打ってから「書式リセット」を押すと、欄は初めの値に戻る。
#[test]
fn pressing_the_reset_button_returns_the_letter_spacing_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let first = input(&runner, SPACING).text;
    replace(&mut runner, SPACING, "12");
    assert_eq!(input(&runner, SPACING).text, "12");

    press_reset(&mut runner);

    assert_eq!(input(&runner, SPACING).text, first);
}

// フォントサイズの欄でTabを押すと、フォーカスは「書式リセット」に止まらず、太字の欄へ進む。
#[test]
fn tab_from_the_size_field_goes_to_bold() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let field = input(&runner, FONT_SIZE).area;
    click_into_field(&mut runner, field.center());

    keyboard::press(&mut runner, Key::Named(NamedKey::Tab));

    assert_eq!(keyboard::focused_name(&mut runner).as_deref(), Some(BOLD));
}

// カーソルの出ていないテキストオブジェクトで「書式リセット」をマウスで押しても、フォーカスはボタンに残らない。
#[test]
fn reset_button_does_not_keep_the_focus_after_a_mouse_press() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    click_item(&mut runner, 0);
    assert!(!has_caret(&runner));

    press_reset(&mut runner);

    assert_ne!(focused_role(&mut runner), Some(AccessibilityRole::Button));
}
