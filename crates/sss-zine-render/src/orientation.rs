use icu_properties::{
    CodePointMapData,
    props::{GeneralCategory, VerticalOrientation},
};
use unicode_segmentation::UnicodeSegmentation;

fn value_of(character: char) -> VerticalOrientation {
    CodePointMapData::<VerticalOrientation>::new().get(character)
}

pub(crate) fn is_rotated(character: char) -> bool {
    value_of(character) == VerticalOrientation::Rotated
}

fn orientation_of(grapheme: &str) -> VerticalOrientation {
    let category = CodePointMapData::<GeneralCategory>::new();
    let is_enclosed = grapheme
        .chars()
        .any(|character| category.get(character) == GeneralCategory::EnclosingMark);
    if is_enclosed {
        return VerticalOrientation::Upright;
    }
    grapheme
        .chars()
        .next()
        .map_or(VerticalOrientation::Upright, value_of)
}

#[derive(Clone, Copy)]
pub(crate) struct Oriented {
    pub(crate) start: usize,
    pub(crate) orientation: VerticalOrientation,
}

impl Oriented {
    pub(crate) fn is_rotated(self) -> bool {
        self.orientation == VerticalOrientation::Rotated
    }
}

pub(crate) struct Orientations {
    graphemes: Vec<Oriented>,
    length: usize,
}

impl Orientations {
    pub(crate) fn of(line: &str) -> Self {
        Self {
            graphemes: line
                .grapheme_indices(true)
                .map(|(start, grapheme)| Oriented {
                    start,
                    orientation: orientation_of(grapheme),
                })
                .collect(),
            length: line.len(),
        }
    }

    pub(crate) fn spans(&self) -> Vec<(usize, bool)> {
        let mut spans: Vec<(usize, bool)> = Vec::new();
        for grapheme in &self.graphemes {
            let is_rotated = grapheme.is_rotated();
            match spans.last_mut() {
                Some(last) if last.1 == is_rotated => {}
                Some(last) => {
                    last.0 = grapheme.start;
                    spans.push((self.length, is_rotated));
                }
                None => spans.push((self.length, is_rotated)),
            }
        }
        spans
    }

    pub(crate) fn grapheme_at(&self, index: usize) -> Oriented {
        let after = self
            .graphemes
            .partition_point(|grapheme| grapheme.start <= index);
        self.graphemes[after - 1]
    }
}
