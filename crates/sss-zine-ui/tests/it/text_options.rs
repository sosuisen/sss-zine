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
use super::text::labelled_areas;
use super::text::{add_sample_text, click, items};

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

// 「×」で閉じたダイアログは、別のテキストオブジェクトを選択しても、出ない。上の項目が、後から足したテキストオブジェクトである。
#[test]
fn closed_dialog_stays_closed_when_another_text_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    add_sample_text(&mut runner);
    close_dialog(&mut runner);
    assert!(!is_dialog_shown(&runner));

    click_item(&mut runner, 1);

    let selected: Vec<bool> = items(&runner).iter().map(|item| item.is_selected).collect();
    assert_eq!(selected, [false, true]);
    assert!(!is_dialog_shown(&runner));
}

// 「×」で閉じたダイアログは、同じテキストオブジェクトを選択したまま文字を打っても、出ない。選択を外して、同じテキストオブジェクトを選び直しても、出ない。いちばん上の「オプション」を押すと、出る。
#[test]
fn closed_dialog_stays_closed_until_the_top_options_button_is_pressed() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    close_dialog(&mut runner);

    runner.write_text("あ");
    runner.sync_and_update();
    assert!(!is_dialog_shown(&runner));
    press_deselect(&mut runner);
    click_item(&mut runner, 0);
    assert!(!is_dialog_shown(&runner));
    press_top_options(&mut runner);

    assert!(is_dialog_shown(&runner));
}

// 「×」で閉じたあとにテキストオブジェクトを足しても、ダイアログは出ない。足したテキストオブジェクトが選択され、いちばん上の「オプション」は、押せる形である。
#[test]
fn closed_dialog_stays_closed_when_a_text_object_is_added() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    close_dialog(&mut runner);

    add_sample_text(&mut runner);

    let selected: Vec<bool> = items(&runner).iter().map(|item| item.is_selected).collect();
    assert_eq!(selected, [true, false]);
    assert!(!is_dialog_shown(&runner));
    assert!(top_options(&runner).is_enabled);
}

// いちばん上の「オプション」で出し直したダイアログは、別のテキストオブジェクトを選択しても、出たままである。上の項目が、後から足したテキストオブジェクトである。
#[test]
fn dialog_shown_again_by_the_top_options_button_stays_shown_when_another_text_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    add_sample_text(&mut runner);
    close_dialog(&mut runner);
    press_top_options(&mut runner);

    click_item(&mut runner, 1);

    assert!(items(&runner)[1].is_selected);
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

pub(super) fn buttons_in(runner: &TestingRunner, item: Area) -> Vec<String> {
    runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::Button
            && is_inside(area_of(&node), item))
        .then(|| accessibility.builder.label().unwrap_or_default().to_owned())
    })
}

// テキストオブジェクトの項目のボタンは、目のボタンと「削除」だけである。「オプション」のボタンは、項目にない。
#[test]
fn text_item_has_only_an_eye_button_and_a_delete_button() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    let text_item = items(&runner)[0].area;

    let buttons = buttons_in(&runner, text_item);

    assert_eq!(buttons, ["非表示にする", DELETE]);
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

// 「文字の書式」のダイアログが出ている間に、いちばん上の「オプション」を押すと、ダイアログは閉じる。もう一度押すと、また出る。その間、「オプション」は押せる形のままで、選択は、そのままである。
#[test]
fn top_options_button_closes_and_shows_the_format_dialog_at_each_press() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    assert!(is_dialog_shown(&runner));
    assert!(top_options(&runner).is_enabled);

    press_top_options(&mut runner);
    assert!(!is_dialog_shown(&runner));
    assert!(top_options(&runner).is_enabled);
    press_top_options(&mut runner);

    assert!(is_dialog_shown(&runner));
    assert!(top_options(&runner).is_enabled);
    assert!(items(&runner)[0].is_selected);
}

