use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_ui::{AppExit, MenuBar, MenuCommand};
use tempfile::TempDir;

use super::font_size::{
    field_text, font_size_fields, replace_field_text, shown_characters, shown_font_sizes,
};
use super::keyboard;
use super::modal_input::APP_SETTINGS;
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, label_area, painted_color, show_sheet,
    show_sheet_with_menu_bar,
};
use super::text::{add_sample_text, click};
use super::waiting::{settle, wait_for_the_text_focus, wait_until};

const FONT_SIZE: &str = "フォントサイズ";
const SLIDER_BUTTON: &str = "フォントサイズのスライダー";

fn sample_text(dir: &TempDir) -> TestingRunner {
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    runner
}

fn node_area(runner: &TestingRunner, role: AccessibilityRole, name: &str) -> Option<Area> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == role && accessibility.builder.label() == Some(name))
            .then(|| area_of(&node))
    })
}

fn slider_button(runner: &TestingRunner) -> Area {
    node_area(runner, AccessibilityRole::Button, SLIDER_BUTTON)
        .expect("missing the button of the font size slider")
}

// フォントサイズの入力欄のすぐ右に、▼のボタンがある。ボタンの名前は「フォントサイズのスライダー」で、入力欄と同じ行にある。
#[test]
fn font_size_field_has_a_slider_button_at_its_right() {
    let dir = TempDir::new().unwrap();
    let runner = sample_text(&dir);

    let field = font_size_fields(&runner)[0].area;
    let button = slider_button(&runner);

    assert!(
        (field.right()..=field.right() + 4.).contains(&button.left),
        "{field:?} {button:?}"
    );
    assert!(
        button.top < field.center().1 && field.center().1 < button.bottom(),
        "{field:?} {button:?}"
    );
}

fn slider(runner: &TestingRunner) -> Option<Area> {
    node_area(runner, AccessibilityRole::Slider, FONT_SIZE)
}

fn press_slider_button(runner: &mut TestingRunner) {
    let button = slider_button(runner);
    click(runner, button.center());
}

// ▼を押すと、入力欄のすぐ下に、フォントサイズのスライダーが開く。スライダーの左の端は入力欄の左の端にそろい、幅は160px以上ある。スライダーは下の部品を押し下げないので、「px」の文字の位置は変わらない。もう一度▼を押すと、スライダーは閉じる。
#[test]
fn slider_button_opens_the_slider_under_the_field_and_closes_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    let field = font_size_fields(&runner)[0].area;
    let unit = label_area(&runner, |text| text == "px");
    assert!(slider(&runner).is_none());

    press_slider_button(&mut runner);
    let opened = slider(&runner).expect("missing the font size slider");
    assert!(
        (field.bottom()..=field.bottom() + 8.).contains(&opened.top),
        "{field:?} {opened:?}"
    );
    assert!(
        (opened.left - field.left).abs() <= 1.,
        "{field:?} {opened:?}"
    );
    assert!(opened.width >= 160., "{opened:?}");
    assert_eq!(label_area(&runner, |text| text == "px"), unit);

    press_slider_button(&mut runner);
    assert!(slider(&runner).is_none());
}

fn slider_values(runner: &TestingRunner) -> Option<(f64, f64, f64)> {
    runner.find(|_, element| {
        let builder = &element.accessibility().builder;
        (builder.role() == AccessibilityRole::Slider && builder.label() == Some(FONT_SIZE))
            .then(|| {
                Some((
                    builder.numeric_value()?,
                    builder.min_numeric_value()?,
                    builder.max_numeric_value()?,
                ))
            })
            .flatten()
    })
}

// スライダーの左の端は1px、右の端は100pxで、つまみは、入力欄のフォントサイズの所にある。
#[test]
fn open_slider_puts_its_handle_at_the_font_size() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    replace_field_text(&mut runner, "50");

    press_slider_button(&mut runner);

    assert_eq!(slider_values(&runner), Some((50., 1., 100.)));
}

