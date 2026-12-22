use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_ui::{MenuBar, MenuCommand};
use tempfile::TempDir;

use super::leaving::has_question;
use super::modal_input::{press_menu, with_menu_bar};
use super::saving::FakeDialog;
use super::waiting::settle;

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
