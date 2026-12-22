use icu_properties::{
    CodePointMapData, CodePointSetData,
    props::{
        Emoji, EmojiModifier, EmojiPresentation, ExtendedPictographic, GeneralCategory,
        GeneralCategoryGroup, VerticalOrientation,
    },
};
use unicode_segmentation::UnicodeSegmentation;

fn value_of(character: char) -> VerticalOrientation {
    CodePointMapData::<VerticalOrientation>::new().get(character)
}

pub(crate) fn is_rotated_mark(character: char) -> bool {
    let category = CodePointMapData::<GeneralCategory>::new().get(character);
    GeneralCategoryGroup::Mark.contains(category)
        && value_of(character) == VerticalOrientation::Rotated
}

const TEXT_STYLE: char = '\u{FE0E}';
const EMOJI_STYLE: char = '\u{FE0F}';

fn is_shown_as_an_emoji(grapheme: &str) -> bool {
    let mut characters = grapheme.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    let rest = characters.as_str();
    if !CodePointSetData::new::<Emoji>().contains(first) || rest.starts_with(TEXT_STYLE) {
        return false;
    }
    let modifiers = CodePointSetData::new::<EmojiModifier>();
    let pictographs = CodePointSetData::new::<ExtendedPictographic>();
    CodePointSetData::new::<EmojiPresentation>().contains(first)
        || rest.starts_with(EMOJI_STYLE)
        || rest.contains(|joined| modifiers.contains(joined) || pictographs.contains(joined))
}

fn orientation_of(grapheme: &str) -> VerticalOrientation {
    if is_shown_as_an_emoji(grapheme) {
        return VerticalOrientation::Upright;
    }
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
    end: usize,
    pub(crate) is_sideways: bool,
}

pub(crate) struct Orientations {
    graphemes: Vec<Oriented>,
}

impl Orientations {
    pub(crate) fn of(line: &str, mut has_vertical_form: impl FnMut(&str) -> bool) -> Self {
        let mut previous = None;
        let mut rest = line.grapheme_indices(true).peekable();
        let mut graphemes = Vec::new();
        while let Some((start, grapheme)) = rest.next() {
            let next = rest.peek().map(|(_, next)| *next);
            let is_sideways = match orientation_between(previous, grapheme, next) {
                VerticalOrientation::Rotated => true,
                VerticalOrientation::TransformedRotated => !has_vertical_form(grapheme),
                _ => false,
            };
            graphemes.push(Oriented {
                start,
                end: start + grapheme.len(),
                is_sideways,
            });
            previous = Some(grapheme);
        }
        Self { graphemes }
    }

    pub(crate) fn spans(&self) -> Vec<(usize, bool)> {
        self.graphemes
            .chunk_by(|previous, next| previous.is_sideways == next.is_sideways)
            .filter_map(<[Oriented]>::last)
            .map(|last| (last.end, last.is_sideways))
            .collect()
    }

    pub(crate) fn grapheme_at(&self, index: usize) -> Oriented {
        let after = self
            .graphemes
            .partition_point(|grapheme| grapheme.start <= index);
        self.graphemes[after - 1]
    }
}
