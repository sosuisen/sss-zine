use freya::prelude::*;
use sss_zine::is_ime_refused;

use super::ime_cursor_area::{FOCUSED, laid_out_tree};

fn focused(role: AccessibilityRole) -> Rect {
    rect().a11y_id(FOCUSED).a11y_role(role)
}

fn field_of_one_line() -> Element {
    focused(AccessibilityRole::TextInput).into_element()
}

fn text_of_lines() -> Element {
    focused(AccessibilityRole::MultilineTextInput).into_element()
}

fn button_beside_a_field() -> Element {
    rect()
        .child(rect().a11y_role(AccessibilityRole::TextInput))
        .child(focused(AccessibilityRole::Button))
        .into_element()
}

// 1行の入力欄にフォーカスがある間は、IMEを切る。アプリの1行の入力欄は、数値と色のコードの欄だけである。
#[test]
fn ime_is_refused_in_a_field_of_one_line() {
    assert!(is_ime_refused(
        &laid_out_tree(1., field_of_one_line),
        FOCUSED
    ));
}

// テキストオブジェクトのように、複数の行を持つ要素にフォーカスがある間は、IMEを切らない。
#[test]
fn ime_is_kept_in_a_text_of_lines() {
    assert!(!is_ime_refused(&laid_out_tree(1., text_of_lines), FOCUSED));
}

// 入力欄が画面にあっても、フォーカスが別の要素にあれば、IMEを切らない。
#[test]
fn ime_is_kept_when_the_focus_is_beside_a_field() {
    assert!(!is_ime_refused(
        &laid_out_tree(1., button_beside_a_field),
        FOCUSED
    ));
}

// フォーカスのある要素が木にないときは、IMEを切らない。
#[test]
fn ime_is_kept_when_the_focused_element_is_not_there() {
    let missing = AccessibilityId(99);

    assert!(!is_ime_refused(
        &laid_out_tree(1., field_of_one_line),
        missing
    ));
}
