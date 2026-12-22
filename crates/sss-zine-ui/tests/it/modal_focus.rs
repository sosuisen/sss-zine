use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_ui::{MenuBar, MenuCommand};
use tempfile::TempDir;

use super::background_image::click_label;
use super::drawing_menu::{REFUSING, put};
use super::leaving::{has_label, has_question, press_discard};
use super::missing_font_dialog::{MISSING, file_with_fonts, notice, started_with};
use super::modal_input::{
    ABOUT, APP_SETTINGS, SHEET_SETTINGS, press_menu, show_failure, show_placements,
    wait_for_the_file_dialog, with_menu_bar,
};
use super::saving::FakeDialog;
use super::sheet_settings::click_the_dialog_width;
use super::sheet_size_dialog::fields;
use super::sheet_view::{cancelled_dialogs, start_new_sheet};
use super::waiting::settle;
use std::rc::Rc;

const TABS: usize = 12;

fn navigate_with_the_keyboard(runner: &TestingRunner) {
    runner.run_in(|| {
        let mut mode = Platform::get().current_window().navigation_mode;
        mode.set(NavigationMode::Keyboard);
    });
}

fn focusable_ids(runner: &TestingRunner) -> Vec<AccessibilityId> {
    runner.find_many(|_, element| {
        let accessibility = element.accessibility();
        accessibility
            .a11y_focusable
            .is_enabled()
            .then_some(accessibility.a11y_id)
            .flatten()
    })
}

fn focused(runner: &mut TestingRunner) -> AccessibilityId {
    runner.sync_and_update().focus
}

fn press(runner: &mut TestingRunner, key: Key, modifiers: Modifiers) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key,
        code: Code::Unidentified,
        modifiers,
    });
    settle(runner);
}

fn tab(runner: &mut TestingRunner) {
    press(runner, Key::Named(NamedKey::Tab), Modifiers::empty());
}

fn tab_back(runner: &mut TestingRunner) {
    press(runner, Key::Named(NamedKey::Tab), Modifiers::SHIFT);
}

fn visited(runner: &mut TestingRunner, step: fn(&mut TestingRunner)) -> Vec<AccessibilityId> {
    (0..TABS)
        .map(|_| {
            step(runner);
            focused(runner)
        })
        .collect()
}

fn assert_stays_inside(visits: &[AccessibilityId], under: &[AccessibilityId]) {
    let escaped: Vec<_> = visits.iter().filter(|id| under.contains(id)).collect();
    assert!(
        escaped.is_empty(),
        "the focus went under the dialog: {escaped:?}"
    );
}

fn assert_goes_around(visits: &[AccessibilityId], count: usize) {
    let mut seen = visits[..count].to_vec();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(
        seen.len(),
        count,
        "the focus did not visit {count} elements: {visits:?}"
    );
    assert!(
        visits
            .windows(count + 1)
            .all(|window| window[0] == window[count]),
        "the focus did not go around {count} elements: {visits:?}"
    );
}

fn opened(
    dir: &TempDir,
    menu_bar: &MenuBar,
    open: impl FnOnce(&mut TestingRunner),
) -> (TestingRunner, Vec<AccessibilityId>) {
    let mut runner = with_menu_bar(dir, &FakeDialog::default(), menu_bar);
    navigate_with_the_keyboard(&runner);
    let under = focusable_ids(&runner);
    open(&mut runner);
    (runner, under)
}

fn with_the_save_question(
    dir: &TempDir,
    menu_bar: &MenuBar,
) -> (TestingRunner, Vec<AccessibilityId>) {
    let mut runner = with_menu_bar(dir, &FakeDialog::default(), menu_bar);
    navigate_with_the_keyboard(&runner);
    let under = focusable_ids(&runner);
    press_menu(&mut runner, menu_bar, MenuCommand::Quit);
    assert!(has_question(&runner));
    (runner, under)
}

// 保存を確かめるダイアログが出ている間は、Tabを何度押しても、フォーカスはダイアログの下のボタンや欄に移らない。
#[test]
fn tab_keeps_the_focus_inside_the_save_question() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let (mut runner, under) = with_the_save_question(&dir, &menu_bar);

    let visits = visited(&mut runner, tab);

    assert_stays_inside(&visits, &under);
}

