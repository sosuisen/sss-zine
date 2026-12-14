use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_ui::Clock;
use tempfile::TempDir;

use super::SHORTCUT_KEY;
use super::dragging::{drag, point, send_right_button};
use super::sheet_view::{
    assert_near, drop_files, image_areas, label_area, png, sheet_area, show_sheet,
    show_sized_sheet_with_clock, toolbar_area,
};
use super::text::labelled_areas;
use super::zooming::release_shortcut_key;

const WINDOW: (f32, f32) = (1024., 768.);
const VERTICAL_BAR: &str = "縦のスクロールバー";
const HORIZONTAL_BAR: &str = "横のスクロールバー";

fn press_with_shortcut_key(runner: &mut TestingRunner, character: &str) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character(character.to_owned()),
        code: Code::Unidentified,
        modifiers: SHORTCUT_KEY,
    });
    runner.sync_and_update();
    runner.sync_and_update();
}

// 台紙が表示の領域に余白ごと収まらない向きにだけ、スクロールバーが出る。100%の300px×2000pxの台紙では、縦のスクロールバーだけが出る。
#[test]
fn scroll_bar_is_shown_only_in_the_direction_where_the_sheet_overflows() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (300, 2000));

    press_with_shortcut_key(&mut runner, "0");

    assert_eq!(labelled_areas(&runner, VERTICAL_BAR).len(), 1);
    assert!(labelled_areas(&runner, HORIZONTAL_BAR).is_empty());
}

fn turn_wheel(runner: &mut TestingRunner, at: (f32, f32), delta: (f64, f64)) {
    runner.scroll((f64::from(at.0), f64::from(at.1)), delta);
    runner.sync_and_update();
}

fn show_large_sheet(dir: &TempDir) -> TestingRunner {
    let runner = show_sheet(dir.path(), WINDOW, (3000, 2000));
    at_full_size(runner)
}

fn show_large_sheet_with_clock(dir: &TempDir) -> (TestingRunner, Rc<Cell<Instant>>, Instant) {
    let start = Instant::now();
    let now = Rc::new(Cell::new(start));
    let clock = Clock::new({
        let now = now.clone();
        move || now.get()
    });
    let runner = show_sized_sheet_with_clock(dir.path(), (3000, 2000), clock);
    (at_full_size(runner), now, start)
}

fn at_full_size(mut runner: TestingRunner) -> TestingRunner {
    press_with_shortcut_key(&mut runner, "0");
    release_shortcut_key(&mut runner);
    runner
}

// ショートカットのキーを押さずにホイールを手前へ回すと、表示が下へ動き、台紙はその分だけ上へ動く。奥へ回すと、元に戻る。
#[test]
fn wheel_moves_the_view_up_and_down() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let before = sheet_area(&runner);

    turn_wheel(&mut runner, before.center(), (0., -53.));

    let after = sheet_area(&runner);
    assert_near(after.top, before.top - 53.);
    assert_near(after.left, before.left);

    turn_wheel(&mut runner, before.center(), (0., 53.));
    assert_near(sheet_area(&runner).top, before.top);
}

fn send_shift(runner: &mut TestingRunner, name: KeyboardEventName) {
    runner.send_event(PlatformEvent::Keyboard {
        name,
        key: Key::Named(NamedKey::Shift),
        code: Code::ShiftLeft,
        modifiers: Modifiers::SHIFT,
    });
    runner.sync_and_update();
}

// Shiftを押しながらホイールを手前へ回すと、表示が右へ動き、台紙はその分だけ左へ動く。Shiftを離すと、ホイールで上下に動く。
#[test]
fn shift_and_wheel_move_the_view_sideways() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let before = sheet_area(&runner);
    send_shift(&mut runner, KeyboardEventName::KeyDown);

    turn_wheel(&mut runner, before.center(), (0., -53.));

    let sideways = sheet_area(&runner);
    assert_near(sideways.left, before.left - 53.);
    assert_near(sideways.top, before.top);

    send_shift(&mut runner, KeyboardEventName::KeyUp);
    turn_wheel(&mut runner, before.center(), (0., -53.));

    let down = sheet_area(&runner);
    assert_near(down.left, before.left - 53.);
    assert_near(down.top, before.top - 53.);
}

