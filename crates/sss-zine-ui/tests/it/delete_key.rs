use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::object_opacity::{KINDS, Kind, file_with_look, opened};
use super::saving::FakeDialog;
use super::selection::{click_item, frame_areas};
use super::text::items;
use super::waiting::settle;

fn send_key(runner: &mut TestingRunner, key: NamedKey, modifiers: Modifiers) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(key),
        code: Code::Unidentified,
        modifiers,
    });
    settle(runner);
}

fn press_delete(runner: &mut TestingRunner) {
    send_key(runner, NamedKey::Delete, Modifiers::empty());
}

fn two_objects(dir: &TempDir, kind: Kind) -> TestingRunner {
    let file = file_with_look(dir.path(), kind, r#""opacity": 100"#);
    let runner = opened(dir, file, &FakeDialog::default());
    assert_eq!(items(&runner).len(), 2);
    runner
}

// パネルの項目をクリックしてオブジェクトを選び、Deleteを押すと、そのオブジェクトだけが台紙とパネルから消え、選択の枠も消える。画像、描画オブジェクト、テキストオブジェクトのどれも同じである。続けて押しても、残りのオブジェクトは消えない。
#[test]
fn delete_key_removes_only_the_object_selected_in_the_panel() {
    for kind in KINDS {
        let dir = TempDir::new().unwrap();
        let mut runner = two_objects(&dir, kind);
        let lower = items(&runner)[1].name.clone();
        click_item(&mut runner, 0);
        assert_eq!(frame_areas(&runner).len(), 1, "{kind:?}");

        press_delete(&mut runner);
        press_delete(&mut runner);

        let left = items(&runner);
        assert_eq!(left.len(), 1, "{kind:?}");
        assert_eq!(left[0].name, lower, "{kind:?}");
        assert!(frame_areas(&runner).is_empty(), "{kind:?}");
    }
}
