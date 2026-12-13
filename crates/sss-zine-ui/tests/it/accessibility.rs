use std::collections::HashSet;

use accesskit::{NodeId, TreeUpdate};
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::sheet_settings::show_settings;
use super::sheet_size_dialog::{backspaces, color_code_field, typed_character};

pub(super) fn duplicate_children(update: &TreeUpdate) -> Vec<NodeId> {
    let mut seen = HashSet::new();
    update
        .nodes
        .iter()
        .flat_map(|(_, node)| node.children().iter().copied())
        .filter(|child| !seen.insert(*child))
        .collect()
}

fn updates_after_events(runner: &mut TestingRunner, events: Vec<PlatformEvent>) -> Vec<TreeUpdate> {
    events
        .into_iter()
        .map(|event| {
            runner.send_event(event);
            runner.sync_and_update()
        })
        .collect()
}

// 色のコードの欄でバックスペースを打っても、1回の更新に同じ子が2回出ない。
#[test]
fn backspace_in_the_color_code_field_lists_no_child_twice() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    runner.click_cursor(color_code_field(&runner).center);
    runner.sync_and_update();

    let updates = updates_after_events(&mut runner, backspaces(1));

    for update in &updates {
        assert_eq!(duplicate_children(update), Vec::<NodeId>::new());
    }
}

// 色のコードの欄に、正しい値、正しくない値、正しい値の順に打っても、1回の更新に同じ子が2回出ない。
#[test]
fn valid_invalid_valid_color_codes_list_no_child_twice() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_settings(&dir);
    runner.click_cursor(color_code_field(&runner).center);
    runner.sync_and_update();
    let mut events = backspaces(1);
    events.push(typed_character("0"));
    events.extend(backspaces(1));
    events.push(typed_character("f"));

    let updates = updates_after_events(&mut runner, events);

    for update in &updates {
        assert_eq!(duplicate_children(update), Vec::<NodeId>::new());
    }
}