// Shiftのキーを押したことは、修飾キーの印がまだ付いていない知らせでも覚える。macOSでは、Shiftを押した知らせに、修飾キーの印があとから付くためである。
#[test]
fn shift_pressed_without_its_modifier_still_turns_the_wheel_sideways() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let before = sheet_area(&runner);
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::Shift),
        code: Code::ShiftLeft,
        modifiers: Modifiers::empty(),
    });
    runner.sync_and_update();

    turn_wheel(&mut runner, before.center(), (0., -53.));

    assert_near(sheet_area(&runner).left, before.left - 53.);
    assert_near(sheet_area(&runner).top, before.top);
}

// Shiftを押していても、ホイールの量がすでに横にあるときは、縦と横を入れ替えずに左右に動く。macOSは、Shiftを押したホイールの量を、OSの側で横に変えて渡すためである。
#[test]
fn shift_and_a_sideways_wheel_still_move_the_view_sideways() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let before = sheet_area(&runner);
    send_shift(&mut runner, KeyboardEventName::KeyDown);

    turn_wheel(&mut runner, before.center(), (-53., 0.));

    assert_near(sheet_area(&runner).left, before.left - 53.);
    assert_near(sheet_area(&runner).top, before.top);
}

// 横に回したホイール（タッチパッドの横の動き）でも、表示が左右に動く。
#[test]
fn sideways_wheel_moves_the_view_sideways() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let before = sheet_area(&runner);

    turn_wheel(&mut runner, before.center(), (-20., 0.));

    let after = sheet_area(&runner);
    assert_near(after.left, before.left - 20.);
    assert_near(after.top, before.top);
}

// 台紙の設定のダイアログのような、モーダルなダイアログが出ている間は、ホイールを回しても、表示は動かない。
#[test]
fn wheel_moves_nothing_while_a_modal_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let before = sheet_area(&runner);
    let settings = label_area(&runner, |label| label == "設定")
        .expect("missing the settings button")
        .center();
    runner.click_cursor((f64::from(settings.0), f64::from(settings.1)));
    runner.sync_and_update();
    runner.sync_and_update();
    assert!(label_area(&runner, |label| label == "台紙の設定").is_some());

    turn_wheel(&mut runner, before.center(), (0., -53.));

    let after = sheet_area(&runner);
    assert_near(after.top, before.top);
    assert_near(after.left, before.left);
}

const VERTICAL_THUMB: &str = "縦のスクロールバーのつまみ";

// 縦のスクロールバーのつまみを下へ30pxドラッグすると、つまみはポインターについて動き、台紙は上へ動く。バーの端を越えてドラッグすると、台紙の下の縁は、表示の領域の上の縁から50pxの所で止まる。
#[test]
fn dragging_the_thumb_moves_the_view() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let thumb = labelled_areas(&runner, VERTICAL_THUMB)[0];
    let before = sheet_area(&runner);
    let (x, y) = thumb.center();

    drag(&mut runner, (x, y), (x, y + 30.));

    let moved = labelled_areas(&runner, VERTICAL_THUMB)[0];
    assert_near(moved.top, thumb.top + 30.);
    assert!(sheet_area(&runner).top < before.top);

    drag(&mut runner, (x, y + 30.), (x, y + 2000.));
    let view_top = labelled_areas(&runner, VERTICAL_BAR)[0].top;
    assert_near(sheet_area(&runner).bottom(), view_top + 50.);
}

fn click(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.click_cursor((f64::from(at.0), f64::from(at.1)));
    runner.sync_and_update();
}

// 縦のスクロールバーのつまみより下を押すと、表示が1画面分下へ動く。つまみより上を押すと、1画面分上へ戻る。
#[test]
fn clicking_the_bar_outside_the_thumb_moves_the_view_by_a_page() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (3000, 4000));
    press_with_shortcut_key(&mut runner, "0");
    release_shortcut_key(&mut runner);
    let page = WINDOW.1 - toolbar_area(&runner).bottom();
    let bar = labelled_areas(&runner, VERTICAL_BAR)[0];
    let before = sheet_area(&runner);

    click(&mut runner, (bar.center().0, bar.bottom() - 3.));
    assert_near(sheet_area(&runner).top, before.top - page);

    click(&mut runner, (bar.center().0, bar.top + 3.));
    assert_near(sheet_area(&runner).top, before.top);
}

