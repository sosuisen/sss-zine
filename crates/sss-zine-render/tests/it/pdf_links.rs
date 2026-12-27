use sss_zine_document::{Frame, Object, TextObject, WritingMode};
use sss_zine_render::{RenderedPdf, Resources, render_sheet_pdf};

use super::support::{Edges, assert_edges, sheet_of, text_object};

const PAGE_HEIGHT: f32 = 210.;
const POINTS_PER_PIXEL: f32 = 0.5;
const FRAME: (i64, i64) = (10, 20);

fn text_in((width, height): (i64, i64), mode: WritingMode, text: &str) -> TextObject {
    let frame = Frame::whole(FRAME.0, FRAME.1, width, height);
    text_object(1, frame, 20, mode, text)
}

fn pdf_with(object: Object) -> RenderedPdf {
    render_sheet_pdf(&sheet_of(480, 420, vec![object]))
}

fn pdf_of(text: &str) -> RenderedPdf {
    pdf_with(Object::Text(text_in(
        (460, 200),
        WritingMode::HorizontalTb,
        text,
    )))
}

fn links_of(rendered: &RenderedPdf) -> Vec<(String, Edges)> {
    let pdf = String::from_utf8_lossy(rendered.pdf()).into_owned();
    pdf.split("/Subtype /Link")
        .skip(1)
        .map(|link| {
            let between = |start: &str, end: char| {
                let rest = link.split(start).nth(1).expect("the link has the key");
                rest.split(end).next().unwrap_or(rest).to_owned()
            };
            let edges: Vec<f32> = between("/Rect [", ']')
                .split_whitespace()
                .map(|edge| edge.parse().expect("an edge is a number"))
                .collect();
            let across = |edge: f32| edge / POINTS_PER_PIXEL;
            let down = |edge: f32| (PAGE_HEIGHT - edge) / POINTS_PER_PIXEL;
            (
                between("/URI (", ')'),
                (
                    across(edges[0]),
                    down(edges[3]),
                    across(edges[2]),
                    down(edges[1]),
                ),
            )
        })
        .collect()
}

fn urls_of(rendered: &RenderedPdf) -> Vec<String> {
    links_of(rendered).into_iter().map(|(url, _)| url).collect()
}

fn areas_of(rendered: &RenderedPdf) -> Vec<Edges> {
    links_of(rendered)
        .into_iter()
        .map(|(_, area)| area)
        .collect()
}

fn boxes_on_sheet(object: &TextObject, part: &str) -> Vec<Edges> {
    let text = object.text();
    let start = text.find(part).expect("the text has the part");
    let index = |end: usize| text[..end].encode_utf16().count();
    Resources::with_system_fonts()
        .text_layout(object, 1.)
        .geometry()
        .selection_boxes((index(start), index(start + part.len())))
        .into_iter()
        .map(|(left, top, right, bottom)| {
            let (x, y) = (FRAME.0 as f32, FRAME.1 as f32);
            (left + x, top + y, right + x, bottom + y)
        })
        .collect()
}

// テキストの中の`http://`で始まる部分は、そのURLへのリンクとしてPDFに入る。
#[test]
fn part_that_starts_with_http_is_a_link_to_that_url_in_the_pdf() {
    let rendered = pdf_of("http://example.com/a");

    assert_eq!(urls_of(&rendered), ["http://example.com/a"]);
    let pdf = String::from_utf8_lossy(rendered.pdf()).into_owned();
    assert_eq!(pdf.matches("/Subtype /Link").count(), 1, "{pdf}");
}

// `https://`で始まる部分も、リンクになる。1つのテキストにURLがいくつあっても、それぞれがリンクになる。
#[test]
fn part_that_starts_with_https_is_a_link_and_each_url_of_a_text_is_a_link() {
    let rendered = pdf_of("https://example.com/a http://example.com/b\nhttps://example.com/c");

    assert_eq!(
        urls_of(&rendered),
        [
            "https://example.com/a",
            "http://example.com/b",
            "https://example.com/c"
        ]
    );
}

