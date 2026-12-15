use drawing_function_api::{SvgProblem, SvgSize, check_svg, check_svg_limits, limits};

fn svg_size(source: &str) -> Result<SvgSize, SvgProblem> {
    check_svg(source).map(|checked| checked.size)
}

fn svg(root_attributes: &str, body: &str) -> String {
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" {root_attributes}>{body}</svg>"#)
}

fn nested(depth: usize) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1">{}<rect/>{}</svg>"#,
        "<g>".repeat(depth - 2),
        "</g>".repeat(depth - 2)
    )
}

// ルートの要素の幅と高さが読める。
#[test]
fn reads_the_width_and_the_height_of_the_root() {
    let source = svg(
        r#"width="200" height="120.5" viewBox="0 0 200 120.5""#,
        r#"<rect width="9" height="9"/>"#,
    );

    assert_eq!(
        svg_size(&source),
        Ok(SvgSize {
            width: 200.0,
            height: 120.5
        })
    );
}

// XML宣言とコメントがルートの前にあっても、幅と高さが読める。
#[test]
fn reads_the_size_after_a_declaration_and_a_comment() {
    let source = format!(
        "<?xml version=\"1.0\"?>\n<!-- star -->\n{}",
        svg(r#"width="2" height="3""#, "")
    );

    assert_eq!(
        svg_size(&source),
        Ok(SvgSize {
            width: 2.0,
            height: 3.0
        })
    );
}

// 中身のないルートの要素でも、幅と高さが読める。
#[test]
fn reads_the_size_of_an_empty_root() {
    assert_eq!(
        svg_size(r#"<svg width="2" height="3"/>"#),
        Ok(SvgSize {
            width: 2.0,
            height: 3.0
        })
    );
}

// 幅か高さのないSVGは読めない。
#[test]
fn rejects_a_root_without_a_width_or_a_height() {
    assert_eq!(
        svg_size(&svg(r#"height="3""#, "")),
        Err(SvgProblem::Unreadable)
    );
    assert_eq!(
        svg_size(&svg(r#"width="2""#, "")),
        Err(SvgProblem::Unreadable)
    );
}

// 幅や高さが、単位のない、0より大きい10進数でないSVGは読めない。ピリオドで始まる数と、1より小さい数は読める。
#[test]
fn rejects_a_size_that_is_not_a_positive_plain_number() {
    for bad in [
        "0", "-2", "2px", "50%", "1e3", "", " 2", "2.", ".", "1.2.3", "inf", "NaN", "+2",
    ] {
        let source = svg(&format!(r#"width="{bad}" height="3""#), "");
        assert_eq!(svg_size(&source), Err(SvgProblem::Unreadable), "{bad:?}");
    }
    assert_eq!(
        svg_size(&svg(r#"width=".5" height="0.25""#, "")),
        Ok(SvgSize {
            width: 0.5,
            height: 0.25
        })
    );
}

// ルートの要素がsvgでないものは読めない。
#[test]
fn rejects_a_root_that_is_not_svg() {
    assert_eq!(
        svg_size(r#"<html width="2" height="3"></html>"#),
        Err(SvgProblem::Unreadable)
    );
}

// XMLとして壊れているもの、要素のないものは読めない。
#[test]
fn rejects_a_broken_document() {
    for bad in [
        "",
        "star",
        r#"<svg width="2" height="3"><rect"#,
        r#"<svg width="2" height=3></svg>"#,
    ] {
        assert_eq!(svg_size(bad), Err(SvgProblem::Unreadable), "{bad:?}");
    }
}

// 長さの上限を超えるSVGは通らない。上限ちょうどは通る。
#[test]
fn rejects_an_svg_longer_than_the_limit() {
    let empty = svg(r#"width="2" height="3""#, "");
    let fits = svg(
        r#"width="2" height="3""#,
        &" ".repeat(limits::SVG_BYTES - empty.len()),
    );
    let long = svg(
        r#"width="2" height="3""#,
        &" ".repeat(limits::SVG_BYTES - empty.len() + 1),
    );

    assert_eq!(fits.len(), limits::SVG_BYTES);
    assert_eq!(
        svg_size(&fits),
        Ok(SvgSize {
            width: 2.0,
            height: 3.0
        })
    );
    assert_eq!(svg_size(&long), Err(SvgProblem::TooLong));
}

// 入れ子の深さの上限を超えるSVGは通らない。上限ちょうどは通る。ルートの要素を1と数える。
#[test]
fn rejects_an_svg_deeper_than_the_limit() {
    assert_eq!(
        svg_size(&nested(limits::SVG_DEPTH)),
        Ok(SvgSize {
            width: 1.0,
            height: 1.0
        })
    );
    assert_eq!(
        svg_size(&nested(limits::SVG_DEPTH + 1)),
        Err(SvgProblem::TooDeep)
    );
}

// 並んだ要素は、深さを増やさない。
#[test]
fn siblings_do_not_add_to_the_depth() {
    let body = "<g><rect/></g>".repeat(limits::SVG_DEPTH * 2);

    assert_eq!(
        svg_size(&svg(r#"width="2" height="3""#, &body)),
        Ok(SvgSize {
            width: 2.0,
            height: 3.0
        })
    );
}

// 開いたまま終わる要素のあるSVGは読めない。
#[test]
fn rejects_an_element_that_is_never_closed() {
    for bad in [
        r#"<svg width="2" height="3">"#,
        r#"<svg width="2" height="3"><g>"#,
        r#"<svg width="2" height="3"><g></g>"#,
    ] {
        assert_eq!(svg_size(bad), Err(SvgProblem::Unreadable), "{bad:?}");
    }
}

// 中身のある要素が上限を超える深さにあるSVGも通らない。上限ちょうどは通る。
#[test]
fn rejects_an_element_with_content_deeper_than_the_limit() {
    let nested = |depth: usize| {
        format!(
            r#"<svg width="1" height="1">{}{}</svg>"#,
            "<g>".repeat(depth - 1),
            "</g>".repeat(depth - 1)
        )
    };

    assert_eq!(
        svg_size(&nested(limits::SVG_DEPTH)),
        Ok(SvgSize {
            width: 1.0,
            height: 1.0
        })
    );
    assert_eq!(
        svg_size(&nested(limits::SVG_DEPTH + 1)),
        Err(SvgProblem::TooDeep)
    );
}

// 上限だけの確かめでは、長さの上限を超えるSVGは通らない。上限ちょうどは通る。
#[test]
fn limit_check_rejects_an_svg_longer_than_the_limit() {
    let empty = svg(r#"width="2" height="3""#, "");
    let fits = svg(
        r#"width="2" height="3""#,
        &" ".repeat(limits::SVG_BYTES - empty.len()),
    );
    let long = svg(
        r#"width="2" height="3""#,
        &" ".repeat(limits::SVG_BYTES - empty.len() + 1),
    );

    assert_eq!(check_svg_limits(&fits), Ok(1));
    assert_eq!(check_svg_limits(&long), Err(SvgProblem::TooLong));
}

// 上限だけの確かめでは、深さの上限を超えるSVGは通らない。ルートに幅と高さがなくても、深さで決める。上限ちょうどは通る。
#[test]
fn limit_check_rejects_an_svg_deeper_than_the_limit() {
    let nested = |depth: usize| {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg">{}<rect/>{}</svg>"#,
            "<g>".repeat(depth - 2),
            "</g>".repeat(depth - 2)
        )
    };

    assert_eq!(check_svg_limits(&nested(limits::SVG_DEPTH)), Ok(100));
    assert_eq!(
        check_svg_limits(&nested(limits::SVG_DEPTH + 1)),
        Err(SvgProblem::TooDeep)
    );
}

// 上限だけの確かめでは、XMLとして壊れているSVGと、要素のないものは通る。
#[test]
fn limit_check_lets_a_broken_document_pass() {
    for broken in ["", "not xml", r#"<svg width="2" height="3"><g></svg>"#] {
        assert!(check_svg_limits(broken).is_ok(), "{broken:?}");
    }
}
