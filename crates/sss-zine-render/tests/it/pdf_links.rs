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