// 入力欄に100pxより大きい値を打つと、フォントサイズはその値になり、スライダーのつまみは右の端に来る。入力欄の値は変わらない。
#[test]
fn slider_handle_stays_at_the_right_end_for_a_size_over_100() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    replace_field_text(&mut runner, "200");

    press_slider_button(&mut runner);

    assert_eq!(slider_values(&runner), Some((100., 1., 100.)));
    assert_eq!(field_text(&runner), "200");
}

fn mouse(runner: &mut TestingRunner, name: MouseEventName, at: (f32, f32)) {
    let button = (name != MouseEventName::MouseMove).then_some(MouseButton::Left);
    runner.send_event(PlatformEvent::Mouse {
        name,
        cursor: (f64::from(at.0), f64::from(at.1)).into(),
        button,
    });
    settle(runner);
}

// スライダーの上でボタンを押すと、その位置の値が、すぐにフォントサイズになり、入力欄にも出る。押したまま右の端より右へ動かすと100px、左の端より左へ動かすと1pxになる。ボタンを離しても、スライダーは開いたままである。
#[test]
fn dragging_the_slider_changes_the_font_size_at_once() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    press_slider_button(&mut runner);
    let strip = slider(&runner).expect("missing the font size slider");
    let middle = strip.center();

    mouse(&mut runner, MouseEventName::MouseMove, middle);
    mouse(&mut runner, MouseEventName::MouseDown, middle);
    let pressed = field_text(&runner).parse::<i64>().unwrap();
    assert!((45..=56).contains(&pressed), "{pressed}");
    assert_eq!(shown_font_sizes(&runner), [pressed as f32]);

    mouse(
        &mut runner,
        MouseEventName::MouseMove,
        (strip.right() + 40., middle.1),
    );
    assert_eq!(field_text(&runner), "100");
    assert_eq!(shown_font_sizes(&runner), [100.]);

    mouse(
        &mut runner,
        MouseEventName::MouseMove,
        (strip.left - 40., middle.1 + 30.),
    );
    assert_eq!(field_text(&runner), "1");

    mouse(
        &mut runner,
        MouseEventName::MouseUp,
        (strip.left - 40., middle.1 + 30.),
    );
    assert!(slider(&runner).is_some());
}

fn open_with_the_keyboard(runner: &mut TestingRunner) {
    keyboard::navigate_with_the_keyboard(runner);
    let field = font_size_fields(runner)[0].area.center();
    click(runner, field);
    keyboard::press(runner, Key::Named(NamedKey::Tab));
    assert!(keyboard::is_focused_on(
        runner,
        AccessibilityRole::Button,
        SLIDER_BUTTON
    ));
    keyboard::press(runner, Key::Named(NamedKey::Enter));
}

// ▼のボタンは、入力欄の次のTabの止まる所である。▼でEnterを押すと、スライダーが開き、キーボードのフォーカスがスライダーに移る。スライダーには、フォーカスの枠は出ない。
#[test]
fn enter_on_the_slider_button_opens_the_slider_with_the_keyboard_focus_and_no_ring() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);

    open_with_the_keyboard(&mut runner);

    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::Slider,
        FONT_SIZE
    ));
    assert!(!keyboard::has_focus_ring(&mut runner));
}

// スライダーにフォーカスがあるとき、右か上の矢印で1px大きく、左か下の矢印で1px小さくなる。Endで100px、Homeで1pxになる。
#[test]
fn keys_move_the_slider_by_one_step_or_to_its_ends() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    open_with_the_keyboard(&mut runner);

    let mut sizes = Vec::new();
    for key in [
        NamedKey::ArrowRight,
        NamedKey::ArrowUp,
        NamedKey::ArrowLeft,
        NamedKey::ArrowDown,
        NamedKey::End,
        NamedKey::Home,
    ] {
        keyboard::press(&mut runner, Key::Named(key));
        sizes.push(field_text(&runner));
    }

    assert_eq!(sizes, ["33", "34", "33", "32", "100", "1"]);
    assert_eq!(shown_font_sizes(&runner), [1.]);
}

