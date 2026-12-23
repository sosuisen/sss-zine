use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_document::RgbColor;
use tempfile::TempDir;

use super::color_history::{show_with_history, tab_to};
use super::color_panel::{TEXT_COLOR, TEXT_COLOR_CODE, button_area, slider, square_at};
use super::dragging::{drag, point};
use super::drawing_menu::press;
use super::drawing_options::{RANDOM, choose, reveal, selected_rows, with_drawing};
use super::font_size::{field_text, replace_field_text};
use super::format_dialog::{TITLE, open_settings, press_choice, show_with_text};
use super::format_shadow::input as shadow_input;
use super::format_spacing::{focus, input, replace};
use super::number_sliders::{
    expanded, key_on_slider, open_slider, place_on_slider, press_slider_at, press_slider_end,
    slider_values,
};
use super::object_opacity::{Kind, file_with_look, opened};
use super::saving::FakeDialog;
use super::selection::click_item;
use super::sheet_settings::show_settings;
use super::sheet_size_dialog::{color_code_field, group_area, type_color_code};
use super::sheet_view::{label_area, painted_color, press_label, sheet_area};
use super::text::{click, text_areas};
use super::typing::{shown_texts, type_characters};
use super::undo_keys::{redo, undo};
use super::waiting::settle;

fn commit(runner: &mut TestingRunner, name: &str, text: &str) {
    replace(runner, name, text);
    leave(runner);
}

fn leave(runner: &mut TestingRunner) {
    runner.press_key(Key::Named(NamedKey::Enter));
    settle(runner);
}

fn image_selected(dir: &TempDir) -> TestingRunner {
    let file = file_with_look(dir.path(), Kind::Image, r#""opacity": 100, "rotation": 0"#);
    let mut runner = opened(dir, file, &FakeDialog::default());
    click_item(&mut runner, 0);
    runner
}

fn check_two_edits(runner: &mut TestingRunner, name: &str, first: &str, values: [&str; 2]) {
    for value in values {
        commit(runner, name, value);
    }
    assert_eq!(input(runner, name).text, values[1], "{name}");
    undo(runner);
    assert_eq!(input(runner, name).text, values[0], "{name}");
    undo(runner);
    assert_eq!(input(runner, name).text, first, "{name}");
}

// 角度、不透明度、幅の欄は、欄を離れるたびに、取り消しの1回になる。角度を30にしてEnterを押し、もう一度欄に入って60にしてEnterを押すと、2回で戻る。
#[test]
fn each_visit_to_a_field_of_an_object_is_a_step() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir);
    let width = input(&runner, "幅").text;

    check_two_edits(&mut runner, "角度", "0", ["30", "60"]);
    check_two_edits(&mut runner, "不透明度", "100", ["55", "33"]);
    check_two_edits(&mut runner, "幅", &width, ["70", "80"]);
}

// 文字の間隔、行の高さ、影の欄も、欄を離れるたびに、取り消しの1回になる。
#[test]
fn each_visit_to_a_field_of_the_format_dialog_is_a_step() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_choice(&mut runner, "影");

    check_two_edits(&mut runner, "文字の間隔", "0", ["12", "34"]);
    let auto = input(&runner, "行の高さ").text;
    check_two_edits(&mut runner, "行の高さ", &auto, ["120", "134"]);
    for name in ["影の横のずれ", "影の縦のずれ", "影のぼかし"] {
        let first = input(&runner, name).text;
        check_two_edits(&mut runner, name, &first, ["12", "34"]);
    }
    for name in ["影の色のコード", TEXT_COLOR_CODE] {
        let first = input(&runner, name).text;
        check_two_edits(&mut runner, name, &first, ["#ff0000", "#00ff00"]);
    }
}

// 文字を打っている途中で、入力欄に入って、何も変えずに離れても、打った文字のまとまりは切れない。選択を外してから取り消すと、1回で、すべて消える。
#[test]
fn visit_to_a_field_without_a_change_does_not_end_the_typing() {
    let dir = TempDir::new().unwrap();
    for name in [
        "フォントサイズ",
        "文字の間隔",
        "影の横のずれ",
        "影の色のコード",
        TEXT_COLOR_CODE,
        "不透明度",
        "角度",
    ] {
        let mut runner = show_with_text(&dir, &FakeDialog::default());
        press_choice(&mut runner, "影");
        let inside = text_areas(&runner)[0].center();
        click(&mut runner, inside);
        type_characters(&mut runner, "a");
        focus(&mut runner, name);
        leave(&mut runner);
        click(&mut runner, inside);
        type_characters(&mut runner, "b");
        let sheet = sheet_area(&runner);
        click(&mut runner, (sheet.left + 5., sheet.bottom() - 5.));
        assert_eq!(shown_texts(&runner)[0].characters.chars().count(), 6);

        undo(&mut runner);

        assert_eq!(shown_texts(&runner)[0].characters, "テキスト", "{name}");
    }
}

