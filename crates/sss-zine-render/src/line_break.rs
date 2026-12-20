use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Unit {
    pub(crate) extent: f32,
    pub(crate) is_space: bool,
    pub(crate) breaks_before: bool,
}

pub(crate) fn break_lines(units: &[Unit], limit: f32) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let mut start = 0;
    while start < units.len() {
        let end = line_end(units, start, limit);
        lines.push(start..end);
        start = end;
    }
    if lines.is_empty() {
        lines.push(0..0);
    }
    lines
}

fn line_end(units: &[Unit], start: usize, limit: f32) -> usize {
    let mut used = 0.;
    let mut last_break = None;
    for (index, unit) in units.iter().enumerate().skip(start) {
        if index > start && unit.breaks_before {
            last_break = Some(index);
        }
        if index > start && !unit.is_space && used + unit.extent > limit {
            return last_break
                .filter(|word| index - word < 2 || word_extent(units, *word) <= limit)
                .unwrap_or(index);
        }
        used += unit.extent;
    }
    units.len()
}

fn word_extent(units: &[Unit], word: usize) -> f32 {
    units[word..]
        .iter()
        .enumerate()
        .take_while(|(offset, unit)| *offset == 0 || !(unit.breaks_before || unit.is_space))
        .map(|(_, unit)| unit.extent)
        .sum()
}

const OPENING_MARKS: &str = "([{«‘“〈《「『【〔〖〘〚〝（［｛｟｢";
const CLOSING_MARKS: &str = ")]}»’”〉》」』】〕〗〙〛〞〟）］｝｠｣";
const PUNCTUATION_MARKS: &str = "!,.:;?、。，．：；？！｡､";
const DOTS_AND_LEADERS: &str = "・･‥…";
const SOUND_AND_REPEAT_MARKS: &str = "ー〜々〻ゝゞヽヾ゛゜";
const SMALL_KANA: &str = "ぁぃぅぇぉっゃゅょゎゕゖァィゥェォッャュョヮヵヶ";
const MARKS_AFTER_A_WORD: &str = "%％-\u{2010}\u{2013}/";
const PLAIN_QUOTES: &str = "\"'";

fn is_kept_off_line_start(character: char) -> bool {
    [
        CLOSING_MARKS,
        PUNCTUATION_MARKS,
        DOTS_AND_LEADERS,
        SOUND_AND_REPEAT_MARKS,
        SMALL_KANA,
        MARKS_AFTER_A_WORD,
        PLAIN_QUOTES,
    ]
    .iter()
    .any(|class| class.contains(character))
}

fn is_kept_off_line_end(character: char) -> bool {
    OPENING_MARKS.contains(character) || PLAIN_QUOTES.contains(character)
}

pub(crate) fn is_kept_together(previous: char, next: char) -> bool {
    is_kept_off_line_end(previous) || is_kept_off_line_start(next)
}

const BREAK_AFTER_IN_A_WORD: &str = "-\u{2010}\u{2013}/";

pub(crate) fn breaks_between(before: Option<char>, previous: char, next: char) -> bool {
    if next.is_whitespace() {
        return false;
    }
    if previous.is_whitespace() {
        return true;
    }
    if is_kept_together(previous, next) {
        return false;
    }
    if breaks_anywhere(previous) || breaks_anywhere(next) {
        return true;
    }
    BREAK_AFTER_IN_A_WORD.contains(previous)
        && !BREAK_AFTER_IN_A_WORD.contains(next)
        && before.is_some_and(|before| !before.is_whitespace())
        && !next.is_numeric()
}

fn breaks_anywhere(character: char) -> bool {
    matches!(
        character,
        '\u{1100}'..='\u{11FF}'
            | '\u{2E80}'..='\u{A4CF}'
            | '\u{AC00}'..='\u{D7A3}'
            | '\u{F900}'..='\u{FAFF}'
            | '\u{FE30}'..='\u{FE4F}'
            | '\u{FF00}'..='\u{FF60}'
            | '\u{FFE0}'..='\u{FFE6}'
            | '\u{1F000}'..='\u{1FAFF}'
            | '\u{20000}'..='\u{3FFFD}'
    )
}

pub(crate) fn is_ideograph(character: char) -> bool {
    matches!(
        character,
        '\u{3007}'
            | '\u{3400}'..='\u{4DBF}'
            | '\u{4E00}'..='\u{9FFF}'
            | '\u{F900}'..='\u{FAFF}'
            | '\u{20000}'..='\u{3FFFD}'
    )
}