const HORIZONTAL_THUMB: &str = "横のスクロールバーのつまみ";

// 横のスクロールバーのつまみを右へドラッグすると、つまみはポインターについて動き、台紙は左へ動く。つまみの外の右を押すと、表示が1画面分右へ動く。
#[test]
fn horizontal_bar_moves_the_view_sideways() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let thumb = labelled_areas(&runner, HORIZONTAL_THUMB)[0];
    let before = sheet_area(&runner);
    let (x, y) = thumb.center();

    drag(&mut runner, (x, y), (x + 30., y));

    let moved = labelled_areas(&runner, HORIZONTAL_THUMB)[0];
    assert_near(moved.left, thumb.left + 30.);
    let dragged = sheet_area(&runner);
    assert!(dragged.left < before.left);
    assert_near(dragged.top, before.top);

    let bar = labelled_areas(&runner, HORIZONTAL_BAR)[0];
    let page = bar.width + 12.;
    click(&mut runner, (bar.right() - 3., bar.center().1));
    assert_near(sheet_area(&runner).left, dragged.left - page);
}

// 右のボタンでは、つまみをドラッグしても、つまみの外を押しても、表示は動かない。
#[test]
fn right_button_on_the_scroll_bar_moves_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (3000, 4000));
    press_with_shortcut_key(&mut runner, "0");
    release_shortcut_key(&mut runner);
    let thumb = labelled_areas(&runner, VERTICAL_THUMB)[0];
    let bar = labelled_areas(&runner, VERTICAL_BAR)[0];
    let before = sheet_area(&runner);

    send_right_button(&mut runner, MouseEventName::MouseDown, thumb.center());
    runner.move_cursor(point((thumb.center().0, thumb.center().1 + 30.)));
    runner.sync_and_update();
    send_right_button(&mut runner, MouseEventName::MouseUp, thumb.center());
    send_right_button(
        &mut runner,
        MouseEventName::MouseDown,
        (bar.center().0, bar.bottom() - 3.),
    );
    send_right_button(
        &mut runner,
        MouseEventName::MouseUp,
        (bar.center().0, bar.bottom() - 3.),
    );

    assert_near(sheet_area(&runner).top, before.top);
}

// つまみのドラッグは、ボタンを離すと終わる。離したあとにポインターを動かしても、台紙は動かない。
#[test]
fn moving_the_pointer_after_the_release_moves_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let (x, y) = labelled_areas(&runner, VERTICAL_THUMB)[0].center();
    drag(&mut runner, (x, y), (x, y + 30.));
    let before = sheet_area(&runner);

    runner.move_cursor(point((x, y + 100.)));
    runner.sync_and_update();

    assert_near(sheet_area(&runner).top, before.top);
}

// スクロールバーが1本だけのときは、表示の領域の辺いっぱいに伸びる。2本のときは、角で重ならないように、どちらもその角の手前で終わる。
#[test]
fn scroll_bars_stop_short_only_where_they_meet() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (300, 2000));
    press_with_shortcut_key(&mut runner, "0");
    assert_near(labelled_areas(&runner, VERTICAL_BAR)[0].bottom(), WINDOW.1);

    let runner = show_large_sheet(&dir);
    let vertical = labelled_areas(&runner, VERTICAL_BAR)[0];
    let horizontal = labelled_areas(&runner, HORIZONTAL_BAR)[0];

    assert_near(horizontal.bottom(), WINDOW.1);
    assert_near(vertical.bottom(), horizontal.top);
    assert_near(horizontal.right(), vertical.left);
}

// 表示を動かしたあとでも、台紙の画像は、ドラッグしたカーソルの動いた分だけ動く。
#[test]
fn image_follows_the_cursor_after_the_view_moves() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let file = png(dir.path(), "sample.png", 200, 100);
    let center = (WINDOW.0 / 2., WINDOW.1 / 2.);
    drop_files(&mut runner, &[file], center);
    let dropped = image_areas(&runner)[0];
    turn_wheel(&mut runner, center, (-30., -40.));
    let before = image_areas(&runner)[0];
    assert_near(before.left, dropped.left - 30.);
    assert_near(before.top, dropped.top - 40.);
    let start = before.center();

    drag(&mut runner, start, (start.0 + 50., start.1 + 20.));

    let after = image_areas(&runner)[0];
    assert_near(after.left, before.left + 50.);
    assert_near(after.top, before.top + 20.);
}

