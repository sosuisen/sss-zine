use std::time::{Duration, Instant};

use accesskit::NodeId;
use freya::prelude::*;
use freya_testing::{TestingNode, prelude::*};

use super::sheet_view::{Area, area_of};

const STEP: Duration = Duration::from_millis(10);
const LIMIT: Duration = Duration::from_secs(10);

pub(super) fn wait_until(
    runner: &mut TestingRunner,
    what: &str,
    mut done: impl FnMut(&mut TestingRunner) -> bool,
) {
    let started = Instant::now();
    while !done(runner) {
        assert!(started.elapsed() < LIMIT, "waited {LIMIT:?} for: {what}");
        runner.poll_n(STEP, 1);
    }
}

pub(super) fn shown_label_area(runner: &TestingRunner, name: &str) -> Option<Area> {
    let root = runner.find(|node, _| Some(node))?;
    opaque_label_area(&root, name)
}

fn opaque_label_area(node: &TestingNode, name: &str) -> Option<Area> {
    let element = node.element();
    if Label::try_downcast(element.as_ref()).is_some_and(|label| label.text == name) {
        return Some(area_of(node));
    }
    let opacity = Rect::try_downcast(element.as_ref())
        .and_then(|rect| rect.effect)
        .and_then(|effect| effect.opacity)
        .unwrap_or(1.);
    if opacity < 1. {
        return None;
    }
    node.children()
        .iter()
        .find_map(|child| opaque_label_area(child, name))
}

pub(super) fn click_into_field(runner: &mut TestingRunner, at: (f32, f32)) {
    let field = runner
        .find_many(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::TextInput)
                .then(|| (area_of(&node), accessibility.a11y_id))
        })
        .into_iter()
        .find_map(|(area, id)| id.filter(|_| area.contains(at)))
        .unwrap_or_else(|| panic!("no field at {at:?}"));
    runner.click_cursor((f64::from(at.0), f64::from(at.1)));
    wait_until(runner, &format!("focus on the field at {at:?}"), |runner| {
        runner.sync_and_update().focus == field
    });
}

pub(super) fn settle(runner: &mut TestingRunner) {
    let mut last = None;
    let mut quiet = 0;
    wait_until(runner, "the screen to settle", |runner| {
        let now = Some(snapshot(runner));
        if now == last {
            quiet += 1;
        } else {
            quiet = 0;
            last = now;
        }
        quiet >= 3
    });
}

fn snapshot(runner: &mut TestingRunner) -> (NodeId, Vec<String>) {
    let focus = runner.sync_and_update().focus;
    let nodes = runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        let text = Label::try_downcast(element).map(|label| label.text.to_string());
        let opacity = Rect::try_downcast(element)
            .and_then(|rect| rect.effect)
            .and_then(|effect| effect.opacity);
        Some(format!(
            "{:?} {:?} {:?} {:?} {:?} {:?}",
            area_of(&node),
            accessibility.builder.role(),
            accessibility.builder.label(),
            accessibility.builder.is_disabled(),
            text,
            opacity,
        ))
    });
    (focus, nodes)
}

pub(super) fn focused_role(runner: &mut TestingRunner) -> Option<AccessibilityRole> {
    let focus = runner.sync_and_update().focus;
    runner.find(|_, element| {
        let accessibility = element.accessibility();
        (accessibility.a11y_id == Some(focus)).then(|| accessibility.builder.role())
    })
}

pub(super) fn wait_for_the_text_focus(runner: &mut TestingRunner) {
    wait_until(runner, "the focus on the text", |runner| {
        focused_role(runner) == Some(AccessibilityRole::MultilineTextInput)
    });
}
