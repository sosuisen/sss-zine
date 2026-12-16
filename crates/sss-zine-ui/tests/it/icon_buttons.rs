use std::{collections::HashMap, collections::HashSet};

use accesskit::{NodeId, TreeUpdate};
use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::accessibility::duplicate_children;
use super::deselecting::button;
use super::format_dialog::close_dialog;
use super::saving::{FakeDialog, press_save, show};
use super::sheet_view::{
    Area, area_of, assert_near, cancelled_dialogs, label_area, start_new_sheet,
};
use super::text::{add_sample_text, press_add_text};
use super::waiting::{shown_label_area, wait_until};

const ADD_TEXT: &str = "テキストを追加";

const TOOLBAR_NAMES: [&str; 4] = ["新規作成", "開く", "保存", "書き出す"];
const PANEL_NAMES: [&str; 5] = [ADD_TEXT, "オプション", "複製", "選択解除", "設定"];
const DELETE: &str = "削除";
const SAVE: &str = "保存";
const CREATE: &str = "作成";
const OUTSIDE: (f64, f64) = (700., 5.);

fn icon_area(runner: &TestingRunner, name: &str) -> Option<Area> {
    runner.find(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::SvgRoot
            && accessibility.builder.label() == Some(name))
        .then(|| area_of(&node))
    })
}

fn text_label_area(runner: &TestingRunner, name: &str) -> Option<Area> {
    runner.find(|node, element| {
        Label::try_downcast(element)
            .filter(|label| label.text == name)
            .map(|_| area_of(&node))
    })
}

fn show_with_text(dir: &TempDir) -> TestingRunner {
    let mut runner = show(dir, &FakeDialog::default());
    add_sample_text(&mut runner);
    runner
}

fn collect_click(runner: &mut TestingRunner, at: (f32, f32)) -> Vec<TreeUpdate> {
    let cursor = (f64::from(at.0), f64::from(at.1));
    let mut updates = Vec::new();
    for name in [MouseEventName::MouseDown, MouseEventName::MouseUp] {
        runner.send_event(PlatformEvent::Mouse {
            name,
            cursor: cursor.into(),
            button: Some(MouseButton::Left),
        });
        updates.push(runner.sync_and_update());
    }
    for _ in 0..10 {
        runner.handle_events_immediately();
        updates.push(runner.sync_and_update());
    }
    updates
}

fn button_names(updates: &[TreeUpdate]) -> HashSet<String> {
    let mut latest = HashMap::new();
    for update in updates {
        for (id, node) in &update.nodes {
            latest.insert(*id, node);
        }
    }
    latest
        .values()
        .filter(|node| node.role() == AccessibilityRole::Button)
        .filter_map(|node| node.label().map(str::to_owned))
        .collect()
}

fn updates_of_making_the_sheet(dir: &TempDir) -> Vec<TreeUpdate> {
    let mut runner = start_new_sheet(dir.path(), (1024., 768.), 1., cancelled_dialogs());
    let create = label_area(&runner, |text| text == CREATE).expect("missing the create button");
    collect_click(&mut runner, create.center())
}

fn hover_updates(runner: &mut TestingRunner, over: Area, name: &str) -> Vec<TreeUpdate> {
    let mut updates = Vec::new();
    for (point, shown) in [
        (over.center(), true),
        ((OUTSIDE.0 as f32, OUTSIDE.1 as f32), false),
    ] {
        runner.send_event(PlatformEvent::Mouse {
            name: MouseEventName::MouseMove,
            cursor: (f64::from(point.0), f64::from(point.1)).into(),
            button: None,
        });
        updates.push(runner.sync_and_update());
        wait_until(runner, &format!("{name} shown: {shown}"), |runner| {
            updates.push(runner.sync_and_update());
            if shown {
                shown_label_area(runner, name).is_some()
            } else {
                text_label_area(runner, name).is_none()
            }
        });
    }
    updates
}

fn hover_until_shown(runner: &mut TestingRunner, at: (f64, f64), name: &str) {
    runner.move_cursor(at);
    wait_until(runner, &format!("shown: {name}"), |runner| {
        shown_label_area(runner, name).is_some()
    });
}

fn leave_until_hidden(runner: &mut TestingRunner, name: &str) {
    runner.move_cursor(OUTSIDE);
    wait_until(runner, &format!("hidden: {name}"), |runner| {
        text_label_area(runner, name).is_none()
    });
}