// 保存を確かめるダイアログが出ている間は、Shift+Tabを何度押しても、フォーカスはダイアログの下のボタンや欄に移らない。
#[test]
fn shift_tab_keeps_the_focus_inside_the_save_question() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let (mut runner, under) = with_the_save_question(&dir, &menu_bar);

    let visits = visited(&mut runner, tab_back);

    assert_stays_inside(&visits, &under);
}

// 保存を確かめるダイアログでは、Tabは3つのボタンを順に回る。
#[test]
fn tab_goes_around_the_three_buttons_of_the_save_question() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let (mut runner, _) = with_the_save_question(&dir, &menu_bar);

    let visits = visited(&mut runner, tab);

    assert_goes_around(&visits, 3);
}

// 保存を確かめるダイアログでは、Shift+Tabは、Tabと逆の順に3つのボタンを回る。
#[test]
fn shift_tab_goes_around_the_buttons_in_the_reverse_order() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let (mut runner, _) = with_the_save_question(&dir, &menu_bar);
    let forward = visited(&mut runner, tab);

    let backward = visited(&mut runner, tab_back);

    assert_goes_around(&backward, 3);
    assert_eq!(backward[0], forward[TABS - 2]);
    assert_eq!(backward[1], forward[TABS - 3]);
}

// アプリの設定のダイアログが出ている間は、TabでもShift+Tabでも、フォーカスはダイアログの下に移らない。
#[test]
fn tab_keeps_the_focus_inside_the_app_settings() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let (mut runner, under) = opened(&dir, &menu_bar, |runner| {
        press_menu(runner, &menu_bar, MenuCommand::AppSettings);
        assert!(has_label(runner, APP_SETTINGS));
    });

    let mut visits = visited(&mut runner, tab);
    visits.extend(visited(&mut runner, tab_back));

    assert_stays_inside(&visits, &under);
}

// 「このアプリについて」のダイアログが出ている間は、TabでもShift+Tabでも、フォーカスはダイアログの下に移らない。
#[test]
fn tab_keeps_the_focus_inside_the_about_dialog() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let (mut runner, under) = opened(&dir, &menu_bar, |runner| {
        press_menu(runner, &menu_bar, MenuCommand::About);
        assert!(has_label(runner, ABOUT));
    });

    let mut visits = visited(&mut runner, tab);
    visits.extend(visited(&mut runner, tab_back));

    assert_stays_inside(&visits, &under);
}

// 台紙の設定のダイアログが出ている間は、Tabは欄の間を動き、TabでもShift+Tabでも、フォーカスはダイアログの下に移らない。
#[test]
fn tab_moves_between_the_fields_of_the_sheet_settings_only() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let (mut runner, under) = opened(&dir, &menu_bar, |runner| {
        click_label(runner, "設定");
        assert!(has_label(runner, SHEET_SETTINGS));
    });

    let mut visits = visited(&mut runner, tab);
    visits.extend(visited(&mut runner, tab_back));

    assert_stays_inside(&visits, &under);
    let mut fields = visits.clone();
    fields.sort_unstable();
    fields.dedup();
    assert!(
        fields.len() > 2,
        "the focus did not move between the fields: {visits:?}"
    );
}

// 台紙サイズのダイアログが出ている間は、TabでもShift+Tabでも、フォーカスは後ろの台紙の画面に移らない。
#[test]
fn tab_keeps_the_focus_inside_the_size_dialog() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let (mut runner, under) = opened(&dir, &menu_bar, |runner| {
        press_menu(runner, &menu_bar, MenuCommand::New);
        press_discard(runner);
        settle(runner);
    });

    let mut visits = visited(&mut runner, tab);
    visits.extend(visited(&mut runner, tab_back));

    assert_stays_inside(&visits, &under);
}

// 背景画像の置き方を選ぶダイアログが出ている間は、TabでもShift+Tabでも、フォーカスはダイアログの下に移らない。
#[test]
fn tab_keeps_the_focus_inside_the_placements() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let (mut runner, under) = opened(&dir, &menu_bar, |runner| show_placements(runner, &dir));

    let mut visits = visited(&mut runner, tab);
    visits.extend(visited(&mut runner, tab_back));

    assert_stays_inside(&visits, &under);
}

