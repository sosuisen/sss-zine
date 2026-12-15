use drawing_function_api::{CheckedSvg, SvgProblem, SvgSize, check_svg, check_svg_limits, limits};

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

fn chain_of_references(references: usize) -> String {
    let groups: String = (1..=references)
        .map(|level| {
            let inner = if level == references {
                "<rect/>".to_string()
            } else {
                format!(r##"<use xlink:href="#g{}"/>"##, level + 1)
            };
            format!(r#"<g id="g{level}">{inner}</g>"#)
        })
        .collect();
    svg(&format!(
        r##"<defs>{groups}</defs><use xlink:href="#g1"/>"##
    ))
}

// 参照をたどる深さが100のSVGは通り、101のSVGは、上限を超えたものとして断られる。
#[test]
fn an_svg_that_follows_references_deeper_than_100_is_too_much_to_draw() {
    assert!(check_svg_limits(&chain_of_references(100)).is_ok());
    assert_eq!(
        check_svg_limits(&chain_of_references(101)),
        Err(SvgProblem::TooMuchToDraw)
    );
}

// 長い参照の鎖も、スタックをあふれさせずに数え、断る。
#[test]
fn a_long_chain_of_references_is_refused_without_overflowing_the_stack() {
    assert_eq!(
        check_svg_limits(&chain_of_references(20_000)),
        Err(SvgProblem::TooMuchToDraw)
    );
}

// `style`の属性の中の参照も数える。`fill`と`stroke`の宣言の参照は、塗りの参照である。
#[test]
fn references_in_a_style_attribute_count_and_fill_and_stroke_there_are_paint_references() {
    let source = svg(concat!(
        r#"<defs><clipPath id="c"><rect/></clipPath><pattern id="p"><rect/></pattern></defs>"#,
        r##"<rect style="clip-path: url(#c)"/>"##,
        r##"<g style="opacity:0.5; stroke:url('#p')"><rect/></g>"##,
    ));

    let clipped = 1 + 2 * 40;
    let painted = 2 + 2 * 2;
    assert_eq!(check_svg_limits(&source), Ok(1 + clipped + painted));
}

// `fill`と`stroke`の両方が参照を持つときは、それぞれの積を足す。
#[test]
fn a_fill_and_a_stroke_reference_each_add_their_product() {
    let source = svg(concat!(
        r#"<defs><pattern id="p"><rect/></pattern><linearGradient id="l"><stop/><stop/></linearGradient></defs>"#,
        r##"<rect fill="url(#p)" stroke="url(#l)"/>"##,
    ));

    assert_eq!(check_svg_limits(&source), Ok(1 + 1 + 2 + 3));
}

// 同じ`id`の要素が2つあるときは、後に書かれたほうを参照する先とする。
#[test]
fn of_two_elements_with_the_same_id_the_later_one_is_the_target() {
    let source = svg(concat!(
        r##"<use xlink:href="#a"/>"##,
        r#"<defs><g id="a"><rect/></g><g id="a"><rect/><rect/><rect/></g></defs>"#,
    ));

    assert_eq!(check_svg_limits(&source), Ok(1 + 1 + 4));
}

// SVGの中にない`id`への参照と、`#`のない値は、何も足さない。色の`#`も、その`id`がなければ何も足さない。
#[test]
fn a_reference_to_an_id_that_is_not_in_the_svg_adds_nothing() {
    let source = svg(concat!(
        r##"<use xlink:href="#missing"/>"##,
        r#"<image href="data:image/png;base64,AAAA"/>"#,
        r##"<rect fill="#ff0000" stroke="url(#none)"/>"##,
    ));

    assert_eq!(check_svg_limits(&source), Ok(4));
}

// 外のファイルへの参照も、`#`のあとの`id`がSVGの中にあれば、その要素への参照として数える。
#[test]
fn a_reference_to_another_file_counts_the_id_after_its_hash() {
    let source = svg(concat!(
        r#"<defs><g id="a"><rect/></g></defs>"#,
        r##"<use xlink:href="other.svg#a"/>"##,
    ));

    assert_eq!(check_svg_limits(&source), Ok(1 + 1 + 2));
}

// 1つの要素が同じ先への参照を2つ持つときは、2つと数える。
#[test]
fn two_references_to_the_same_target_count_twice() {
    let source = svg(concat!(
        r#"<defs><g id="a"><rect/></g></defs>"#,
        r##"<rect clip-path="url(#a)" mask="url(#a)"/>"##,
    ));

    assert_eq!(check_svg_limits(&source), Ok(1 + 1 + 2 + 2));
}

// `<pattern>`がほかの`<pattern>`を`xlink:href`で継ぐと、先の量を足す。`<clipPath>`自身に付いた`clip-path`も、同じに数える。
#[test]
fn references_between_defining_elements_count_by_the_same_rules() {
    let source = svg(concat!(
        r#"<defs>"#,
        r#"<pattern id="base"><rect/><rect/></pattern>"#,
        r##"<pattern id="p" xlink:href="#base"/>"##,
        r#"<clipPath id="inner"><rect/></clipPath>"#,
        r##"<clipPath id="outer" clip-path="url(#inner)"><rect/></clipPath>"##,
        r#"</defs>"#,
        r##"<rect fill="url(#p)"/>"##,
        r##"<rect clip-path="url(#outer)"/>"##,
    ));

    let pattern = 1 + 3;
    let outer = 1 + 1 + 2 * 40;
    assert_eq!(
        check_svg_limits(&source),
        Ok(1 + (1 + pattern) + (1 + outer * 40))
    );
}

fn nested_uses(levels: usize, uses: usize) -> String {
    let groups: String = (1..=levels)
        .map(|level| {
            let inner = format!(r##"<use xlink:href="#g{}"/>"##, level - 1).repeat(uses);
            format!(r#"<g id="g{level}">{inner}</g>"#)
        })
        .collect();
    svg(&format!(
        r##"<defs><rect id="g0"/>{groups}</defs><use xlink:href="#g{levels}"/>"##
    ))
}

fn blurred(rects: usize) -> String {
    svg(&format!(
        r##"<defs><filter id="f"><feGaussianBlur stdDeviation="4"/></filter></defs>{}"##,
        r##"<rect filter="url(#f)"/>"##.repeat(rects)
    ))
}

// ADR 014の、描くのに時間のかかるSVGの形は、どれも、上限を超えたものとして断られる。
#[test]
fn the_heavy_shapes_of_adr_014_are_too_much_to_draw() {
    let rects = |count: usize| "<rect/>".repeat(count);
    let heavy = [
        nested_uses(7, 10),
        svg(&format!(
            r##"<defs><clipPath id="c">{}</clipPath></defs>{}"##,
            rects(100),
            r##"<rect clip-path="url(#c)"/>"##.repeat(100)
        )),
        blurred(100),
        svg(&format!(
            r##"<defs><pattern id="p">{}</pattern></defs><g fill="url(#p)">{}</g>"##,
            rects(1000),
            rects(1000)
        )),
        svg(&format!(
            r##"<defs><mask id="m">{}</mask></defs>{}"##,
            rects(1000),
            r##"<rect mask="url(#m)"/>"##.repeat(100)
        )),
    ];

    for (index, source) in heavy.iter().enumerate() {
        assert_eq!(
            check_svg_limits(source),
            Err(SvgProblem::TooMuchToDraw),
            "shape {index}"
        );
    }
}

// ぼかしのフィルターを使う長方形は、99個なら通り（描く量99298）、100個なら断られる（100301）。
#[test]
fn ninety_nine_blurred_rectangles_pass_and_a_hundred_are_too_much_to_draw() {
    assert_eq!(check_svg_limits(&blurred(99)), Ok(1 + 99 * 1003));
    assert_eq!(
        check_svg_limits(&blurred(100)),
        Err(SvgProblem::TooMuchToDraw)
    );
}

// 1段に10個の`<use>`を重ねると、描く量は段ごとに約10倍になる。
#[test]
fn each_level_of_ten_uses_multiplies_the_amount_by_about_ten() {
    assert_eq!(
        check_svg_limits(&nested_uses(1, 10)),
        Ok(1 + 1 + 1 + 10 * 2)
    );
    assert_eq!(
        check_svg_limits(&nested_uses(2, 10)),
        Ok(1 + 1 + (1 + 10 * (1 + 21)))
    );
}

// 大きさを読む確かめも、描く量を返し、描く量が上限を超えたSVGを断る。
#[test]
fn the_check_that_reads_the_size_returns_the_amount_and_refuses_too_much_to_draw() {
    assert_eq!(
        check_svg(&svg("<rect/><rect/>")),
        Ok(CheckedSvg {
            size: SvgSize {
                width: 10.0,
                height: 10.0
            },
            amount: 3
        })
    );
    assert_eq!(check_svg(&blurred(100)), Err(SvgProblem::TooMuchToDraw));
}

// 属性の値の文字参照（`&quot;`など）は、戻してから参照を読む。
#[test]
fn references_are_read_after_the_character_references_of_the_value_are_replaced() {
    let source = svg(concat!(
        r#"<defs><clipPath id="c"><rect/></clipPath></defs>"#,
        r##"<rect style="clip-path:url(&quot;#c&quot;)"/>"##,
    ));

    assert_eq!(check_svg_limits(&source), Ok(1 + 1 + 2 * 40));
}

// `id`に区切りの文字（`,`、空白、`#`）があっても、`)`か値の終わりまでの`id`への参照として数える。数え足りない方向に違えないためである。
#[test]
fn an_id_with_a_comma_a_space_or_a_hash_is_found_up_to_the_parenthesis_or_the_end_of_the_value() {
    for id in ["a,1", "a 1", "a#1"] {
        let source = svg(&format!(
            r##"<defs><clipPath id="{id}"><rect/></clipPath></defs><rect clip-path="url(#{id})"/><use href="#{id}"/>"##
        ));

        assert_eq!(
            check_svg_limits(&source),
            Ok(1 + (1 + 2 * 40) + (1 + 2 * 40)),
            "{id:?}"
        );
    }
}