// 「×」で閉じたあとに別のテキストオブジェクトを選択して、いちばん上の「オプション」を押すと、選択したテキストオブジェクトのダイアログが出る。上の項目が、後から足したテキストオブジェクトである。
#[test]
fn top_options_button_shows_the_dialog_of_another_text_object_selected_after_closing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    add_sample_text(&mut runner);
    close_dialog(&mut runner);

    click_item(&mut runner, 1);
    press_top_options(&mut runner);

    let selected: Vec<bool> = items(&runner).iter().map(|item| item.is_selected).collect();
    assert_eq!(selected, [false, true]);
    assert!(is_dialog_shown(&runner));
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

// タイトルバーをドラッグして動かしたダイアログを、いちばん上の「オプション」で閉じて、もう一度押して出し直すと、動かした場所に出る。
#[test]
fn top_options_button_shows_the_format_dialog_at_the_place_where_the_button_closed_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    let first = dialog_area(&runner);
    let title = label_area(&runner, |text| text == TITLE).expect("missing the title");
    drag(&mut runner, title.center(), (-60., 40.), true);
    let moved = dialog_area(&runner);
    assert_ne!(moved, first);
    press_top_options(&mut runner);
    assert!(!is_dialog_shown(&runner));

    press_top_options(&mut runner);

    assert_eq!(dialog_area(&runner), moved);
}

fn font_menu_area(runner: &TestingRunner) -> Area {
    let dialog = dialog_area(runner);
    runner
        .find(|node, element| {
            let area = area_of(&node);
            (element.accessibility().builder.role() == AccessibilityRole::ComboBox
                && dialog.contains(area.center()))
            .then_some(area)
        })
        .expect("missing the font menu")
}

// ダイアログの上の部分に、上から、フォントのメニュー、フォントサイズの入力欄、太字の欄の行の順に並ぶ。文字の色の見本のボタンと色のコードの欄は、太字の欄と同じ行にあり、見本のボタンは色のコードの欄の左にある。どれもダイアログの中にある。
#[test]
fn dialog_has_the_font_and_the_font_size_above_the_row_of_the_bold_control_and_the_text_color() {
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
    assert!(size.bottom() <= bold.top, "{size:?} {bold:?}");
    for area in [swatch, code] {
        assert!(
            bold.top < area.center().1 && area.center().1 < bold.bottom(),
            "{area:?} {bold:?}"
        );
    }
    assert!(swatch.right() <= code.left, "{swatch:?} {code:?}");
}

// フォントサイズの行は「サイズ」という見える名前で始まり、その左の端は「フォント」の名前の左の端と同じである。文字の色の見本のボタンのすぐ左には、同じ行に「色」という見える名前がある。
#[test]
fn font_size_row_starts_with_a_visible_name_and_the_text_color_swatch_has_one_at_its_left() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    let font = label_areas(&runner, "フォント")[0];
    let size = input(&runner, "フォントサイズ").area;
    let swatch = buttons_named(&runner, "文字の色")[0];

    let name_left_of = |name: &str, field: Area| {
        label_areas(&runner, name)
            .into_iter()
            .find(|label| {
                field.top < label.center().1
                    && label.center().1 < field.bottom()
                    && label.right() <= field.left
            })
            .unwrap_or_else(|| panic!("missing the name in the row: {name}"))
    };
    assert_eq!(name_left_of("サイズ", size).left, font.left);
    let color = name_left_of("色", swatch);
    assert!(swatch.left - color.right() <= 16., "{color:?} {swatch:?}");
}

// テキストオブジェクトを選択していても、ツールバーの「図形を追加」のボタンと、その右の仕切りの間には、何もない。「書式」のボタンも、ない。
#[test]
fn toolbar_has_nothing_between_the_add_shape_button_and_the_divider_while_a_text_object_is_selected()
 {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    let toolbar = toolbar_area(&runner);
    let add_shape = label_area(&runner, |text| text == "図形を追加").expect("missing the button");
    let divider = labelled_areas(&runner, "仕切り")[1];

    let right_of_add_shape: Vec<Area> = runner.find_many(|node, _| {
        let area = area_of(&node);
        (area.width > 0.
            && area.height > 0.
            && area.left >= add_shape.right()
            && area.right() <= divider.left
            && is_inside(area, toolbar))
        .then_some(area)
    });

    assert!(right_of_add_shape.is_empty(), "{right_of_add_shape:?}");
    assert!(label_area(&runner, |text| text == "書式").is_none());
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