fn darkest(runner: &mut TestingRunner, name: &str, is_enabled: bool) -> u32 {
    wait_until(runner, &format!("{name} enabled: {is_enabled}"), |runner| {
        is_button_enabled(runner, name) == is_enabled
    });
    let area = icon_area(runner, name).unwrap_or_else(|| panic!("missing the icon: {name}"));
    let picture = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();
    let mut darkest = 255;
    for y in area.top as u32..area.bottom() as u32 {
        for x in area.left as u32..area.right() as u32 {
            let [red, green, blue] = picture.get_pixel(x, y).0;
            darkest = darkest.min((u32::from(red) + u32::from(green) + u32::from(blue)) / 3);
        }
    }
    darkest
}

fn is_button_enabled(runner: &TestingRunner, name: &str) -> bool {
    let icon = icon_area(runner, name).unwrap_or_else(|| panic!("missing the icon: {name}"));
    runner
        .find(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::Button
                && area_of(&node).contains(icon.center()))
            .then(|| !accessibility.builder.is_disabled())
        })
        .unwrap_or_else(|| panic!("missing the button: {name}"))
}

fn delete_icon_area(runner: &TestingRunner) -> Area {
    runner
        .find(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::Button
                && accessibility.builder.label() == Some(DELETE))
            .then(|| area_of(&node))
        })
        .expect("missing the delete button")
}

// ツールバーのボタンは、アイコンを表示し、名前の文字は表示しない。
#[test]
fn toolbar_buttons_show_icons_and_no_text_labels() {
    let dir = TempDir::new().unwrap();
    let runner = show(&dir, &FakeDialog::default());

    for name in TOOLBAR_NAMES {
        assert!(icon_area(&runner, name).is_some(), "no icon: {name}");
        assert!(text_label_area(&runner, name).is_none(), "text: {name}");
    }
}

// オブジェクトパネルの上のボタンと台紙の設定のボタンは、アイコンを表示し、名前の文字は表示しない。
#[test]
fn object_panel_buttons_show_icons_and_no_text_labels() {
    let dir = TempDir::new().unwrap();
    let runner = show(&dir, &FakeDialog::default());

    for name in PANEL_NAMES {
        assert!(icon_area(&runner, name).is_some(), "no icon: {name}");
        assert!(text_label_area(&runner, name).is_none(), "text: {name}");
    }
}

// パネルの項目の削除のボタンは、アイコンを表示し、「削除」の文字は表示しない。
#[test]
fn delete_button_of_an_item_shows_an_icon_and_no_text_label() {
    let dir = TempDir::new().unwrap();
    let runner = show_with_text(&dir);

    let button = delete_icon_area(&runner);
    let icon = runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::SvgRoot).then(|| area_of(&node))
    });
    assert!(icon.iter().any(|icon| {
        icon.left >= button.left
            && icon.right() <= button.right()
            && icon.top >= button.top
            && icon.bottom() <= button.bottom()
    }));
    assert!(text_label_area(&runner, DELETE).is_none());
}

// ツールバーのボタン、パネルの上のボタン、台紙の設定のボタンは、どれも同じ大きさの正方形である。
#[test]
fn icon_buttons_are_squares_of_one_size() {
    let dir = TempDir::new().unwrap();

    let runner = show_with_text(&dir);

    let first = button(&runner, TOOLBAR_NAMES[0]).area;
    assert_near(first.width, first.height);
    for name in TOOLBAR_NAMES.into_iter().chain(PANEL_NAMES) {
        let area = button(&runner, name).area;
        assert_near(area.width, first.width);
        assert_near(area.height, first.height);
    }
}

// ツールバーのボタンと、パネルの上のボタンと、台紙の設定のボタンは、アクセシビリティの木の中に、ボタンのノードとして、名前つきで残る。
#[test]
fn toolbar_and_panel_buttons_keep_their_names_on_the_button_nodes() {
    let dir = TempDir::new().unwrap();

    let names = button_names(&updates_of_making_the_sheet(&dir));

    for name in TOOLBAR_NAMES.into_iter().chain(PANEL_NAMES) {
        assert!(
            names.contains(name),
            "no button node named {name}: {names:?}"
        );
    }
}

// パネルの項目の削除のボタンは、アクセシビリティの木の中に、「削除」という名前のボタンのノードとして残る。
#[test]
fn delete_button_keeps_its_name_on_the_button_node() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    let add = icon_area(&runner, ADD_TEXT).expect("missing the add icon");

    let names = button_names(&collect_click(&mut runner, add.center()));

    assert!(names.contains(DELETE), "{names:?}");
}

