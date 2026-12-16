use std::time::Duration;

use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::deselecting::{ButtonState, button};
use super::format_dialog::{choice, close_dialog, drag, is_dialog_shown, press_deselect};
use super::format_spacing::{dialog_area, input};
use super::leaving::label_areas;
use super::saving::{FakeDialog, show};
use super::selection::click_item;
use super::sheet_size_dialog::group_area;
use super::sheet_view::{Area, area_of, drop_files, label_area, png, sheet_area, toolbar_area};
use super::text::{add_sample_text, click, items, press_add_text};

const TITLE: &str = "文字の書式";
const CLOSE: &str = "閉じる";
const OPTIONS: &str = "オプション";
const DELETE: &str = "削除";

// テキストオブジェクトを足すと、「文字の書式」のダイアログが、ボタンを押さなくても出る。足す前は、出ていない。
#[test]
fn adding_a_text_object_shows_the_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    assert!(!is_dialog_shown(&runner));

    add_sample_text(&mut runner);

    assert!(is_dialog_shown(&runner));
}

// 画像を選択している間は、「文字の書式」のダイアログは出ない。テキストオブジェクトを選んだ後に画像をドロップして、画像が選択されたときも、消える。
#[test]
fn dialog_is_not_shown_while_an_image_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    let file = png(dir.path(), "sample.png", 40, 40);
    let at = sheet_area(&runner).center();

    drop_files(&mut runner, &[file], at);

    assert!(!is_dialog_shown(&runner));
}

// 閉じたダイアログは、別のテキストオブジェクトを選択すると、また出る。上の項目が、後から足したテキストオブジェクトである。
#[test]
fn closed_dialog_is_shown_again_when_another_text_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    add_sample_text(&mut runner);
    close_dialog(&mut runner);
    assert!(!is_dialog_shown(&runner));

    click_item(&mut runner, 1);

    assert!(is_dialog_shown(&runner));
}

// 閉じたダイアログは、同じテキストオブジェクトを選択したまま文字を打っても、出ない。選択を外して、同じテキストオブジェクトを選び直すと、また出る。
#[test]
fn closed_dialog_stays_closed_until_the_text_object_is_selected_again() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    close_dialog(&mut runner);

    runner.write_text("あ");
    runner.sync_and_update();
    assert!(!is_dialog_shown(&runner));
    press_deselect(&mut runner);
    click_item(&mut runner, 0);

    assert!(is_dialog_shown(&runner));
}

fn icon_area(runner: &TestingRunner, name: &str) -> Option<Area> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::SvgRoot
            && accessibility.builder.label() == Some(name))
        .then(|| area_of(&node))
    })
}

fn has_text(runner: &TestingRunner, text: &str) -> bool {
    runner
        .find(|_, element| {
            Label::try_downcast(element)
                .filter(|label| label.text == text)
                .map(|_| ())
        })
        .is_some()
}

// ダイアログのタイトルバーの右の端に、「閉じる」という名前の「×」のアイコンのボタンがある。タイトルと同じ高さにあり、太字の欄より上にある。押すと、ダイアログが閉じる。「閉じる」の文字のボタンは、ダイアログにない。
#[test]
fn close_icon_at_the_right_end_of_the_title_bar_closes_the_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    let dialog = dialog_area(&runner);
    let title = label_area(&runner, |text| text == TITLE).expect("missing the title");
    let bold = choice(&runner, "太字")
        .expect("missing the bold control")
        .area;

    let close = icon_area(&runner, CLOSE).expect("missing the close icon");

    assert!(!has_text(&runner, CLOSE));
    assert!(title.right() <= close.left, "{title:?} {close:?}");
    assert!(close.right() <= dialog.right(), "{close:?} {dialog:?}");
    assert!(
        dialog.right() - close.right() < close.width * 2.,
        "{close:?} {dialog:?}"
    );
    assert!(title.top < close.center().1 && close.center().1 < title.bottom());
    assert!(close.bottom() <= bold.top, "{close:?} {bold:?}");
    click(&mut runner, close.center());
    assert!(!is_dialog_shown(&runner));
}