// 文字を打っている途中で、不透明度のスライダーの右の端を押しても、値が100のまま変わらなければ、打った文字のまとまりは切れない。
#[test]
fn press_on_a_slider_without_a_change_does_not_end_the_typing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_choice(&mut runner, "影");
    let inside = text_areas(&runner)[0].center();
    click(&mut runner, inside);
    type_characters(&mut runner, "a");
    open_slider(&mut runner, "不透明度");
    press_slider_end(&mut runner, "不透明度", true);
    open_slider(&mut runner, "不透明度");
    assert_eq!(input(&runner, "不透明度").text, "100");
    click(&mut runner, inside);
    type_characters(&mut runner, "b");
    assert_eq!(shown_texts(&runner)[0].characters, "テキストab");

    undo(&mut runner);

    assert_eq!(shown_texts(&runner)[0].characters, "テキスト");
}

// 行の高さが「自動」のとき、スライダーの100%の所を押すと、つまみは動かないが、100%に決まるので、取り消しの1回になる。
#[test]
fn press_that_fixes_the_automatic_line_height_is_a_step() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let name = "行の高さ";
    open_slider(&mut runner, name);
    let bar = |runner: &TestingRunner, share| place_on_slider(runner, name, share).0;
    let (left, right) = (bar(&runner, 0.), bar(&runner, 1.));
    let share = (10. + 0.2 * (right - left - 20.)) / (right - left);
    press_slider_at(&mut runner, name, share);
    assert_eq!(input(&runner, name).text, "100");
    press_slider_end(&mut runner, name, true);
    assert_eq!(input(&runner, name).text, "300");
    open_slider(&mut runner, name);

    undo(&mut runner);
    assert_eq!(input(&runner, name).text, "100");
    undo(&mut runner);
    assert_eq!(input(&runner, name).text, "自動");
}

// 文字を打っている途中で、台紙の設定を開き、背景色のコードの欄に入って、何も変えずに閉じても、打った文字のまとまりは切れない。
#[test]
fn visit_to_the_settings_without_a_change_does_not_end_the_typing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    type_characters(&mut runner, "a");
    open_settings(&mut runner);
    click_code_field(&mut runner);
    leave(&mut runner);
    press_label(&mut runner, "閉じる");
    settle(&mut runner);
    let inside = text_areas(&runner)[0].center();
    click(&mut runner, inside);
    type_characters(&mut runner, "b");
    let sheet = sheet_area(&runner);
    click(&mut runner, (sheet.left + 5., sheet.bottom() - 5.));
    assert_eq!(shown_texts(&runner)[0].characters.chars().count(), 6);

    undo(&mut runner);

    assert_eq!(shown_texts(&runner)[0].characters, "");
}

fn click_code_field(runner: &mut TestingRunner) {
    let field = color_code_field(runner).center;
    runner.click_cursor(field);
    settle(runner);
}

fn check_steps_of_a_slider(runner: &mut TestingRunner, name: &str) {
    let first = input(runner, name).text;
    open_slider(runner, name);
    press_slider_at(runner, name, 0.3);
    let second = input(runner, name).text;
    press_slider_at(runner, name, 0.7);
    let third = input(runner, name).text;
    assert!(first != second && second != third, "{name}");
    open_slider(runner, name);

    undo(runner);
    assert_eq!(input(runner, name).text, second, "{name}");
    undo(runner);
    assert_eq!(input(runner, name).text, first, "{name}");
}

