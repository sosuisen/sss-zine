use drawing_function_api::check_svg_limits;

fn svg(body: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="10" height="10">{body}</svg>"#
    )
}

// 参照のないSVGの描く量は、要素の数である。
#[test]
fn the_amount_of_an_svg_without_references_is_the_number_of_its_elements() {
    let source = svg(r#"<rect/><g><circle/><path d="M0 0"/></g>"#);

    assert_eq!(check_svg_limits(&source), Ok(5));
}