// URLは、空白、全角文字、半角の閉じ括弧の手前で終わる。空白は、半角でも、全角でも、タブでも、改行でもよい。
#[test]
fn url_ends_before_a_blank_a_full_width_character_and_a_closing_bracket() {
    for text in [
        "http://example.com/a を見る",
        "http://example.com/a\u{3000}を見る",
        "http://example.com/a\tb",
        "http://example.com/a\nb",
        "http://example.com/aを見る",
        "http://example.com/a。",
        "http://example.com/a）",
        "http://example.com/a」",
        "http://example.com/aａ",
        "http://example.com/aé",
        "(http://example.com/a)",
        "[http://example.com/a]",
        "{http://example.com/a}",
        "<http://example.com/a>",
        "http://example.com/a)b",
    ] {
        assert_eq!(urls_of(&pdf_of(text)), ["http://example.com/a"], "{text}");
    }
}

// URLの末尾に並んだ半角の句読点は、URLに入らない。途中の句読点は、URLに入る。
#[test]
fn half_width_punctuation_at_the_end_of_a_url_is_not_in_the_url() {
    for (text, url) in [
        ("詳しくは http://example.com/a.", "http://example.com/a"),
        ("http://example.com/a, http", "http://example.com/a"),
        ("http://example.com/a.,;:!?", "http://example.com/a"),
        ("http://example.com/a.html", "http://example.com/a.html"),
        (
            "http://example.com/a?b=1,2;c:d!e.",
            "http://example.com/a?b=1,2;c:d!e",
        ),
        ("(http://example.com/a.)", "http://example.com/a"),
    ] {
        assert_eq!(urls_of(&pdf_of(text)), [url], "{text}");
    }
}

// `http://`や`https://`のあとにURLの文字がないものは、リンクにならない。URLのないテキストのPDFには、リンクがない。
#[test]
fn scheme_without_a_url_after_it_is_not_a_link() {
    for text in [
        "http://",
        "https://",
        "http:// example.com",
        "http://.",
        "http://。",
        "http://)",
        "http:/example.com",
        "ftp://example.com",
        "example.com",
        "",
    ] {
        let rendered = pdf_of(text);

        assert_eq!(urls_of(&rendered), [""; 0], "{text}");
        let pdf = String::from_utf8_lossy(rendered.pdf()).into_owned();
        assert_eq!(pdf.matches("/Annot").count(), 0, "{text}");
    }
}

// リンクの範囲は、ページの上で、URLの文字がある所である。URLの前後の文字は、範囲に入らない。
#[test]
fn area_of_a_link_is_where_the_characters_of_the_url_are_on_the_page() {
    let text = text_in(
        (460, 200),
        WritingMode::HorizontalTb,
        "ああ\nあ http://example.com/a あ",
    );
    let expected = boxes_on_sheet(&text, "http://example.com/a");

    let rendered = pdf_with(Object::Text(text));

    assert_eq!(expected.len(), 1);
    assert_edges(&areas_of(&rendered), &expected);
    let (left, top, right, bottom) = expected[0];
    assert!(left > 10. + 20. && top > 20. + 20., "{expected:?}");
    assert!(right - left > 100. && bottom - top > 15., "{expected:?}");
}

// 折り返したURLのリンクは、行ごとに1つの範囲になる。どの範囲も、同じURLを開く。
#[test]
fn link_of_a_wrapped_url_has_one_area_for_each_line() {
    let url = "http://example.com/abcdefghijklmnopqrstuvwxyz";
    let text = text_in((200, 200), WritingMode::HorizontalTb, url);
    let expected = boxes_on_sheet(&text, url);

    let rendered = pdf_with(Object::Text(text));

    assert!(expected.len() >= 2, "{expected:?}");
    assert_edges(&areas_of(&rendered), &expected);
    assert_eq!(urls_of(&rendered), vec![url; expected.len()]);
}

// 縦書きのテキストでも、URLの文字がある所がリンクになる。
#[test]
fn url_in_a_vertical_text_is_a_link_where_its_characters_are() {
    let text = text_in(
        (200, 380),
        WritingMode::VerticalRl,
        "あ http://example.com/a あ",
    );
    let expected = boxes_on_sheet(&text, "http://example.com/a");

    let rendered = pdf_with(Object::Text(text));

    assert_eq!(expected.len(), 1);
    assert_edges(&areas_of(&rendered), &expected);
    let (left, top, right, bottom) = expected[0];
    assert!(bottom - top > (right - left) * 3., "{expected:?}");
}
