use std::ops::Range;

use skia_safe::{Canvas, Data, Point, Rect};

use crate::{geometry::Geometry, shaping::utf16_len};

pub(crate) struct Link {
    url: Data,
    boxes: Vec<Rect>,
}

fn url_ranges(text: &str) -> Vec<Range<usize>> {
    text.find("http://")
        .map(|start| start..text.len())
        .into_iter()
        .collect()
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
