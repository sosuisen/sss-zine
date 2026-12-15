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

// 定義をする要素である子の量は、0である。
#[test]
fn a_child_that_is_a_defining_element_has_no_amount() {
    let source = svg(concat!(
        "<defs><rect/><rect/></defs>",
        "<clipPath><rect/></clipPath>",
        "<mask><rect/></mask>",
        "<pattern><rect/></pattern>",
        "<filter><feGaussianBlur/></filter>",
        "<linearGradient><stop/></linearGradient>",
        "<radialGradient><stop/></radialGradient>",
        "<g><rect/></g>",
    ));

    assert_eq!(check_svg_limits(&source), Ok(3));
}
