use sss_zine_document::{Frame, Object, WritingMode};
use sss_zine_render::{RenderedPdf, render_sheet_pdf};

use super::support::{sheet_of, text_object};

fn pdf_of(text: &str) -> RenderedPdf {
    let text = text_object(
        1,
        Frame::whole(10, 10, 460, 200),
        20,
        WritingMode::HorizontalTb,
        text,
    );
    render_sheet_pdf(&sheet_of(480, 420, vec![Object::Text(text)]))
}

fn urls_of(rendered: &RenderedPdf) -> Vec<String> {
    let pdf = String::from_utf8_lossy(rendered.pdf()).into_owned();
    pdf.split("/URI (")
        .skip(1)
        .map(|rest| rest.split(')').next().unwrap_or(rest).to_owned())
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