// ツールバーのボタンにマウスを乗せると、ボタンの名前が出て、離すと消える。
#[test]
fn hovering_a_toolbar_button_shows_its_name_and_leaving_hides_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());

    for name in TOOLBAR_NAMES {
        let icon = icon_area(&runner, name).unwrap_or_else(|| panic!("no icon: {name}"));
        hover_until_shown(
            &mut runner,
            (f64::from(icon.center().0), f64::from(icon.center().1)),
            name,
        );
        assert!(
            text_label_area(&runner, name).is_some(),
            "not shown: {name}"
        );

        leave_until_hidden(&mut runner, name);
        assert!(
            text_label_area(&runner, name).is_none(),
            "not hidden: {name}"
        );
    }
}

// パネルのボタンにマウスを乗せると、ボタンの名前が出て、離すと消える。
#[test]
fn hovering_a_panel_button_shows_its_name_and_leaving_hides_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());

    for name in PANEL_NAMES {
        let area = icon_area(&runner, name).unwrap_or_else(|| panic!("no icon: {name}"));
        hover_until_shown(
            &mut runner,
            (f64::from(area.center().0), f64::from(area.center().1)),
            name,
        );
        assert!(
            text_label_area(&runner, name).is_some(),
            "not shown: {name}"
        );

        leave_until_hidden(&mut runner, name);
        assert!(
            text_label_area(&runner, name).is_none(),
            "not hidden: {name}"
        );
    }
}

// 項目の削除のボタンにマウスを乗せると、ボタンの名前が出て、離すと消える。
#[test]
fn hovering_a_delete_button_shows_its_name_and_leaving_hides_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir);
    let button = delete_icon_area(&runner);

    hover_until_shown(
        &mut runner,
        (f64::from(button.center().0), f64::from(button.center().1)),
        DELETE,
    );
    assert!(text_label_area(&runner, DELETE).is_some());

    leave_until_hidden(&mut runner, DELETE);
    assert!(text_label_area(&runner, DELETE).is_none());
}

// ボタンにマウスを乗せて離しても、1回の更新に同じ子が2回出ない。名前が出るときと消えるときのアニメーションの間の更新も、確かめる。
#[test]
fn hovering_buttons_in_and_out_lists_no_child_twice() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir);
    runner.animation_clock().enable();

    for name in TOOLBAR_NAMES.into_iter().chain(PANEL_NAMES) {
        let icon = icon_area(&runner, name).unwrap_or_else(|| panic!("no icon: {name}"));
        for update in &hover_updates(&mut runner, icon, name) {
            assert_eq!(duplicate_children(update), Vec::<NodeId>::new(), "{name}");
        }
    }
    let delete = delete_icon_area(&runner);
    for update in &hover_updates(&mut runner, delete, DELETE) {
        assert_eq!(duplicate_children(update), Vec::<NodeId>::new());
    }
}

// 押せない「保存」のアイコンは、押せるときより薄く描かれる。押せるときは、ボタンの文字と同じ濃い色である。
#[test]
fn disabled_save_icon_is_lighter_than_the_enabled_one() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("sample.zine"));
    let mut runner = show(&dir, &dialog);
    let enabled = darkest(&mut runner, SAVE, true);

    press_save(&mut runner);
    let disabled = darkest(&mut runner, SAVE, false);

    assert!(enabled < 60, "{enabled}");
    assert!(disabled > enabled + 60, "{disabled} {enabled}");
}

// 何も選択していないときの「選択解除」のアイコンは、選択しているときより薄く描かれる。
#[test]
fn disabled_deselect_icon_is_lighter_than_the_enabled_one() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    let disabled = darkest(&mut runner, "選択解除", false);

    press_add_text(&mut runner);
    let enabled = darkest(&mut runner, "選択解除", true);

    assert!(enabled < 60, "{enabled}");
    assert!(disabled > enabled + 60, "{disabled} {enabled}");
}

// ダイアログが出ている間の「オプション」のアイコンは、「×」で閉じたあとより薄く描かれる。
#[test]
fn disabled_options_icon_is_lighter_than_the_enabled_one() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir);
    let disabled = darkest(&mut runner, "オプション", false);

    close_dialog(&mut runner);
    let enabled = darkest(&mut runner, "オプション", true);

    assert!(enabled < 60, "{enabled}");
    assert!(disabled > enabled + 60, "{disabled} {enabled}");
}

