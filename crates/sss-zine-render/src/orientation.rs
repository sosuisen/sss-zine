use icu_properties::{
    CodePointMapData,
    props::{GeneralCategory, GeneralCategoryGroup, VerticalOrientation},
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

fn is_in(grapheme: &str, group: GeneralCategoryGroup) -> bool {
    let category = CodePointMapData::<GeneralCategory>::new();
    grapheme
        .chars()
        .next()
        .is_some_and(|first| group.contains(category.get(first)))
}

fn is_sideways_word_character(grapheme: &str) -> bool {
    orientation_of(grapheme) == VerticalOrientation::Rotated
        && is_in(
            grapheme,
            GeneralCategoryGroup::Letter.union(GeneralCategoryGroup::Number),
        )
}

fn orientation_between(
    previous: Option<&str>,
    grapheme: &str,
    next: Option<&str>,
) -> VerticalOrientation {
    let orientation = orientation_of(grapheme);
    let is_in_an_expression = orientation == VerticalOrientation::Upright
        && is_in(grapheme, GeneralCategoryGroup::MathSymbol)
        && previous.is_some_and(is_sideways_word_character)
        && next.is_some_and(is_sideways_word_character);
    if is_in_an_expression {
        VerticalOrientation::Rotated
    } else {
        orientation
    }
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
        let mut previous = None;
        let mut rest = line.grapheme_indices(true).peekable();
        let mut graphemes = Vec::new();
        while let Some((start, grapheme)) = rest.next() {
            let next = rest.peek().map(|(_, next)| *next);
            graphemes.push(Oriented {
                start,
                orientation: orientation_between(previous, grapheme, next),
            });
            previous = Some(grapheme);
        }
        Self {
            graphemes,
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