// 入力欄の値が100pxより大きいとき、右の矢印とEndでは、値は変わらない。左の矢印を押すと、つまみが右の端から1つ動いて、99pxになる。
#[test]
fn keys_from_a_size_over_100_move_the_handle_from_the_right_end() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    replace_field_text(&mut runner, "200");
    open_with_the_keyboard(&mut runner);

    let mut sizes = Vec::new();
    for key in [NamedKey::ArrowRight, NamedKey::End, NamedKey::ArrowLeft] {
        keyboard::press(&mut runner, Key::Named(key));
        sizes.push(field_text(&runner));
    }

    assert_eq!(sizes, ["200", "200", "99"]);
}

// スライダーにフォーカスがあるときにEnterを押すと、スライダーは閉じ、フォーカスは▼のボタンに戻る。Tabを押すと、スライダーは閉じ、フォーカスは次の部品へ進む。
#[test]
fn enter_or_tab_closes_the_slider() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    open_with_the_keyboard(&mut runner);

    keyboard::press(&mut runner, Key::Named(NamedKey::Enter));
    assert!(slider(&runner).is_none());
    assert_eq!(
        (
            keyboard::focused_role(&mut runner),
            keyboard::focused_name(&mut runner)
        ),
        (
            Some(AccessibilityRole::Button),
            Some(SLIDER_BUTTON.to_owned())
        )
    );

    keyboard::press(&mut runner, Key::Named(NamedKey::Enter));
    assert!(slider(&runner).is_some());
    keyboard::press(&mut runner, Key::Named(NamedKey::Tab));
    assert!(slider(&runner).is_none());
    let focused = keyboard::focused_name(&mut runner);
    assert!(
        focused.as_deref() != Some(SLIDER_BUTTON) && focused.as_deref() != Some(FONT_SIZE),
        "{focused:?}"
    );
}

// スライダーにフォーカスがあるときにEscを押すと、フォントのメニューと同じく、スライダーは閉じ、フォーカスはテキストオブジェクトに戻る。その後に打った文字は、テキストオブジェクトの文字に足される。
#[test]
fn escape_closes_the_slider_and_returns_to_the_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    open_with_the_keyboard(&mut runner);

    keyboard::press(&mut runner, Key::Named(NamedKey::Escape));
    wait_for_the_text_focus(&mut runner);
    runner.write_text("a");
    runner.sync_and_update();

    assert!(slider(&runner).is_none());
    assert_eq!(shown_characters(&runner), ["テキストa"]);
}

// スライダーを開いたまま、その外の「px」の文字を押すと、スライダーは閉じる。テキストオブジェクトは選ばれたままで、その後に打った文字は、テキストオブジェクトの文字に足される。
#[test]
fn pressing_outside_closes_the_slider_and_keeps_the_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    press_slider_button(&mut runner);
    assert!(slider(&runner).is_some());

    let unit = label_area(&runner, |text| text == "px").expect("missing the px label");
    click(&mut runner, unit.center());
    wait_for_the_text_focus(&mut runner);
    runner.write_text("a");
    runner.sync_and_update();

    assert!(slider(&runner).is_none());
    assert_eq!(shown_characters(&runner), ["テキストa"]);
}

// スライダーを開いたまま、OSのメニューバーの「アプリの設定...」でアプリの設定のダイアログを出すと、スライダーは閉じる。ダイアログを閉じても、スライダーは閉じたままである。
#[test]
fn open_slider_closes_when_a_modal_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = show_sheet_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    );
    add_sample_text(&mut runner);
    press_slider_button(&mut runner);
    assert!(slider(&runner).is_some());

    menu_bar.press(MenuCommand::AppSettings);
    wait_until(&mut runner, "the app settings shown", |runner| {
        label_area(runner, |text| text == APP_SETTINGS).is_some()
    });
    assert!(slider(&runner).is_none());

    runner.press_key(Key::Named(NamedKey::Escape));
    wait_until(&mut runner, "the app settings closed", |runner| {
        label_area(runner, |text| text == APP_SETTINGS).is_none()
    });
    wait_for_the_text_focus(&mut runner);
    assert!(slider(&runner).is_none());
}

