use std::ops::Range;

use sss_zine_document::TextAlign;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Unit {
    extent: f32,
    is_space: bool,
    breaks_before: bool,
    sticks_before: bool,
    is_held_after_a_space: bool,
    blank: Option<(Blank, f32)>,
    stretch: Stretch,
    is_joined: bool,
}

impl Unit {
    pub(crate) fn joined_if(self, is_joined: bool) -> Self {
        if !is_joined {
            return self;
        }
        Self {
            breaks_before: false,
            sticks_before: true,
            is_held_after_a_space: false,
            stretch: Stretch::Closed,
            is_joined,
            ..self
        }
    }

    fn pulled_back(&self, squeeze: f32) -> f32 {
        self.blank
            .map_or(0., |(blank, _)| blank.pulled_back(squeeze))
    }

    pub(crate) fn new(
        earlier: &str,
        next: Option<char>,
        (extent, is_space): (f32, bool),
        blank: Option<(Blank, f32)>,
    ) -> Self {
        let mut characters = earlier
            .graphemes(true)
            .rev()
            .filter_map(|character| character.chars().next());
        let last_shown = characters
            .clone()
            .find(|character| !character.is_whitespace());
        let previous = characters.next();
        let before = characters.next();
        let neighbors = previous.zip(next);
        let breaks_before = neighbors
            .is_some_and(|(previous, next)| breaks_between(before, last_shown, previous, next));
        Self {
            extent,
            is_space,
            breaks_before,
            is_held_after_a_space: !breaks_before
                && neighbors.is_some_and(|(previous, next)| {
                    previous.is_whitespace() && !next.is_whitespace()
                }),
            sticks_before: !breaks_before
                && neighbors.is_some_and(|(previous, next)| {
                    !next.is_whitespace() && is_held(last_shown, previous, next)
                }),
            blank,
            stretch: Stretch::between(previous, next),
            is_joined: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stretch {
    Closed,
    Open,
    WordSpace,
}

impl Stretch {
    fn between(previous: Option<char>, next: Option<char>) -> Self {
        match previous.zip(next) {
            Some((previous, ' ')) if !previous.is_whitespace() => Self::WordSpace,
            Some((previous, next)) if previous.is_whitespace() || next.is_whitespace() => {
                Self::Closed
            }
            Some((previous, next))
                if !is_attached(previous, next)
                    && (breaks_anywhere(previous) || breaks_anywhere(next)) =>
            {
                Self::Open
            }
            _ => Self::Closed,
        }
    }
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

    fn pulled_back(self, squeeze: f32) -> f32 {
        match self {
            Self::Leading => squeeze,
            Self::Trailing => 0.,
            Self::BothSides => squeeze / 2.,
        }
    }
}

pub(crate) struct Lines {
    pub(crate) ranges: Vec<Range<usize>>,
    squeezes: Vec<f32>,
    widenings: Vec<f32>,
    space_widenings: Vec<f32>,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Place {
    pub(crate) ink: f32,
    pub(crate) from: f32,
    pub(crate) to: f32,
}

impl Lines {
    pub(crate) fn places_of(&self, units: &[Unit], line: Range<usize>, room: Room) -> Vec<Place> {
        let shown = shown_count(&units[line.clone()]);
        let extent = extent_of(&units[line.clone()], &self.squeezes[line.clone()]);
        let free = Some(room.edge - extent)
            .filter(|free| *free >= room.edge - room.wrap)
            .unwrap_or(0.);
        let mut at = free * room.align + room.spacing / 2.;
        let mut places: Vec<Place> = line
            .map(|index| {
                let squeeze = self.squeezes[index];
                at += self.widenings[index];
                let from = at;
                at += units[index].extent - squeeze + self.space_widenings[index];
                Place {
                    ink: from - units[index].pulled_back(squeeze),
                    from,
                    to: at - room.spacing,
                }
            })
            .collect();
        let shown_end = places[..shown].last().map_or(0., |place| place.to);
        let edge = shown_end.max(room.wrap) + room.em;
        for place in &mut places[shown..] {
            (place.from, place.to) = (place.from.min(edge), place.to.min(edge));
        }
        places
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Justify {
    No,
    BeforeLastLine,
    EveryLine,
}

impl Justify {
    pub(crate) fn of(align: TextAlign) -> Self {
        match align {
            TextAlign::Left | TextAlign::Center | TextAlign::Right => Self::No,
            TextAlign::Justify => Self::BeforeLastLine,
            TextAlign::JustifyAll => Self::EveryLine,
        }
    }

    fn widens(self, is_last_line: bool) -> bool {
        match self {
            Self::No => false,
            Self::BeforeLastLine => !is_last_line,
            Self::EveryLine => true,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Room {
    pub(crate) wrap: f32,
    pub(crate) edge: f32,
    pub(crate) em: f32,
    pub(crate) justify: Justify,
    pub(crate) align: f32,
    pub(crate) spacing: f32,
}

fn spread(room: f32, (spaces, limit): (&[usize], f32), gaps: &[usize], count: usize) -> Vec<f32> {
    let mut widenings = vec![0.; count];
    let mut rest = room.max(0.);
    if !spaces.is_empty() {
        let each = rest / spaces.len() as f32;
        let each = if gaps.is_empty() {
            each
        } else {
            each.min(limit)
        };
        for space in spaces {
            widenings[*space] = each;
        }
        rest -= each * spaces.len() as f32;
    }
    for gap in gaps {
        widenings[*gap] = rest / gaps.len() as f32;
    }
    widenings
}

fn shown_count(line: &[Unit]) -> usize {
    line.iter()
        .rposition(|unit| !unit.is_space)
        .map_or(0, |last| last + 1)
}

fn extent_of(line: &[Unit], squeezes: &[f32]) -> f32 {
    let shown = shown_count(line);
    let squeezed: f32 = squeezes[..shown].iter().sum();
    line[..shown].iter().map(|unit| unit.extent).sum::<f32>() - squeezed
}

fn widenings_of(line: &[Unit], squeezes: &[f32], room: Room) -> Vec<f32> {
    let shown = shown_count(line);
    let stretched = |stretch: Stretch| -> Vec<usize> {
        (1..shown)
            .filter(|index| line[*index].stretch == stretch)
            .collect()
    };
    spread(
        room.edge - extent_of(line, squeezes),
        (&stretched(Stretch::WordSpace), room.em / 2.),
        &stretched(Stretch::Open),
        line.len(),
    )
}

pub(crate) fn break_lines(units: &[Unit], room: Room) -> Lines {
    let mut ranges = Vec::new();
    let mut squeezes = vec![0.; units.len()];
    let mut widenings = vec![0.; units.len()];
    let mut start = 0;
    while start < units.len() {
        let end = line_end(units, start, room, &mut squeezes);
        if room.justify.widens(end == units.len()) {
            let widened = widenings_of(&units[start..end], &squeezes[start..end], room);
            widenings[start..end].copy_from_slice(&widened);
        }
        ranges.push(start..end);
        start = end;
    }
    if ranges.is_empty() {
        ranges.push(0..0);
    }
    let space_widenings = units
        .iter()
        .zip(&mut widenings)
        .map(|(unit, widening)| {
            if unit.is_space {
                std::mem::take(widening)
            } else {
                0.
            }
        })
        .collect();
    Lines {
        ranges,
        squeezes,
        widenings,
        space_widenings,
    }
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
    let (shown, end) = held_run_end(units, overflowing);
    if units.get(end).is_some_and(|unit| !unit.breaks_before) {
        return None;
    }
    let line = &units[start..shown];
    let width: f32 = line.iter().map(|unit| unit.extent).sum();
    let shares = shares_of(line, width - room.edge, room.wrap - room.edge)?;
    squeezes[start..shown].copy_from_slice(&shares);
    Some(end)
}

fn held_run_end(units: &[Unit], from: usize) -> (usize, usize) {
    let mut shown = from;
    loop {
        shown = units[shown..]
            .iter()
            .position(|unit| !unit.sticks_before)
            .map_or(units.len(), |length| shown + length);
        let end = units[shown..]
            .iter()
            .position(|unit| !unit.is_space)
            .map_or(units.len(), |length| shown + length);
        if end == shown || !units.get(end).is_some_and(|unit| unit.sticks_before) {
            return (shown, end);
        }
        shown = end;
    }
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
    while !open.is_empty() {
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
    let mut last_held_break = None;
    for (index, unit) in units.iter().enumerate().skip(start) {
        if index > start && unit.breaks_before {
            last_break = Some(index);
            last_held_break = None;
        }
        if index > start && unit.is_held_after_a_space {
            last_held_break = Some(index);
        }
        if index > start && !unit.is_space && used + unit.extent > limit {
            if let Some(end) = squeezed_end(units, (start, index), room, squeezes) {
                return end;
            }
            let fits = |word: &usize| index - word < 2 || word_extent(units, *word) <= limit;
            return last_break
                .filter(fits)
                .or(last_held_break.filter(fits))
                .unwrap_or_else(|| whole_end(units, start, index));
        }
        used += unit.extent;
    }
    units.len()
}

fn whole_end(units: &[Unit], start: usize, overflowing: usize) -> usize {
    let is_whole = |index: &usize| !units[*index].is_joined;
    (start + 1..=overflowing)
        .rev()
        .find(is_whole)
        .or_else(|| (overflowing..units.len()).find(is_whole))
        .unwrap_or(units.len())
}

fn word_extent(units: &[Unit], word: usize) -> f32 {
    let mut end = word + 1;
    loop {
        end = units[end..]
            .iter()
            .position(|unit| unit.breaks_before || unit.is_space)
            .map_or(units.len(), |length| end + length);
        let after = units[end..]
            .iter()
            .position(|unit| !unit.is_space)
            .map_or(units.len(), |length| end + length);
        if after == end || !units.get(after).is_some_and(|unit| unit.sticks_before) {
            break;
        }
        end = after;
    }
    units[word..end].iter().map(|unit| unit.extent).sum()
}

const OPENING_MARKS: &str = "([{«‘“〈《「『【〔〖〘〚〝（［｛｟｢";
const CLOSING_MARKS: &str = ")]}»’”〉》」』】〕〗〙〛〞〟）］｝｠｣";
const PUNCTUATION_MARKS: &str = "!,.:;?、。，．：；？！｡､";
const DOTS_AND_LEADERS: &str = "・･‥…";
const SOUND_AND_REPEAT_MARKS: &str = "ー〜々〻ゝゞヽヾ";
const VOICING_MARKS: &str = "゛゜";
const SMALL_KANA: &str = "ぁぃぅぇぉっゃゅょゎゕゖァィゥェォッャュョヮヵヶ";
const MARKS_AFTER_A_WORD: &str = "%％-\u{2010}\u{2013}/";
const PLAIN_QUOTES: &str = "\"'";

fn is_kept_off_line_start(character: char) -> bool {
    [
        CLOSING_MARKS,
        PUNCTUATION_MARKS,
        DOTS_AND_LEADERS,
        SOUND_AND_REPEAT_MARKS,
        VOICING_MARKS,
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

fn is_kept_together(previous: char, next: char) -> bool {
    is_kept_off_line_end(previous) || is_kept_off_line_start(next)
}

fn is_attached(previous: char, next: char) -> bool {
    let is_loose = SMALL_KANA.contains(next) || SOUND_AND_REPEAT_MARKS.contains(next);
    is_kept_off_line_end(previous) || (is_kept_off_line_start(next) && !is_loose)
}

const BREAK_AFTER_IN_A_WORD: &str = "-\u{2010}\u{2013}/";

fn breaks_between(
    before: Option<char>,
    last_shown: Option<char>,
    previous: char,
    next: char,
) -> bool {
    if next.is_whitespace() {
        return false;
    }
    if is_held(last_shown, previous, next) {
        return false;
    }
    if previous.is_whitespace() {
        return true;
    }
    if breaks_anywhere(previous) || breaks_anywhere(next) {
        return true;
    }
    BREAK_AFTER_IN_A_WORD.contains(previous)
        && before.is_some_and(|before| !before.is_whitespace())
        && !next.is_numeric()
}

fn is_held(last_shown: Option<char>, previous: char, next: char) -> bool {
    if previous.is_whitespace() {
        is_held_across_a_space(last_shown, next)
    } else {
        is_kept_together(previous, next)
    }
}

fn is_held_across_a_space(last_shown: Option<char>, next: char) -> bool {
    CLOSING_MARKS.contains(next)
        || PUNCTUATION_MARKS.contains(next)
        || last_shown.is_some_and(|character| OPENING_MARKS.contains(character))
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
