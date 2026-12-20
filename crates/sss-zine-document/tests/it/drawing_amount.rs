use sss_zine_document::{DrawingObject, Frame, ObjectId};

fn drawing(body: &str) -> DrawingObject {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20">{body}</svg>"#
    );
    DrawingObject::new(
        ObjectId::new(1),
        "sample/shape.wasm".to_owned(),
        1,
        Vec::new(),
        svg,
        Frame::whole(0, 0, 20, 20),
    )
}

// 描画オブジェクトは、SVGの描画量を返す。図形が多いSVGほど、描画量は大きい。
#[test]
fn drawing_object_tells_the_drawing_amount_of_its_svg() {
    let rect = r#"<rect width="10" height="10"/>"#;

    let one = drawing(rect).svg_amount().unwrap();
    let three = drawing(&rect.repeat(3)).svg_amount().unwrap();

    assert!(one >= 1, "{one}");
    assert!(three > one, "{three} {one}");
}

// 要素の入れ子が上限より深いSVGでは、描画量は返らない。
#[test]
fn svg_over_a_limit_has_no_drawing_amount() {
    let nested = format!("{}{}", "<g>".repeat(5000), "</g>".repeat(5000));

    assert_eq!(drawing(&nested).svg_amount(), None);
}