// スライダーのつまみは、白い塗りの丸で、バーの上に描かれる。つまみの真ん中と、その左右3pxには、バーの色が透けない。
#[test]
fn slider_thumb_is_a_filled_circle_drawn_over_the_bar() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    replace_field_text(&mut runner, "50");
    press_slider_button(&mut runner);
    let strip = slider(&runner).expect("missing the font size slider");

    let share = 49. / 99.;
    let x = strip.left + 10. + share * (strip.width - 20.);
    let colors = [-3., 0., 3.].map(|dx| painted_color(&mut runner, (x + dx, strip.center().1)));

    assert_eq!(colors, [[240, 240, 240]; 3]);
}

fn slider_box(runner: &TestingRunner) -> Option<Area> {
    runner.find(|node, element| {
        (element.accessibility().builder.role() == AccessibilityRole::Pane).then(|| area_of(&node))
    })
}

// 開いたスライダーの枠は、枠線を含めて20pxの高さで、入力欄の2px下にある。つまみは10pxの丸で、真ん中から上へ6px離れた所には、つまみの色がない。
#[test]
fn open_slider_is_a_compact_box_with_a_small_thumb() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    replace_field_text(&mut runner, "50");
    let field = font_size_fields(&runner)[0].area;
    press_slider_button(&mut runner);
    let inner = slider_box(&runner).expect("missing the box of the slider");
    let strip = slider(&runner).expect("missing the font size slider");

    assert!((inner.height + 2. - 20.).abs() < 0.5, "{inner:?}");
    let gap = inner.top - 1. - field.bottom();
    assert!((gap - 2.).abs() < 0.5, "{gap} {field:?} {inner:?}");
    let x = strip.left + 10. + 49. / 99. * (strip.width - 20.);
    let above = painted_color(&mut runner, (x, strip.center().1 - 6.));
    assert_ne!(above, [240, 240, 240]);
}

// ▼の文字は、フォントサイズの入力欄の右の枠から2pxほど右にある。
#[test]
fn slider_button_sits_close_to_the_field() {
    let dir = TempDir::new().unwrap();
    let runner = sample_text(&dir);
    let field = font_size_fields(&runner)[0].area;

    let triangle = runner
        .find_many(|node, element| {
            Label::try_downcast(element)
                .filter(|label| label.text == "▼")
                .map(|_| area_of(&node))
        })
        .into_iter()
        .filter(|area| field.top < area.center().1 && area.center().1 < field.bottom())
        .find(|area| area.left >= field.right() - 1.)
        .expect("missing the triangle of the font size field");

    let gap = triangle.left - field.right();
    assert!((1. ..=3.).contains(&gap), "{gap} {field:?} {triangle:?}");
}

// スライダーにフォーカスがあるとき、PageUpはつまみを範囲の10分の1だけ右へ、PageDownは左へ動かす。1pxから100pxまでのフォントサイズでは、10pxずつ変わる。
#[test]
fn page_keys_move_the_slider_by_a_tenth_of_its_range() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    let start: i64 = field_text(&runner).parse().unwrap();
    open_with_the_keyboard(&mut runner);

    keyboard::press(&mut runner, Key::Named(NamedKey::PageUp));
    assert_eq!(field_text(&runner), (start + 10).to_string());
    keyboard::press(&mut runner, Key::Named(NamedKey::PageDown));
    assert_eq!(field_text(&runner), start.to_string());
}

// 入力欄に200pxを打ったあと、スライダーの右の端を押すと100pxになる。押したまま真ん中へ引き戻すと、値はつまみの位置の値になる。
#[test]
fn dragging_back_from_a_typed_size_over_100_follows_the_thumb() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text(&dir);
    replace_field_text(&mut runner, "200");
    press_slider_button(&mut runner);
    let strip = slider(&runner).expect("missing the font size slider");
    let right = (strip.right() - 1., strip.center().1);

    mouse(&mut runner, MouseEventName::MouseMove, right);
    mouse(&mut runner, MouseEventName::MouseDown, right);
    assert_eq!(field_text(&runner), "100");
    mouse(&mut runner, MouseEventName::MouseMove, strip.center());
    let back = field_text(&runner).parse::<i64>().unwrap();
    mouse(&mut runner, MouseEventName::MouseUp, strip.center());

    assert!((45..=56).contains(&back), "{back}");
}