// 数の欄のスライダーを押すたびに、取り消しの1回になる。書式のダイアログ、ツールバー、描画オプションのどの欄でも、同じである。
#[test]
fn each_press_on_a_slider_is_a_step() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press_choice(&mut runner, "影");
    for name in [
        "フォントサイズ",
        "文字の間隔",
        "行の高さ",
        "影の横のずれ",
        "影の縦のずれ",
        "影のぼかし",
        "不透明度",
        "角度",
    ] {
        check_steps_of_a_slider(&mut runner, name);
    }

    let mut runner = with_drawing(&dir);
    reveal(&mut runner, "POINTS");
    check_steps_of_a_slider(&mut runner, "POINTS");
}

// 不透明度のスライダーのつまみを2回ドラッグすると、2回で戻る。1回のドラッグで何度値が変わっても、取り消しの1回である。
#[test]
fn each_drag_of_a_slider_is_a_step() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir);
    let name = "不透明度";
    open_slider(&mut runner, name);
    let mut values = vec![input(&runner, name).text];
    for shares in [[0.9, 0.7, 0.5], [0.5, 0.3, 0.2]] {
        let place = |runner: &TestingRunner, share| point(place_on_slider(runner, name, share));
        let start = place(&runner, shares[0]);
        runner.press_cursor(start);
        for share in shares {
            let to = place(&runner, share);
            runner.move_cursor(to);
            settle(&mut runner);
        }
        let end = place(&runner, shares[2]);
        runner.release_cursor(end);
        settle(&mut runner);
        values.push(input(&runner, name).text);
    }
    open_slider(&mut runner, name);

    while let Some(expected) = values.pop() {
        assert_eq!(input(&runner, name).text, expected);
        undo(&mut runner);
    }
}

// スライダーを開いてから閉じるまでにキーで動かした分が、取り消しの1回になる。Enter、Tab、Escのどれで閉じても、外を押して閉じても、同じである。
#[test]
fn keys_on_a_slider_are_one_step_until_it_closes() {
    type Close = fn(&mut TestingRunner);
    let closes: [(&str, Close); 4] = [
        ("enter", |runner| key_on_slider(runner, NamedKey::Enter)),
        ("tab", |runner| key_on_slider(runner, NamedKey::Tab)),
        ("escape", |runner| key_on_slider(runner, NamedKey::Escape)),
        ("outside", |runner| click(runner, (5., 700.))),
    ];
    for (way, close) in closes {
        let dir = TempDir::new().unwrap();
        let mut runner = image_selected(&dir);
        for expected in ["98", "96"] {
            open_slider(&mut runner, "不透明度");
            key_on_slider(&mut runner, NamedKey::ArrowLeft);
            key_on_slider(&mut runner, NamedKey::ArrowLeft);
            close(&mut runner);
            assert_eq!(expanded(&runner, "不透明度"), Some(false), "{way}");
            assert_eq!(input(&runner, "不透明度").text, expected, "{way}");
        }

        undo(&mut runner);
        assert_eq!(input(&runner, "不透明度").text, "98", "{way}");
        undo(&mut runner);
        assert_eq!(input(&runner, "不透明度").text, "100", "{way}");
    }
}

// スライダーをキーで動かして閉じてから、欄に打つと、取り消しは、打った分だけを戻す。
#[test]
fn typing_in_the_field_after_its_slider_is_another_step() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir);
    let name = "不透明度";
    open_slider(&mut runner, name);
    key_on_slider(&mut runner, NamedKey::ArrowLeft);
    open_slider(&mut runner, name);
    assert_eq!(input(&runner, name).text, "99");
    commit(&mut runner, name, "50");
    assert_eq!(input(&runner, name).text, "50");

    undo(&mut runner);
    assert_eq!(input(&runner, name).text, "99");
}

// 角度のスライダーが開いている間は、取り消しもやり直しもしない。左の端を押してから閉じ、取り消してやり直すと、もう一度開いたスライダーのつまみは、角度の欄と同じ180にある。
#[test]
fn undo_waits_while_the_angle_slider_is_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir);
    let name = "角度";
    open_slider(&mut runner, name);
    press_slider_end(&mut runner, name, false);
    for press in [undo, redo] {
        press(&mut runner);
        assert_eq!(input(&runner, name).text, "180");
        assert_eq!(slider_values(&runner, name).unwrap().0, -180.);
    }

    open_slider(&mut runner, name);
    undo(&mut runner);
    assert_eq!(input(&runner, name).text, "0");
    redo(&mut runner);
    assert_eq!(input(&runner, name).text, "180");
    open_slider(&mut runner, name);
    assert_eq!(slider_values(&runner, name).unwrap().0, 180.);
}