pub(super) fn buttons_named(runner: &TestingRunner, name: &str) -> Vec<Area> {
    runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::Button
            && accessibility.builder.label() == Some(name))
        .then(|| area_of(&node))
    })
}

pub(super) fn is_inside(inner: Area, outer: Area) -> bool {
    outer.contains((inner.left, inner.top)) && outer.contains((inner.right(), inner.bottom()))
}

// テキストオブジェクトの項目には、「削除」のボタンの左に、同じ行で、「オプション」という名前のボタンがある。画像の項目には、ない。
#[test]
fn text_item_has_an_options_button_left_of_its_delete_button() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    let file = png(dir.path(), "sample.png", 40, 40);
    let at = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], at);
    add_sample_text(&mut runner);
    let text_item = items(&runner)[0].area;

    let options = buttons_named(&runner, OPTIONS);

    assert_eq!(options.len(), 1);
    assert!(
        is_inside(options[0], text_item),
        "{options:?} {text_item:?}"
    );
    let delete = buttons_named(&runner, DELETE)
        .into_iter()
        .find(|delete| is_inside(*delete, text_item))
        .expect("missing the delete button of the text item");
    assert!(options[0].right() <= delete.left, "{options:?} {delete:?}");
    assert!(options[0].top < delete.center().1 && delete.center().1 < options[0].bottom());
}

pub(super) fn press_options(runner: &mut TestingRunner, index: usize) {
    let mut buttons = buttons_named(runner, OPTIONS);
    buttons.sort_by(|a, b| a.top.total_cmp(&b.top));
    click(runner, buttons[index].center());
}

pub(super) fn top_options(runner: &TestingRunner) -> ButtonState {
    button(runner, OPTIONS)
}

pub(super) fn press_top_options(runner: &mut TestingRunner) {
    let at = top_options(runner).area.center();
    click(runner, at);
}

// テキストオブジェクトを選択したまま「×」で閉じたあと、パネルのいちばん上の「オプション」を押すと、「文字の書式」のダイアログが、また出る。選択は、そのままである。
#[test]
fn top_options_button_shows_the_closed_format_dialog_again() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    close_dialog(&mut runner);
    assert!(!is_dialog_shown(&runner));

    press_top_options(&mut runner);

    assert!(is_dialog_shown(&runner));
    assert!(items(&runner)[0].is_selected);
}

// 「文字の書式」のダイアログが出ている間は、いちばん上の「オプション」は、押せない形である。「×」で閉じると押せる形になり、押して出し直すと、また押せない形になる。
#[test]
fn top_options_button_is_disabled_while_the_format_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    assert!(!top_options(&runner).is_enabled);

    close_dialog(&mut runner);
    assert!(top_options(&runner).is_enabled);
    press_top_options(&mut runner);

    assert!(!top_options(&runner).is_enabled);
}

// 「×」で閉じたあとに別のテキストオブジェクトを選択すると、ダイアログが自動で出て、いちばん上の「オプション」は、押せない形になる。上の項目が、後から足したテキストオブジェクトである。
#[test]
fn selecting_another_text_object_shows_the_dialog_and_disables_the_top_options_button() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    add_sample_text(&mut runner);
    close_dialog(&mut runner);
    assert!(top_options(&runner).is_enabled);

    click_item(&mut runner, 1);

    let selected: Vec<bool> = items(&runner).iter().map(|item| item.is_selected).collect();
    assert_eq!(selected, [false, true]);
    assert!(is_dialog_shown(&runner));
    assert!(!top_options(&runner).is_enabled);
}

