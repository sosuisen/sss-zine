use drawing_function_api::limits;
use sss_zine_document::{DrawingObject, Frame, Hundredths, ObjectId};

fn frame() -> Frame {
    Frame {
        x: Hundredths::from_pixels(1),
        y: Hundredths::from_pixels(2),
        width: Hundredths::from_pixels(20),
        height: Hundredths::from_pixels(10),
    }
}

fn small_svg() -> String {
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"><rect width="20" height="10"/></svg>"#.to_owned()
}

fn long_svg() -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10">{}</svg>"#,
        " ".repeat(limits::SVG_BYTES)
    )
}

fn drawing_with(svg: String) -> DrawingObject {
    DrawingObject::new(
        ObjectId::new(1),
        "shapes/star.wasm".to_owned(),
        1,
        Vec::new(),
        svg,
        frame(),
    )
}

// 長さの上限を超えるSVGで作った描画オブジェクトは、絵を持たない。上限の中のSVGなら、そのSVGを持つ。
#[test]
fn drawing_made_with_a_too_long_svg_has_no_picture() {
    assert!(drawing_with(long_svg()).svg().is_none());
    assert_eq!(drawing_with(small_svg()).svg(), Some(small_svg().as_str()));
}

// 描いた結果に長さの上限を超えるSVGを入れると、描画オブジェクトは絵を持たなくなる。上限の中のSVGを入れ直すと、また絵を持つ。
#[test]
fn drawn_svg_over_the_limit_leaves_the_drawing_without_a_picture() {
    let mut drawing = drawing_with(small_svg());

    drawing.set_drawn(Vec::new(), long_svg());
    assert!(drawing.svg().is_none());

    drawing.set_drawn(Vec::new(), small_svg());
    assert_eq!(drawing.svg(), Some(small_svg().as_str()));
}