// 図形を加えられなかったエラーのダイアログが出ている間は、TabでもShift+Tabでも、フォーカスはダイアログの下に移らない。
#[test]
fn tab_keeps_the_focus_inside_the_shape_failure() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    put(dir.path(), "shapes/sample.wasm", REFUSING);
    let (mut runner, under) = opened(&dir, &menu_bar, show_failure);

    let mut visits = visited(&mut runner, tab);
    visits.extend(visited(&mut runner, tab_back));

    assert_stays_inside(&visits, &under);
}

// 機械にないフォントのダイアログが出ている間は、TabでもShift+Tabでも、フォーカスはダイアログの下に移らない。
#[test]
fn tab_keeps_the_focus_inside_the_missing_fonts() {
    let dir = TempDir::new().unwrap();
    let mut runner = started_with(dir.path(), file_with_fonts(dir.path(), &[MISSING]));
    navigate_with_the_keyboard(&runner);
    assert!(notice(&runner));

    let mut visits = visited(&mut runner, tab);
    visits.extend(visited(&mut runner, tab_back));
    runner.press_key(Key::Named(NamedKey::Escape));
    settle(&mut runner);

    assert!(!notice(&runner));
    assert_stays_inside(&visits, &focusable_ids(&runner));
}

// OSのファイルのダイアログの答えを待つ間は、TabでもShift+Tabでも、フォーカスは窓のボタンや欄に移らない。
#[test]
fn tab_reaches_nothing_while_the_file_dialog_is_open() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &dialog, &menu_bar);
    navigate_with_the_keyboard(&runner);
    let under = focusable_ids(&runner);
    wait_for_the_file_dialog(&mut runner, &dialog, &menu_bar);

    let mut visits = visited(&mut runner, tab);
    visits.extend(visited(&mut runner, tab_back));

    assert_stays_inside(&visits, &under);
}

// 台紙の設定のダイアログの上に保存を確かめるダイアログが出ている間は、Tabは下の台紙の設定の欄に移らない。
#[test]
fn tab_stays_in_the_save_question_over_the_sheet_settings() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let (mut runner, _) = opened(&dir, &menu_bar, |runner| click_label(runner, "設定"));
    let under = focusable_ids(&runner);
    press_menu(&mut runner, &menu_bar, MenuCommand::Quit);
    assert!(has_question(&runner));

    let mut visits = visited(&mut runner, tab);
    visits.extend(visited(&mut runner, tab_back));

    assert_stays_inside(&visits, &under);
}

// 台紙の設定のダイアログの上の保存を確かめるダイアログをEscで閉じると、Tabは台紙の設定の欄を回り、台紙の画面には移らない。
#[test]
fn tab_goes_back_into_the_sheet_settings_after_the_question_closes() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let (mut runner, under) = opened(&dir, &menu_bar, |runner| click_label(runner, "設定"));
    let settings = focusable_ids(&runner);
    press_menu(&mut runner, &menu_bar, MenuCommand::Quit);
    runner.press_key(Key::Named(NamedKey::Escape));
    settle(&mut runner);
    assert!(!has_question(&runner));

    let visits = visited(&mut runner, tab);

    assert_stays_inside(&visits, &under);
    assert!(
        visits
            .iter()
            .any(|id| settings.contains(id) && !under.contains(id))
    );
}

// ダイアログを閉じたあとは、フォーカスは、どのボタンや欄にもない。
#[test]
fn focus_is_on_nothing_after_the_save_question_is_cancelled() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let (mut runner, under) = with_the_save_question(&dir, &menu_bar);

    runner.press_key(Key::Named(NamedKey::Escape));
    settle(&mut runner);

    assert!(!has_question(&runner));
    let focus = focused(&mut runner);
    assert!(!under.contains(&focus) && !focusable_ids(&runner).contains(&focus));
}

