use sss_zine_core::{Model, ResizeHandle, TextSelectedEvent};

use super::images::model_with_sheet;
use super::text::{add_text, texts_of};

fn resize(model: &mut Model, handle: ResizeHandle, x: f32, y: f32) {
    model
        .selected_text_mut()
        .expect("a text object is selected")
        .handle(TextSelectedEvent::Resized { handle, x, y });
}

fn frames(model: &Model) -> Vec<(i32, i32, u32, u32)> {
    texts_of(model)
        .iter()
        .map(|text| (text.x(), text.y(), text.width(), text.height()))
        .collect()
}

// 選択されているテキストオブジェクトの右の辺のハンドルを動かすと、右の辺が、渡した点の横の位置に来る。左の辺と、上下の辺は動かない。最初の枠は、左上が(300, 350)で、幅400px、高さ100pxである。
#[test]
fn right_handle_moves_the_right_side_to_the_given_point() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    assert_eq!(frames(&model), [(300, 350, 400, 100)]);

    resize(&mut model, ResizeHandle::Right, 760., 0.);

    assert_eq!(frames(&model), [(300, 350, 460, 100)]);
}