// フォントサイズの欄も、欄を離れるたびに、取り消しの1回になる。
#[test]
fn each_visit_to_the_font_size_field_is_a_step() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let first = field_text(&runner);
    for size in ["40", "50"] {
        replace_field_text(&mut runner, size);
        leave(&mut runner);
    }

    undo(&mut runner);
    assert_eq!(field_text(&runner), "40");
    undo(&mut runner);
    assert_eq!(field_text(&runner), first);
}

// 描画関数のオプションの数の欄は、欄を離れるたびに、取り消しの1回になる。「ランダム」のボタンと、選択肢は、押すたびに、取り消しの1回になる。
#[test]
fn drawing_options_are_steps_of_their_own() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);
    reveal(&mut runner, "POINTS");
    let points = input(&runner, "POINTS").text;
    check_two_edits(&mut runner, "POINTS", &points, ["7", "9"]);

    reveal(&mut runner, "Seed");
    let first = input(&runner, "Seed").text;
    press(&mut runner, RANDOM);
    let second = input(&runner, "Seed").text;
    press(&mut runner, RANDOM);
    assert_ne!(input(&runner, "Seed").text, second);
    undo(&mut runner);
    assert_eq!(input(&runner, "Seed").text, second);
    undo(&mut runner);
    assert_eq!(input(&runner, "Seed").text, first);

    choose(&mut runner, "CALLS");
    choose(&mut runner, "FLOATS");
    assert_eq!(selected_rows(&runner), ["FLOATS"]);
    undo(&mut runner);
    assert_eq!(selected_rows(&runner), ["CALLS"]);
    undo(&mut runner);
    assert_eq!(selected_rows(&runner), ["STAR"]);
}

fn drag_the_slider(runner: &mut TestingRunner, name: &str, to: f32) {
    let area = slider(runner, name).unwrap();
    let place = |part: f32| (area.left + area.width * part, area.center().1);
    drag(runner, place(0.5), place(to));
    settle(runner);
}

fn close_the_panel(runner: &mut TestingRunner) {
    let title = label_area(runner, |text| text == TITLE).unwrap().center();
    click(runner, title);
}

// 色を選ぶパネルの、1回のドラッグが、取り消しの1回である。彩度と明度の四角も、色のスライダーも同じである。パネルの欄も、欄を離れるたびに、1回になる。
#[test]
fn each_drag_and_field_of_a_color_panel_is_a_step() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let code = |runner: &TestingRunner| input(runner, TEXT_COLOR_CODE).text;
    let mut codes = vec![code(&runner)];
    let swatch = button_area(&runner, TEXT_COLOR).center();
    click(&mut runner, swatch);

    for to in [(0.9, 0.2), (0.4, 0.4)] {
        let from = square_at(&runner, (0.5, 0.5));
        let to = square_at(&runner, to);
        runner.press_cursor(point(from));
        runner.move_cursor(point(to));
        settle(&mut runner);
        runner.release_cursor(point(to));
        settle(&mut runner);
        codes.push(code(&runner));
    }
    for to in [0.1, 0.8] {
        drag_the_slider(&mut runner, "Gのスライダー", to);
        codes.push(code(&runner));
    }
    for (name, text) in [("B", "7"), ("HEX", "123456"), ("HEX", "654321")] {
        super::color_panel::type_in_panel(&mut runner, name, text);
        leave(&mut runner);
        codes.push(code(&runner));
    }
    close_the_panel(&mut runner);

    while let Some(expected) = codes.pop() {
        assert_eq!(code(&runner), expected, "{codes:?}");
        undo(&mut runner);
    }
}

// 色の履歴の色を押すたびに、取り消しの1回になる。
#[test]
fn each_color_of_the_history_is_a_step() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let first = input(&runner, TEXT_COLOR_CODE).text;
    let open = |runner: &mut TestingRunner| {
        let swatch = button_area(runner, TEXT_COLOR).center();
        click(runner, swatch);
    };
    for hex in ["ff0000", "00ff00"] {
        open(&mut runner);
        super::color_panel::type_in_panel(&mut runner, "HEX", hex);
        close_the_panel(&mut runner);
    }
    open(&mut runner);
    for hex in ["ff0000", "00ff00"] {
        let color = button_area(&runner, &format!("履歴の色 #{hex}")).center();
        click(&mut runner, color);
        assert_eq!(
            shadow_input(&runner, TEXT_COLOR_CODE).text,
            format!("#{hex}")
        );
    }
    close_the_panel(&mut runner);

    for expected in ["#ff0000", "#00ff00", "#ff0000", &first] {
        undo(&mut runner);
        assert_eq!(input(&runner, TEXT_COLOR_CODE).text, expected);
    }
}