// 何も選択していないときは、いちばん上の「オプション」は、押せない形である。押しても、何も選択されず、ダイアログも出ない。ダイアログを「×」で閉じてから選択を外したときも、同じである。
#[test]
fn top_options_button_is_disabled_while_nothing_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    assert!(!top_options(&runner).is_enabled);
    add_sample_text(&mut runner);
    close_dialog(&mut runner);

    press_deselect(&mut runner);

    assert!(!top_options(&runner).is_enabled);
    press_top_options(&mut runner);
    assert!(!items(&runner)[0].is_selected);
    assert!(!is_dialog_shown(&runner));
}

// 画像を選択しているときは、いちばん上の「オプション」は、押せない形である。押しても、ダイアログは出ない。テキストオブジェクトのダイアログを「×」で閉じてから、画像をドロップして選択する。
#[test]
fn top_options_button_is_disabled_while_an_image_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    close_dialog(&mut runner);
    let file = png(dir.path(), "sample.png", 40, 40);
    let at = sheet_area(&runner).center();

    drop_files(&mut runner, &[file], at);

    assert!(items(&runner)[0].is_selected);
    assert!(!top_options(&runner).is_enabled);
    press_top_options(&mut runner);
    assert!(!is_dialog_shown(&runner));
}

// タイトルバーをドラッグして動かしたダイアログを「×」で閉じ、いちばん上の「オプション」で出し直すと、動かした場所に出る。
#[test]
fn top_options_button_shows_the_format_dialog_at_the_place_where_it_was_closed() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    let first = dialog_area(&runner);
    let title = label_area(&runner, |text| text == TITLE).expect("missing the title");
    drag(&mut runner, title.center(), (-60., 40.), true);
    let moved = dialog_area(&runner);
    assert_ne!(moved, first);
    close_dialog(&mut runner);

    press_top_options(&mut runner);

    assert_eq!(dialog_area(&runner), moved);
}

fn font_menu_area(runner: &TestingRunner) -> Area {
    runner
        .find(|node, element| {
            (element.accessibility().builder.role() == AccessibilityRole::ComboBox)
                .then(|| area_of(&node))
        })
        .expect("missing the font menu")
}

// ダイアログの上の部分に、上から、フォントのメニュー、フォントサイズの入力欄、文字の色の欄の順に並ぶ。どれもダイアログの中にあり、太字の欄より上にある。文字の色の見本のボタンは、色のコードの欄の左の、同じ行にある。
#[test]
fn dialog_has_the_font_the_font_size_and_the_text_color_above_the_bold_control() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    let dialog = dialog_area(&runner);
    let bold = choice(&runner, "太字")
        .expect("missing the bold control")
        .area;

    let menu = font_menu_area(&runner);
    let size = group_area(&runner, "フォントサイズ").expect("missing the font size field");
    let code = group_area(&runner, "文字の色のコード").expect("missing the color code field");
    let swatch = buttons_named(&runner, "文字の色")[0];

    for area in [menu, size, code, swatch] {
        assert!(is_inside(area, dialog), "{area:?} {dialog:?}");
    }
    assert!(menu.bottom() <= size.top, "{menu:?} {size:?}");
    assert!(size.bottom() <= code.top, "{size:?} {code:?}");
    assert!(code.bottom() <= bold.top, "{code:?} {bold:?}");
    assert!(swatch.right() <= code.left, "{swatch:?} {code:?}");
    assert!(code.top < swatch.center().1 && swatch.center().1 < code.bottom());
}

// フォントサイズの行は「サイズ」、文字の色の行は「色」という見える名前で始まる。名前は、同じ行の欄の左にあり、左の端は「フォント」の名前の左の端と同じである。
#[test]
fn font_size_row_and_text_color_row_start_with_a_visible_name() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    let font = label_areas(&runner, "フォント")[0];
    let size = input(&runner, "フォントサイズ").area;
    let swatch = buttons_named(&runner, "文字の色")[0];

    for (name, field) in [("サイズ", size), ("色", swatch)] {
        let label = label_areas(&runner, name)
            .into_iter()
            .find(|label| field.top < label.center().1 && label.center().1 < field.bottom())
            .unwrap_or_else(|| panic!("missing the name in the row: {name}"));
        assert!(label.right() <= field.left, "{name} {label:?} {field:?}");
        assert_eq!(label.left, font.left, "{name}");
    }
}