fn send_space(runner: &mut TestingRunner, name: KeyboardEventName) {
    runner.send_event(PlatformEvent::Keyboard {
        name,
        key: Key::Character(" ".to_owned()),
        code: Code::Space,
        modifiers: Modifiers::empty(),
    });
    runner.sync_and_update();
}

// スペースキーを押したまま台紙をドラッグすると、台紙がカーソルについて動く。左上へ60px、40pxドラッグすると、台紙も左上へ60px、40px動く。
#[test]
fn dragging_with_the_space_key_held_moves_the_sheet_with_the_cursor() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let before = sheet_area(&runner);
    let from = (WINDOW.0 / 2., WINDOW.1 / 2.);
    send_space(&mut runner, KeyboardEventName::KeyDown);

    drag(&mut runner, from, (from.0 - 60., from.1 - 40.));

    let after = sheet_area(&runner);
    assert_near(after.left, before.left - 60.);
    assert_near(after.top, before.top - 40.);
}

// スペースキーを押したまま、選択した画像の上でドラッグしても、画像は動かず、台紙ごと表示が動く。
#[test]
fn dragging_a_selected_image_with_the_space_key_held_moves_the_view_instead() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let file = png(dir.path(), "sample.png", 200, 100);
    let center = (WINDOW.0 / 2., WINDOW.1 / 2.);
    drop_files(&mut runner, &[file], center);
    let sheet_before = sheet_area(&runner);
    let image_before = image_areas(&runner)[0];
    send_space(&mut runner, KeyboardEventName::KeyDown);

    drag(&mut runner, center, (center.0 + 30., center.1 + 20.));

    let sheet_after = sheet_area(&runner);
    let image_after = image_areas(&runner)[0];
    assert_near(sheet_after.left, sheet_before.left + 30.);
    assert_near(sheet_after.top, sheet_before.top + 20.);
    assert_near(
        image_after.left - sheet_after.left,
        image_before.left - sheet_before.left,
    );
    assert_near(
        image_after.top - sheet_after.top,
        image_before.top - sheet_before.top,
    );
}

// スペースキーを離したことが届いてから600ms後に始めたドラッグでは、表示は動かない。
#[test]
fn dragging_600ms_after_the_space_key_is_released_moves_nothing() {
    let dir = TempDir::new().unwrap();
    let (mut runner, now, start) = show_large_sheet_with_clock(&dir);
    let before = sheet_area(&runner);
    let from = (WINDOW.0 / 2., WINDOW.1 / 2.);
    send_space(&mut runner, KeyboardEventName::KeyDown);
    send_space(&mut runner, KeyboardEventName::KeyUp);

    now.set(start + Duration::from_millis(600));
    drag(&mut runner, from, (from.0 - 60., from.1 - 40.));

    assert_near(sheet_area(&runner).left, before.left);
    assert_near(sheet_area(&runner).top, before.top);
}

// テキストオブジェクトを選んでいる間は、スペースキーを押したままドラッグしても、表示は動かない。
#[test]
fn space_key_held_while_a_text_is_selected_does_not_move_the_view() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    super::text::add_sample_text(&mut runner);
    let text = super::text::text_areas(&runner)[0].center();
    let before = sheet_area(&runner);
    send_space(&mut runner, KeyboardEventName::KeyDown);

    drag(&mut runner, text, (text.0 - 60., text.1 - 40.));

    assert_near(sheet_area(&runner).left, before.left);
    assert_near(sheet_area(&runner).top, before.top);
}

