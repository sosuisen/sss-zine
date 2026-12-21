use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Unit {
    pub(crate) extent: f32,
    pub(crate) step: f32,
    pub(crate) is_space: bool,
    pub(crate) breaks_before: bool,
    pub(crate) sticks_before: bool,
    pub(crate) blank: Option<(Blank, f32)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Blank {
    Leading,
    Trailing,
    BothSides,
}

impl Blank {
    pub(crate) fn room(self, before: f32, after: f32, em: f32) -> f32 {
        let room = match self {
            Self::Leading => before,
            Self::Trailing => after,
            Self::BothSides => before.min(after) * 2.,
        };
        room.clamp(0., em / 2.)
    }

    pub(crate) fn pulled_back(self, squeeze: f32) -> f32 {
        match self {
            Self::Leading => squeeze,
            Self::Trailing => 0.,
            Self::BothSides => squeeze / 2.,
        }
    }
}

pub(crate) struct Lines {
    pub(crate) ranges: Vec<Range<usize>>,
    pub(crate) squeezes: Vec<f32>,
}

#[derive(Clone, Copy)]
pub(crate) struct Room {
    pub(crate) wrap: f32,
    pub(crate) edge: f32,
}

pub(crate) fn break_lines(units: &[Unit], room: Room) -> Lines {
    let mut ranges = Vec::new();
    let mut squeezes = vec![0.; units.len()];
    let mut start = 0;
    while start < units.len() {
        let end = line_end(units, start, room, &mut squeezes);
        ranges.push(start..end);
        start = end;
    }
    if ranges.is_empty() {
        ranges.push(0..0);
    }
    Lines { ranges, squeezes }
}

fn squeezed_end(
    units: &[Unit],
    (start, overflowing): (usize, usize),
    room: Room,
    squeezes: &mut [f32],
) -> Option<usize> {
    if !units[overflowing].sticks_before {
        return None;
    }
    let shown = units[overflowing..]
        .iter()
        .position(|unit| !unit.sticks_before)
        .map_or(units.len(), |length| overflowing + length);
    let end = units[shown..]
        .iter()
        .position(|unit| !unit.is_space)
        .map_or(units.len(), |length| shown + length);
    if units.get(end).is_some_and(|unit| !unit.breaks_before) {
        return None;
    }
    let line = &units[start..shown];
    let (last, earlier) = line.split_last()?;
    let width = earlier.iter().map(|unit| unit.step).sum::<f32>() + last.extent;
    let shares = shares_of(line, width - room.edge, room.wrap - room.edge)?;
    squeezes[start..shown].copy_from_slice(&shares);
    Some(end)
}

const SHARE_SLACK: f32 = 0.001;

fn shares_of(line: &[Unit], needed: f32, slack: f32) -> Option<Vec<f32>> {
    let mut gives: Vec<f32> = line
        .iter()
        .enumerate()
        .map(|(index, unit)| match unit.blank {
            Some((Blank::Leading, _)) if index == 0 => 0.,
            Some((_, give)) => give,
            None => 0.,
        })
        .collect();
    let mut shares = vec![0.; line.len()];
    let mut rest = needed;
    if let Some((unit, give)) = line.last().zip(gives.last_mut())
        && matches!(unit.blank, Some((Blank::Trailing, _)))
    {
        let last = shares.len() - 1;
        shares[last] = give.min(needed);
        rest -= shares[last];
        *give = 0.;
    }
    if gives.iter().sum::<f32>() + slack + SHARE_SLACK < rest {
        return None;
    }
    let mut open: Vec<usize> = (0..gives.len())
        .filter(|index| gives[*index] > 0.)
        .collect();
    while rest > 0. && !open.is_empty() {
        let each = rest / open.len() as f32;
        let (full, partial): (Vec<usize>, Vec<usize>) =
            open.iter().partition(|index| gives[**index] <= each);
        if full.is_empty() {
            for index in &partial {
                shares[*index] = each;
            }
            break;
        }
        for index in full {
            shares[index] = gives[index];
            rest -= gives[index];
        }
        open = partial;
    }
    Some(shares)
}

fn line_end(units: &[Unit], start: usize, room: Room, squeezes: &mut [f32]) -> usize {
    let limit = room.wrap;
    let mut used = 0.;
    let mut last_break = None;
    for (index, unit) in units.iter().enumerate().skip(start) {
        if index > start && unit.breaks_before {
            last_break = Some(index);
        }
        if index > start && !unit.is_space && used + unit.extent > limit {
            if let Some(end) = squeezed_end(units, (start, index), room, squeezes) {
                return end;
            }
            return last_break
                .filter(|word| index - word < 2 || word_extent(units, *word) <= limit)
                .unwrap_or(index);
        }
        used += unit.step;
    }
    units.len()
}

fn word_extent(units: &[Unit], word: usize) -> f32 {
    units[word..]
        .iter()
        .enumerate()
        .take_while(|(offset, unit)| *offset == 0 || !(unit.breaks_before || unit.is_space))
        .map(|(_, unit)| unit.step)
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

const MARKS_WITH_A_BLANK_BEFORE: &str = "〈《「『【〔〖〘〚〝（［｛｟";
const MARKS_WITH_A_BLANK_AFTER: &str = "、。，．〉》」』】〕〗〙〛〞〟）］｝｠";
const MARK_WITH_A_BLANK_ON_BOTH_SIDES: char = '・';

pub(crate) fn blank_side(character: char) -> Option<Blank> {
    if MARKS_WITH_A_BLANK_BEFORE.contains(character) {
        Some(Blank::Leading)
    } else if MARKS_WITH_A_BLANK_AFTER.contains(character) {
        Some(Blank::Trailing)
    } else {
        (character == MARK_WITH_A_BLANK_ON_BOTH_SIDES).then_some(Blank::BothSides)
    }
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
