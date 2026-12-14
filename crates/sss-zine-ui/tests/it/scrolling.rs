use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::SHORTCUT_KEY;
use super::sheet_view::show_sheet;
use super::text::labelled_areas;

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