// スペースキーを押している間は、台紙の上のカーソルが手の形になり、ドラッグの間はつかんだ手の形になる。離してから600ms後にポインターを動かすと、ふつうの形に戻る。
#[test]
fn cursor_is_a_hand_while_the_space_key_is_held() {
    let dir = TempDir::new().unwrap();
    let (mut runner, now, start) = show_large_sheet_with_clock(&dir);
    let at = (WINDOW.0 / 2., WINDOW.1 / 2.);
    runner.move_cursor(point(at));
    send_space(&mut runner, KeyboardEventName::KeyDown);
    runner.move_cursor(point(at));
    assert_eq!(runner.cursor_icon(), CursorIcon::Grab);

    runner.press_cursor(point(at));
    runner.move_cursor(point((at.0 + 10., at.1)));
    assert_eq!(runner.cursor_icon(), CursorIcon::Grabbing);
    runner.release_cursor(point((at.0 + 10., at.1)));

    send_space(&mut runner, KeyboardEventName::KeyUp);
    now.set(start + Duration::from_millis(600));
    runner.move_cursor(point(at));
    runner.move_cursor(point(at));
    assert_eq!(runner.cursor_icon(), CursorIcon::Default);
}

// スペースキーを押したまま、台紙の外の灰色の枠の上でドラッグしても、表示が動く。100%の300px×2000pxの台紙で、左の枠を上へ50pxドラッグすると、台紙も上へ50px動く。
#[test]
fn dragging_the_frame_with_the_space_key_held_moves_the_view() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), WINDOW, (300, 2000));
    press_with_shortcut_key(&mut runner, "0");
    release_shortcut_key(&mut runner);
    let before = sheet_area(&runner);
    let from = (before.left - 20., WINDOW.1 / 2.);
    send_space(&mut runner, KeyboardEventName::KeyDown);

    drag(&mut runner, from, (from.0, from.1 - 50.));

    assert_near(sheet_area(&runner).top, before.top - 50.);
}

// オブジェクトパネルの「＋」のボタンをマウスで押したあとでも、スペースキーはそのボタンを押さず、押したままドラッグすると表示が動く。100%の3000px×2000pxの台紙は、「＋」で125%の3750pxの幅になり、そのあとスペースキーを押しても3750pxのままで、ドラッグした分だけ動く。
#[test]
fn space_key_after_a_button_is_clicked_moves_the_view_instead_of_pressing_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let plus = label_area(&runner, |label| label == "＋").unwrap().center();
    click(&mut runner, plus);
    let before = sheet_area(&runner);
    assert_near(before.width, 3750.);
    let from = (WINDOW.0 / 2., WINDOW.1 / 2.);

    send_space(&mut runner, KeyboardEventName::KeyDown);
    send_space(&mut runner, KeyboardEventName::KeyDown);
    drag(&mut runner, from, (from.0 - 60., from.1 - 40.));

    let after = sheet_area(&runner);
    assert_near(after.width, 3750.);
    assert_near(after.left, before.left - 60.);
    assert_near(after.top, before.top - 40.);
}

// ツールバーの「保存」をマウスで押したあとに、スペースキーを押しても、保存はもう一度押されない。保存の先を尋ねるのは1回だけである。
#[test]
fn space_key_after_the_save_button_is_clicked_does_not_press_it_again() {
    let dir = TempDir::new().unwrap();
    let dialog = super::saving::FakeDialog::default();
    let mut runner = super::saving::show(&dir, &dialog);
    super::saving::press_save(&mut runner);
    assert_eq!(dialog.asked().len(), 1);

    send_space(&mut runner, KeyboardEventName::KeyDown);
    send_space(&mut runner, KeyboardEventName::KeyDown);

    assert_eq!(dialog.asked().len(), 1);
}

// スペースキーを押している間に、テキストオブジェクトが選ばれると、続くスペースキーのあとのドラッグで、表示は動かない。
#[test]
fn space_key_held_stops_moving_the_view_when_a_text_gets_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    send_space(&mut runner, KeyboardEventName::KeyDown);
    super::text::add_sample_text(&mut runner);
    send_space(&mut runner, KeyboardEventName::KeyDown);
    let text = super::text::text_areas(&runner)[0].center();
    let before = sheet_area(&runner);

    drag(&mut runner, text, (text.0 - 60., text.1 - 40.));

    assert_near(sheet_area(&runner).left, before.left);
    assert_near(sheet_area(&runner).top, before.top);
}

