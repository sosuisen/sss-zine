use std::ops::Range;

use skia_safe::{Canvas, Data, Point, Rect};

use crate::{geometry::Geometry, shaping::utf16_len};

const SCHEMES: [&str; 2] = ["http://", "https://"];

const CLOSING_BRACKETS: [char; 4] = [')', ']', '}', '>'];
const QUOTATION_MARKS: [char; 2] = ['"', '\''];
const TRAILING_PUNCTUATION: [char; 6] = ['.', ',', ';', ':', '!', '?'];

pub(crate) struct Link {
    url: Data,
    boxes: Vec<Rect>,
}

fn scheme_len(text: &str) -> Option<usize> {
    SCHEMES
        .iter()
        .find(|scheme| text.starts_with(**scheme))
        .map(|scheme| scheme.len())
}

fn ends_url(character: char) -> bool {
    !character.is_ascii_graphic()
        || CLOSING_BRACKETS.contains(&character)
        || QUOTATION_MARKS.contains(&character)
}

fn url_ranges(text: &str) -> Vec<Range<usize>> {
    let mut ranges: Vec<Range<usize>> = Vec::new();
    for (start, _) in text.match_indices("http") {
        if ranges.last().is_some_and(|last| last.contains(&start)) {
            continue;
        }
        let Some(scheme) = scheme_len(&text[start..]) else {
            continue;
        };
        let body = &text[start + scheme..];
        let length = body[..body.find(ends_url).unwrap_or(body.len())]
            .trim_end_matches(TRAILING_PUNCTUATION)
            .len();
        if length > 0 {
            ranges.push(start..start + scheme + length);
        }
    }
    ranges
}

pub(crate) fn links_of(text: &str, geometry: &Geometry) -> Vec<Link> {
    url_ranges(text)
        .into_iter()
        .map(|range| {
            let ends = (
                utf16_len(&text[..range.start]),
                utf16_len(&text[..range.end]),
            );
            Link {
                url: Data::new_str(&text[range]),
                boxes: geometry
                    .selection_boxes(ends)
                    .into_iter()
                    .map(|(left, top, right, bottom)| Rect::new(left, top, right, bottom))
                    .collect(),
            }
        })
        .collect()
}

pub(crate) fn annotate(canvas: &Canvas, links: &[Link], origin: Point) {
    for link in links {
        for area in &link.boxes {
            canvas.annotate_rect_with_url(area.with_offset(origin), &link.url);
        }
    }
}