// テキストオブジェクトを選択していても、ツールバーの「図形を追加」のボタンの右には、何もない。「書式」のボタンも、ない。
#[test]
fn toolbar_has_nothing_right_of_the_add_shape_button_while_a_text_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    let toolbar = toolbar_area(&runner);
    let add_shape = label_area(&runner, |text| text == "図形を追加").expect("missing the button");

    let right_of_add_shape: Vec<Area> = runner.find_many(|node, _| {
        let area = area_of(&node);
        (area.width > 0.
            && area.height > 0.
            && area.left >= add_shape.right()
            && is_inside(area, toolbar))
        .then_some(area)
    });

    assert!(right_of_add_shape.is_empty(), "{right_of_add_shape:?}");
    assert!(label_area(&runner, |text| text == "書式").is_none());
}

fn hover(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.move_cursor((f64::from(at.0), f64::from(at.1)));
    runner.poll(Duration::from_millis(15), Duration::from_millis(900));
}

// 項目の「オプション」のボタンにマウスを乗せると、「オプション」の名前が出て、離すと消える。
#[test]
fn hovering_the_options_button_shows_its_name_and_leaving_hides_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    let button = buttons_named(&runner, OPTIONS)[0];

    hover(&mut runner, button.center());
    assert!(has_text(&runner, OPTIONS));

    hover(&mut runner, (700., 5.));
    assert!(!has_text(&runner, OPTIONS));
}

// 「オプション」のボタンを押したままほかの項目へ動かして離しても、項目の重ね順は変わらない。ボタンを押しても、項目のドラッグは始まらない。上の項目が、後から足したテキストオブジェクトである。
#[test]
fn pressing_the_options_button_does_not_start_a_drag_of_the_item() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    press_add_text(&mut runner);
    runner.write_text("2つ目");
    runner.sync_and_update();
    let names: Vec<String> = items(&runner).into_iter().map(|item| item.name).collect();
    let mut buttons = buttons_named(&runner, OPTIONS);
    buttons.sort_by(|a, b| a.top.total_cmp(&b.top));
    let point = |area: Area| (f64::from(area.center().0), f64::from(area.center().1));

    runner.move_cursor(point(buttons[1]));
    runner.press_cursor(point(buttons[1]));
    runner.sync_and_update();
    runner.move_cursor(point(items(&runner)[0].area));
    runner.sync_and_update();
    runner.release_cursor(point(items(&runner)[0].area));
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    let after: Vec<String> = items(&runner).into_iter().map(|item| item.name).collect();
    assert_eq!(after, names);
}

// 1024px×768pxのウィンドウでは、最初の位置に出たダイアログの上の端は、ウィンドウの上の端より下にある。タイトルと「×」のアイコンは、ウィンドウの中にある。いちばん下の影の色のコードの欄は、ダイアログの中にある。ダイアログの下の端は、フォントの行の高さで変わるので、確かめない。
#[test]
fn title_bar_of_the_dialog_at_its_first_place_is_inside_a_window_of_1024_by_768() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());

    add_sample_text(&mut runner);

    let dialog = dialog_area(&runner);
    let window = Area {
        left: 0.,
        top: 0.,
        width: 1024.,
        height: 768.,
    };
    let title = label_area(&runner, |text| text == TITLE).expect("missing the title");
    let close = icon_area(&runner, CLOSE).expect("missing the close icon");
    assert!(dialog.top >= window.top, "{dialog:?}");
    assert!(dialog.left >= window.left && dialog.right() <= window.right());
    assert!(is_inside(title, window), "{title:?}");
    assert!(is_inside(close, window), "{close:?}");
    let shadow_color = group_area(&runner, "影の色のコード").expect("missing the shadow color");
    assert!(
        is_inside(shadow_color, dialog),
        "{shadow_color:?} {dialog:?}"
    );
}