// 何も選択していない間も、テキストオブジェクトを選択している間も、「テキストを追加」にマウスを乗せるたびに、名前が出る。何も選択していない間は、離すと名前が消える。
#[test]
fn hovering_the_add_text_button_shows_its_name_with_or_without_a_selected_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    let add = icon_area(&runner, ADD_TEXT).expect("missing the add icon");
    let over = (f64::from(add.center().0), f64::from(add.center().1));

    for round in 0..3 {
        hover_until_shown(&mut runner, over, ADD_TEXT);
        assert!(
            text_label_area(&runner, ADD_TEXT).is_some(),
            "none: {round}"
        );
        leave_until_hidden(&mut runner, ADD_TEXT);
        assert!(
            text_label_area(&runner, ADD_TEXT).is_none(),
            "none out: {round}"
        );
    }

    press_add_text(&mut runner);
    for round in 0..3 {
        leave_until_hidden(&mut runner, ADD_TEXT);
        hover_until_shown(&mut runner, over, ADD_TEXT);
        assert!(
            text_label_area(&runner, ADD_TEXT).is_some(),
            "text: {round}"
        );
    }
}

// ツールバーとオブジェクトパネルの、どのアイコンのボタンにマウスを乗せても、名前の全体が、ウィンドウの中に出る。ウィンドウの端のボタンも同じである。
#[test]
fn name_of_every_icon_button_is_shown_inside_the_window() {
    const WINDOW: (f32, f32) = (1024., 768.);
    const FIT: &str = "ウィンドウに合わせる";
    const PADDING: (f32, f32) = (10., 4.);
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());
    let mut outside = Vec::new();

    for name in TOOLBAR_NAMES
        .into_iter()
        .chain(PANEL_NAMES)
        .chain(["図形を追加", FIT])
    {
        let (_, label) = shown_name(&mut runner, name);
        // The box around the name is wider than the name by its padding.
        let is_inside = label.left - PADDING.0 >= 0.
            && label.top - PADDING.1 >= 0.
            && label.right() + PADDING.0 <= WINDOW.0
            && label.bottom() + PADDING.1 <= WINDOW.1;
        if !is_inside {
            outside.push((name, label));
        }
        hover(&mut runner, OUTSIDE);
    }

    assert!(outside.is_empty(), "{outside:?}");
}

fn shown_name(runner: &mut TestingRunner, name: &str) -> (Area, Area) {
    let icon = icon_area(runner, name).unwrap_or_else(|| panic!("no icon: {name}"));
    hover(
        runner,
        (f64::from(icon.center().0), f64::from(icon.center().1)),
    );
    // Freya places the name in two steps: it measures the name first and moves it after that.
    // So the place is read only after it stayed the same for half a second.
    let mut label = None;
    let mut same = 0;
    for _ in 0..100 {
        runner.poll(Duration::from_millis(15), Duration::from_millis(100));
        let now = text_label_area(runner, name);
        same = if now.is_some() && now == label {
            same + 1
        } else {
            0
        };
        label = now;
        if same == 5 {
            break;
        }
    }
    (icon, label.unwrap_or_else(|| panic!("not shown: {name}")))
}

// ウィンドウの端から離れたボタンでは、名前は、ボタンの下に、真ん中をそろえて出る。
#[test]
fn name_of_a_button_away_from_the_edges_is_centred_under_the_button() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());

    let (icon, label) = shown_name(&mut runner, SAVE);

    assert_near(label.center().0, icon.center().0);
    assert!(label.top > icon.bottom(), "{label:?} {icon:?}");
}

// ウィンドウの左の端の「新規作成」では、名前は、ボタンの右に、縦の真ん中をそろえて出る。
#[test]
fn name_of_the_button_at_the_left_edge_is_shown_right_of_the_button() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());

    let (icon, label) = shown_name(&mut runner, "新規作成");

    assert!(label.left > icon.right(), "{label:?} {icon:?}");
    assert_near(label.center().1, icon.center().1);
}

// ウィンドウの右の端の「選択解除」と「ウィンドウに合わせる」では、名前は、ボタンの左に、縦の真ん中をそろえて出る。
#[test]
fn names_of_the_buttons_at_the_right_edge_are_shown_left_of_the_buttons() {
    let dir = TempDir::new().unwrap();
    let mut runner = show(&dir, &FakeDialog::default());

    for name in ["選択解除", "ウィンドウに合わせる"] {
        let (icon, label) = shown_name(&mut runner, name);

        assert!(label.right() < icon.left, "{name} {label:?} {icon:?}");
        assert_near(label.center().1, icon.center().1);
        hover(&mut runner, OUTSIDE);
    }
}
