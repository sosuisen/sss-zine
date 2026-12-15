use drawing_function_api::{SvgProblem, check_svg_limits, limits};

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

// `<use>`は、`xlink:href`でも`href`でも、参照する先の描く量を足す。
#[test]
fn a_use_adds_the_amount_of_what_it_refers_to_by_xlink_href_and_by_href() {
    let source = svg(concat!(
        r#"<defs><g id="a"><rect/><rect/></g></defs>"#,
        r##"<use xlink:href="#a"/>"##,
        r##"<use href="#a"/>"##,
    ));

    assert_eq!(check_svg_limits(&source), Ok(9));
}

// `clip-path`の参照は、先の`<clipPath>`の描く量に、クリップパスの重み（40）を掛けて足す。
#[test]
fn a_reference_to_a_clip_path_adds_its_amount_times_the_weight_of_a_clip_path() {
    let source = svg(concat!(
        r#"<defs><clipPath id="c"><rect/><rect/></clipPath></defs>"#,
        r##"<rect clip-path="url(#c)"/>"##,
    ));

    assert_eq!(check_svg_limits(&source), Ok(1 + 1 + 3 * 40));
}

// `mask`の参照は、先の`<mask>`の描く量に、マスクの重み（1000）を足して足す。
#[test]
fn a_reference_to_a_mask_adds_its_amount_plus_the_weight_of_a_mask() {
    let source = svg(concat!(
        r#"<defs><mask id="m"><rect/><rect/></mask></defs>"#,
        r##"<rect mask="url(#m)"/>"##,
    ));

    assert_eq!(check_svg_limits(&source), Ok(1 + 1 + 3 + 1000));
}

// `filter`の参照は、先の`<filter>`の描く量に、フィルターの重み（1000）を足して足す。
#[test]
fn a_reference_to_a_filter_adds_its_amount_plus_the_weight_of_a_filter() {
    let source = svg(concat!(
        r#"<defs><filter id="f"><feGaussianBlur stdDeviation="4"/></filter></defs>"#,
        r##"<rect filter="url(#f)"/>"##,
    ));

    assert_eq!(check_svg_limits(&source), Ok(1 + 1 + 2 + 1000));
}

// `fill`の参照は、先の描く量と、自分の土台の量の積を足す。子ごとに、先の中身が描かれるためである。
#[test]
fn a_fill_reference_adds_the_amount_of_its_target_times_the_base_amount() {
    let source = svg(concat!(
        r#"<defs><pattern id="p"><rect/><rect/></pattern></defs>"#,
        r##"<g fill="url(#p)"><rect/><rect/><rect/></g>"##,
    ));

    let base = 1 + 3;
    assert_eq!(check_svg_limits(&source), Ok(1 + base + 3 * base));
}

// 描く量が上限ちょうどのSVGは通り、1多いSVGは、描く量が上限を超えたものとして断られる。
#[test]
fn an_svg_at_the_limit_of_the_amount_passes_and_one_more_is_too_much_to_draw() {
    let at_the_limit = svg(&"<g/>".repeat(limits::SVG_DRAWING as usize - 1));
    let one_more = svg(&"<g/>".repeat(limits::SVG_DRAWING as usize));

    assert_eq!(check_svg_limits(&at_the_limit), Ok(limits::SVG_DRAWING));
    assert_eq!(check_svg_limits(&one_more), Err(SvgProblem::TooMuchToDraw));
}

// 足し算と掛け算は、上限+1で頭打ちになる。塗りの参照を重ねて、描く量がu32を超えるSVGも、上限を超えたものとして断られる。
#[test]
fn the_sums_and_the_products_stop_at_one_over_the_limit() {
    let rects = "<rect/>".repeat(1000);
    let patterns: String = (1..=5)
        .map(|level| {
            let fill = if level == 1 {
                String::new()
            } else {
                format!(r##" fill="url(#p{})""##, level - 1)
            };
            format!(r#"<pattern id="p{level}"{fill}>{rects}</pattern>"#)
        })
        .collect();
    let source = svg(&format!(
        r##"<defs>{patterns}</defs><rect fill="url(#p5)"/>"##
    ));

    assert_eq!(check_svg_limits(&source), Err(SvgProblem::TooMuchToDraw));
}

// 参照をたどって、数え終えていない要素に戻るSVG（循環）は、上限を超えたものとして断られる。
#[test]
fn an_svg_whose_references_go_round_is_too_much_to_draw() {
    let cycles = [
        r##"<use id="a" xlink:href="#a"/>"##,
        r##"<defs><g id="a"><use xlink:href="#b"/></g><g id="b"><use xlink:href="#a"/></g></defs><use xlink:href="#a"/>"##,
        r##"<g id="a"><rect clip-path="url(#a)"/></g>"##,
        r##"<defs><pattern id="p"><rect fill="url(#p)"/></pattern></defs><rect fill="url(#p)"/>"##,
    ];

    for cycle in cycles {
        assert_eq!(
            check_svg_limits(&svg(cycle)),
            Err(SvgProblem::TooMuchToDraw),
            "{cycle}"
        );
    }
}
