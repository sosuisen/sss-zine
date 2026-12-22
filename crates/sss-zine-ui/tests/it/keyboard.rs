use freya::prelude::*;
use freya_testing::prelude::*;

use super::sheet_view::{Area, area_of, painted_color};
use super::waiting::settle;

const FOCUS_RING: [u8; 3] = [0, 120, 255];
const FOCUS_FILL: [u8; 3] = [45, 95, 165];

pub(super) fn press(runner: &mut TestingRunner, key: Key) {
    runner.press_key(key);
    settle(runner);
}

pub(super) fn space() -> Key {
    Key::Character(" ".into())
}

pub(super) fn shift_tab(runner: &mut TestingRunner) {
    for name in [KeyboardEventName::KeyDown, KeyboardEventName::KeyUp] {
        runner.send_event(PlatformEvent::Keyboard {
            name,
            key: Key::Named(NamedKey::Tab),
            code: Code::Tab,
            modifiers: Modifiers::SHIFT,
        });
    }
    settle(runner);
}

pub(super) fn navigate_with_the_keyboard(runner: &TestingRunner) {
    runner.run_in(|| {
        let mut mode = Platform::get().current_window().navigation_mode;
        mode.set(NavigationMode::Keyboard);
    });
}

pub(super) fn focused_role(runner: &mut TestingRunner) -> Option<AccessibilityRole> {
    let focus = runner.sync_and_update().focus;
    runner.find(|_, element| {
        let accessibility = element.accessibility();
        (accessibility.a11y_id == Some(focus)).then(|| accessibility.builder.role())
    })
}

pub(super) fn focused_name(runner: &mut TestingRunner) -> Option<String> {
    let focus = runner.sync_and_update().focus;
    runner.find(|_, element| {
        let accessibility = element.accessibility();
        (accessibility.a11y_id == Some(focus))
            .then(|| accessibility.builder.label().map(str::to_owned))
            .flatten()
    })
}

pub(super) fn focused_area(runner: &mut TestingRunner) -> Option<super::sheet_view::Area> {
    let focus = runner.sync_and_update().focus;
    runner.find(|node, element| {
        (element.accessibility().a11y_id == Some(focus)).then(|| super::sheet_view::area_of(&node))
    })
}

pub(super) fn has_focus_ring(runner: &mut TestingRunner) -> bool {
    let ring = Border::new()
        .fill(Color::from_rgb(FOCUS_RING[0], FOCUS_RING[1], FOCUS_RING[2]))
        .width(2.)
        .alignment(BorderAlignment::Inner);
    let focus = runner.sync_and_update().focus;
    runner
        .find(|_, element| {
            (element.accessibility().a11y_id == Some(focus))
                .then(|| Rect::try_downcast(element).map(|rect| rect.style.borders.contains(&ring)))
                .flatten()
        })
        .unwrap_or(false)
}

pub(super) fn filled_rows(runner: &mut TestingRunner) -> Vec<String> {
    runner.sync_and_update();
    let mut rows: Vec<(String, Area)> = Vec::new();
    let found = runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::ListBoxOption)
            .then(|| accessibility.builder.label().map(str::to_owned))
            .flatten()
            .map(|name| (name, area_of(&node)))
    });
    for (name, area) in found {
        match rows.iter_mut().find(|(known, _)| *known == name) {
            Some(row) if area.left < row.1.left => row.1 = area,
            Some(_) => {}
            None => rows.push((name, area)),
        }
    }
    rows.into_iter()
        .filter(|(_, area)| painted_color(runner, (area.left + 3., area.center().1)) == FOCUS_FILL)
        .map(|(name, _)| name)
        .collect()
}

pub(super) fn is_focused_on(
    runner: &mut TestingRunner,
    role: AccessibilityRole,
    name: &str,
) -> bool {
    focused_role(runner) == Some(role) && focused_name(runner).as_deref() == Some(name)
}

pub(super) fn shift_tab_to(runner: &mut TestingRunner, role: AccessibilityRole, name: &str) {
    for _ in 0..12 {
        if is_focused_on(runner, role, name) {
            return;
        }
        shift_tab(runner);
    }
    panic!("Shift+Tab does not reach {name}");
}
