use freya::{
    engine::prelude::{FontCollection, FontMgr},
    prelude::*,
    winit::dpi::{PhysicalPosition, PhysicalSize},
};
use freya_core::integration::{NodesState, Runner, Tree};
use sss_zine::ime_cursor_area;

pub(super) const FOCUSED: AccessibilityId = AccessibilityId(7);
const NEIGHBOR: AccessibilityId = AccessibilityId(8);

pub(super) fn laid_out_tree(scale_factor: f64, app: fn() -> Element) -> Tree {
    let mut tree = Tree::default();
    let mutations = Runner::new(app).sync_and_update();
    tree.apply_mutations(mutations, scale_factor as f32);
    let (events_sender, _events_receiver) = futures_channel::mpsc::unbounded();
    tree.measure_layout(
        Size2D::new(1000., 800.),
        &mut FontCollection::new(),
        &FontMgr::default(),
        &events_sender,
        &mut NodesState::default(),
        scale_factor,
        &[],
    );
    tree
}

fn caret_beside_a_neighbor() -> Element {
    rect()
        .child(
            rect()
                .width(Size::px(300.))
                .height(Size::px(200.))
                .a11y_id(NEIGHBOR),
        )
        .child(
            rect()
                .position(Position::new_absolute().left(400.).top(320.))
                .width(Size::px(2.))
                .height(Size::px(24.))
                .a11y_id(FOCUSED),
        )
        .into_element()
}

fn field_with_a_margin() -> Element {
    rect()
        .child(
            rect()
                .margin(8.)
                .width(Size::px(100.))
                .height(Size::px(40.))
                .a11y_id(FOCUSED),
        )
        .into_element()
}

// 画面の倍率が175%のとき、IMEに伝える四角は、フォーカスのある要素の位置と大きさに、倍率を1回だけ掛けた物理ピクセルになる。
#[test]
fn ime_area_is_the_focused_element_scaled_once_on_a_scaled_display() {
    let tree = laid_out_tree(1.75, caret_beside_a_neighbor);

    assert_eq!(
        ime_cursor_area(&tree, FOCUSED),
        Some((
            PhysicalPosition::new(700., 560.),
            PhysicalSize::new(3.5, 42.)
        ))
    );
}

// 画面の倍率が100%のとき、IMEに伝える四角は、フォーカスのある要素の位置と大きさのままである。
#[test]
fn ime_area_is_the_focused_element_as_it_is_at_100_percent() {
    let tree = laid_out_tree(1., caret_beside_a_neighbor);

    assert_eq!(
        ime_cursor_area(&tree, FOCUSED),
        Some((
            PhysicalPosition::new(400., 320.),
            PhysicalSize::new(2., 24.)
        ))
    );
}

// IMEに伝える四角は、フォーカスのある要素の外側の余白を含まない。
#[test]
fn ime_area_leaves_out_the_margin_of_the_focused_element() {
    let tree = laid_out_tree(1., field_with_a_margin);

    let area = ime_cursor_area(&tree, FOCUSED);

    assert_eq!(
        area.map(|(position, _)| position),
        Some(PhysicalPosition::new(8., 8.))
    );
}

// フォーカスのある要素が画面の木にないとき、IMEに伝える四角はない。
#[test]
fn there_is_no_ime_area_without_the_focused_element() {
    let tree = laid_out_tree(1.75, field_with_a_margin);

    assert_eq!(ime_cursor_area(&tree, NEIGHBOR), None);
}
