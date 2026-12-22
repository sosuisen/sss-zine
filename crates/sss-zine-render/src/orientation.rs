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

const SIGNS_THAT_JOIN_AN_EXPRESSION: &str = "±×÷∞";
const HALF_WIDTH_PARENTHESES: &str = "()";

fn is_sideways_letter_or_digit(grapheme: &str) -> bool {
    let category = CodePointMapData::<GeneralCategory>::new();
    let letters_and_digits = GeneralCategoryGroup::Letter.union(GeneralCategoryGroup::Number);
    orientation_of(grapheme) == VerticalOrientation::Rotated
        && grapheme
            .chars()
            .next()
            .is_some_and(|first| letters_and_digits.contains(category.get(first)))
}

fn is_part_of_an_expression(grapheme: &str) -> bool {
    is_sideways_letter_or_digit(grapheme) || HALF_WIDTH_PARENTHESES.contains(grapheme)
}

fn orientation_between(
    previous: Option<&str>,
    grapheme: &str,
    next: Option<&str>,
) -> VerticalOrientation {
    let is_inside_an_expression = SIGNS_THAT_JOIN_AN_EXPRESSION.contains(grapheme)
        && previous.is_some_and(is_part_of_an_expression)
        && next.is_some_and(is_part_of_an_expression);
    if is_inside_an_expression {
        VerticalOrientation::Rotated
    } else {
        orientation_of(grapheme)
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