// ダイアログが出ていないときは、Tabは、今までどおり、窓のボタンや欄を木の順に回る。
#[test]
fn tab_without_a_dialog_follows_the_order_of_the_screen() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = with_menu_bar(&dir, &FakeDialog::default(), &menu_bar);
    navigate_with_the_keyboard(&runner);
    let order = focusable_ids(&runner);

    let visits = visited(&mut runner, tab);

    assert_eq!(visits, order[..TABS]);
}

fn new_ids(runner: &TestingRunner, under: &[AccessibilityId]) -> Vec<AccessibilityId> {
    focusable_ids(runner)
        .into_iter()
        .filter(|id| !under.contains(id))
        .collect()
}

// 保存を確かめるダイアログが出たあとの最初のTabで、フォーカスは、ダイアログの最初のボタンに移る。
#[test]
fn first_tab_focuses_the_first_button_of_the_save_question() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let (mut runner, under) = with_the_save_question(&dir, &menu_bar);
    let ids = new_ids(&runner, &under);

    tab(&mut runner);

    assert_eq!(focused(&mut runner), ids[1]);
}

// 台紙がないときの台紙サイズのダイアログで、欄のフォーカスをEscで外したあとのTabは、ダイアログの最初のボタンや欄に移る。
#[test]
fn tab_after_escape_in_a_field_goes_to_the_first_element_of_the_size_dialog() {
    let dir = TempDir::new().unwrap();
    let mut runner = start_new_sheet(dir.path(), (1024., 768.), 1., cancelled_dialogs());
    navigate_with_the_keyboard(&runner);
    let ids = focusable_ids(&runner);
    runner.click_cursor(fields(&runner)[0].center);
    settle(&mut runner);
    runner.press_key(Key::Named(NamedKey::Escape));
    settle(&mut runner);
    assert!(!ids.contains(&focused(&mut runner)));

    tab(&mut runner);

    assert_eq!(focused(&mut runner), ids[1]);
}

// 台紙の設定のダイアログで、欄のフォーカスをEscで外してCtrl+Tabを押したあとに欄を押すと、フォーカスは押した欄に移る。
#[test]
fn field_pressed_after_control_tab_keeps_the_focus() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let (mut runner, _) = opened(&dir, &menu_bar, |runner| click_label(runner, "設定"));
    click_the_dialog_width(&mut runner);
    settle(&mut runner);
    let field = focused(&mut runner);
    runner.press_key(Key::Named(NamedKey::Escape));
    settle(&mut runner);
    press(&mut runner, Key::Named(NamedKey::Tab), Modifiers::CONTROL);

    click_the_dialog_width(&mut runner);
    settle(&mut runner);

    assert_eq!(focused(&mut runner), field);
}

pub(super) fn focus_like_a_window(runner: &TestingRunner) {
    runner.run_in(|| {
        let mut window = Platform::get().current_window();
        let (inner, focused) = (window.sender.clone(), window.focused_accessibility_id);
        window.sender = Rc::new(move |event| {
            if let UserEvent::FocusAccessibilityNode(AccessibilityFocusStrategy::Node(id)) = &event
            {
                let mut focused = focused;
                focused.set_if_modified(*id);
            }
            inner(event);
        });
        Platform::get().register_window(window);
    });
}

// 実際の窓のように、要素へのフォーカスの頼みで、すぐにフォーカスのidが変わっても、Tabはダイアログの中だけを回る。
#[test]
fn tab_goes_around_the_save_question_when_the_window_takes_the_focus_at_once() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let (mut runner, under) = with_the_save_question(&dir, &menu_bar);
    focus_like_a_window(&runner);

    let visits = visited(&mut runner, tab);

    assert_stays_inside(&visits, &under);
    assert_goes_around(&visits, 3);
}

// 実際の窓のように、要素へのフォーカスの頼みで、すぐにフォーカスのidが変わっても、Shift+Tabはダイアログの中だけを回る。
#[test]
fn shift_tab_goes_around_the_save_question_when_the_window_takes_the_focus_at_once() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let (mut runner, under) = with_the_save_question(&dir, &menu_bar);
    focus_like_a_window(&runner);

    let visits = visited(&mut runner, tab_back);

    assert_stays_inside(&visits, &under);
    assert_goes_around(&visits, 3);
}