// パネルの欄に色を打ち、Tabで履歴の色まで移り、Enterで選ぶと、欄に打った色と、履歴の色は、別々の段になる。
#[test]
fn field_of_a_color_panel_left_with_tab_ends_its_step() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_history(&dir, &["#804020"]);
    let code = |runner: &TestingRunner| input(runner, TEXT_COLOR_CODE).text;
    let mut codes = vec![code(&runner)];
    let swatch = button_area(&runner, TEXT_COLOR).center();
    click(&mut runner, swatch);

    for (name, text, fields_after) in [("HEX", "123456", 0), ("B", "7", 1)] {
        super::color_panel::type_in_panel(&mut runner, name, text);
        codes.push(code(&runner));
        for _ in 0..fields_after {
            runner.press_key(Key::Named(NamedKey::Tab));
            settle(&mut runner);
        }
        tab_to(&mut runner, "スポイト");
        tab_to(&mut runner, "履歴の色 #804020");
        runner.press_key(Key::Named(NamedKey::Enter));
        settle(&mut runner);
        codes.push(code(&runner));
    }
    close_the_panel(&mut runner);

    assert_eq!(codes[1..], ["#123456", "#804020", "#804007", "#804020"]);
    while let Some(expected) = codes.pop() {
        assert_eq!(code(&runner), expected, "{codes:?}");
        undo(&mut runner);
    }
}

// 台紙の設定のダイアログで、背景色を、コードの欄とパネルで選ぶと、欄を離れるたび、パネルの1回のドラッグごとに、取り消しの1回になる。
#[test]
fn each_choice_of_the_background_color_is_a_step() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    type_color_code(&mut runner, "ff0000");
    leave(&mut runner);
    type_color_code(&mut runner, "00ff00");
    leave(&mut runner);
    let picker = group_area(&runner, "背景色の選択").unwrap().center();
    click(&mut runner, picker);
    let mut dragged = Vec::new();
    for to in [0.2, 0.9] {
        drag_the_slider(&mut runner, "Bのスライダー", to);
        let code = color_code_field(&runner).text;
        let color = RgbColor::parse(&code).unwrap();
        dragged.push([color.red(), color.green(), color.blue()]);
    }
    click(&mut runner, (5., 5.));
    press_label(&mut runner, "閉じる");
    settle(&mut runner);

    assert_eq!(corner(&mut runner), dragged[1]);
    for expected in [dragged[0], [0, 255, 0], [255, 0, 0], [255, 255, 255]] {
        undo(&mut runner);
        assert_eq!(corner(&mut runner), expected);
    }
}

// 台紙の設定のダイアログで、パネルで色を変え、コードの欄で元の白に戻し、またパネルで色を変えて閉じる。取り消しは、1つずつ戻るので、1回目で白になる。
#[test]
fn color_code_back_to_the_first_color_is_a_step() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    let mut colors = vec![[255, 255, 255]];
    let pick = |runner: &mut TestingRunner, to: f32| {
        let picker = group_area(runner, "背景色の選択").unwrap().center();
        click(runner, picker);
        drag_the_slider(runner, "Bのスライダー", to);
        click(runner, (5., 5.));
        let color = RgbColor::parse(&color_code_field(runner).text).unwrap();
        [color.red(), color.green(), color.blue()]
    };
    colors.push(pick(&mut runner, 0.2));
    type_color_code(&mut runner, "#FFFFFF");
    leave(&mut runner);
    colors.push([255, 255, 255]);
    colors.push(pick(&mut runner, 0.6));
    press_label(&mut runner, "閉じる");
    settle(&mut runner);

    while let Some(expected) = colors.pop() {
        assert_eq!(corner(&mut runner), expected, "{colors:?}");
        undo(&mut runner);
    }
}

fn corner(runner: &mut TestingRunner) -> [u8; 3] {
    let sheet = sheet_area(runner);
    painted_color(runner, (sheet.left + 5., sheet.top + 5.))
}