// スペースキーを押したままのドラッグは、キーリピートで、スペースキーを離したことと押したことが交互に届いても、ボタンを離すまで続く。Windowsは、キーリピートのたびに両方を送る。
#[test]
fn space_drag_goes_on_through_key_repeats_until_the_button_is_released() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let before = sheet_area(&runner);
    let from = (WINDOW.0 / 2., WINDOW.1 / 2.);
    send_space(&mut runner, KeyboardEventName::KeyDown);
    runner.press_cursor(point(from));
    runner.move_cursor(point((from.0 - 30., from.1)));
    runner.sync_and_update();

    send_space(&mut runner, KeyboardEventName::KeyUp);
    send_space(&mut runner, KeyboardEventName::KeyDown);
    runner.move_cursor(point((from.0 - 60., from.1)));
    runner.sync_and_update();
    send_space(&mut runner, KeyboardEventName::KeyUp);
    runner.move_cursor(point((from.0 - 90., from.1)));
    runner.sync_and_update();
    runner.release_cursor(point((from.0 - 90., from.1)));

    assert_near(sheet_area(&runner).left, before.left - 90.);
}

// スペースキーを押したままでも、ボタンを離したあとにポインターを動かすと、表示は動かない。
#[test]
fn moving_the_pointer_after_a_space_drag_ends_moves_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let from = (WINDOW.0 / 2., WINDOW.1 / 2.);
    send_space(&mut runner, KeyboardEventName::KeyDown);
    drag(&mut runner, from, (from.0 - 30., from.1));
    runner.release_cursor(point((from.0 - 30., from.1)));
    runner.sync_and_update();
    let before = sheet_area(&runner);

    runner.move_cursor(point((from.0 - 90., from.1)));
    runner.sync_and_update();

    assert_near(sheet_area(&runner).left, before.left);
}

// 台紙の設定のダイアログが出ている間は、スペースキーを押したままドラッグしても、表示は動かない。
#[test]
fn space_key_drag_moves_nothing_while_a_modal_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let settings = label_area(&runner, |label| label == "設定")
        .unwrap()
        .center();
    click(&mut runner, settings);
    let before = sheet_area(&runner);
    let from = (40., WINDOW.1 - 40.);
    send_space(&mut runner, KeyboardEventName::KeyDown);

    drag(&mut runner, from, (from.0 + 60., from.1 - 40.));

    assert_near(sheet_area(&runner).left, before.left);
    assert_near(sheet_area(&runner).top, before.top);
}

// スペースキーを押している間も、スクロールバーのつまみをドラッグすると、つまみがポインターについて動く。
#[test]
fn thumb_drag_works_while_the_space_key_is_held() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    send_space(&mut runner, KeyboardEventName::KeyDown);
    let thumb = labelled_areas(&runner, VERTICAL_THUMB)[0];
    let (x, y) = thumb.center();

    drag(&mut runner, (x, y), (x, y + 30.));

    assert_near(
        labelled_areas(&runner, VERTICAL_THUMB)[0].top,
        thumb.top + 30.,
    );
}

// スペースキーではないキーを押したあとに、台紙の何もない所をドラッグしても、表示は動かない。
#[test]
fn dragging_after_another_key_is_pressed_moves_nothing() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    runner.press_key(Key::Character("a".to_owned()));
    let before = sheet_area(&runner);
    let from = (WINDOW.0 / 2., WINDOW.1 / 2.);

    drag(&mut runner, from, (from.0 - 60., from.1 - 40.));

    assert_near(sheet_area(&runner).left, before.left);
    assert_near(sheet_area(&runner).top, before.top);
}

// スペースキーを離したことが届いても、599ms以内に始めたドラッグでは、表示が動く。Windowsは、スペースキーを押すとすぐに、離したことも送る。キーリピートの次の押したことは、512ms後に届く。
#[test]
fn drag_within_599ms_after_a_space_key_release_moves_the_view() {
    let dir = TempDir::new().unwrap();
    let (mut runner, now, start) = show_large_sheet_with_clock(&dir);
    let before = sheet_area(&runner);
    let from = (WINDOW.0 / 2., WINDOW.1 / 2.);
    send_space(&mut runner, KeyboardEventName::KeyDown);
    send_space(&mut runner, KeyboardEventName::KeyUp);

    now.set(start + Duration::from_millis(599));
    drag(&mut runner, from, (from.0 - 60., from.1 - 40.));

    assert_near(sheet_area(&runner).left, before.left - 60.);
    assert_near(sheet_area(&runner).top, before.top - 40.);
}
