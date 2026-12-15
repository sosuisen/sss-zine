use quick_xml::events::{BytesStart, Event};
use quick_xml::reader::Reader;

use crate::amount::Tree;
use crate::limits;

/// The size that the root element of an SVG gives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SvgSize {
    /// The `width` of the root element.
    pub width: f64,
    /// The `height` of the root element.
    pub height: f64,
}

/// What a host reads from an SVG that it may draw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CheckedSvg {
    /// The size that the root element gives.
    pub size: SvgSize,
    /// The drawing amount: an estimate of the time to draw the SVG, in plain elements.
    pub amount: u32,
}

/// Why a host does not draw an SVG.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SvgProblem {
    /// The SVG has more bytes than [`limits::SVG_BYTES`].
    TooLong,
    /// The elements are nested deeper than [`limits::SVG_DEPTH`].
    TooDeep,
    /// The drawing amount is over [`limits::SVG_DRAWING`].
    TooMuchToDraw,
    /// The document is broken, or its root is not `svg`, or the root has no plain `width` and `height`.
    Unreadable,
}

/// Checks only the limits of an SVG, and returns its drawing amount.
///
/// It does not read the size. A broken document passes, unless it goes over a limit before the
/// place where it breaks.
///
/// # Errors
///
/// Returns [`SvgProblem::TooLong`], [`SvgProblem::TooDeep`] or [`SvgProblem::TooMuchToDraw`]
/// when the SVG is over a limit.
pub fn check_svg_limits(svg: &str) -> Result<u32, SvgProblem> {
    let mut tree = Tree::default();
    match walk(svg, &mut tree, |_| Ok(())) {
        Ok(_) | Err(SvgProblem::Unreadable) => tree
            .amount()
            .filter(|amount| *amount <= limits::SVG_DRAWING)
            .ok_or(SvgProblem::TooMuchToDraw),
        Err(problem) => Err(problem),
    }
}

/// Reads the size of an SVG, checks its limits, and returns the size with the drawing amount.
///
/// # Errors
///
/// Returns the reason when the host must not draw the SVG.
pub fn check_svg(svg: &str) -> Result<CheckedSvg, SvgProblem> {
    let mut size = None;
    let mut tree = Tree::default();
    let depth = walk(svg, &mut tree, |element| {
        if size.is_none() {
            size = Some(root_size(element)?);
        }
        Ok(())
    })?;
    let size = size.filter(|_| depth == 0).ok_or(SvgProblem::Unreadable)?;
    let amount = tree
        .amount()
        .filter(|amount| *amount <= limits::SVG_DRAWING)
        .ok_or(SvgProblem::TooMuchToDraw)?;
    Ok(CheckedSvg { size, amount })
}

fn walk(
    svg: &str,
    tree: &mut Tree,
    mut visit: impl FnMut(&BytesStart) -> Result<(), SvgProblem>,
) -> Result<usize, SvgProblem> {
    if svg.len() > limits::SVG_BYTES {
        return Err(SvgProblem::TooLong);
    }
    let mut reader = Reader::from_str(svg);
    let mut depth = 0_usize;
    loop {
        match reader.read_event().map_err(|_| SvgProblem::Unreadable)? {
            Event::Start(element) => {
                depth += 1;
                enter(&element, depth, &mut visit)?;
                tree.open(&element);
            }
            Event::Empty(element) => {
                enter(&element, depth + 1, &mut visit)?;
                tree.open(&element);
                tree.close();
            }
            Event::End(_) => {
                depth = depth.saturating_sub(1);
                tree.close();
            }
            Event::Eof => return Ok(depth),
            _ => {}
        }
    }
}

fn enter(
    element: &BytesStart,
    depth: usize,
    visit: &mut impl FnMut(&BytesStart) -> Result<(), SvgProblem>,
) -> Result<(), SvgProblem> {
    if depth > limits::SVG_DEPTH {
        return Err(SvgProblem::TooDeep);
    }
    visit(element)
}

fn root_size(root: &BytesStart) -> Result<SvgSize, SvgProblem> {
    if root.local_name().as_ref() != "svg" {
        return Err(SvgProblem::Unreadable);
    }
    let mut width = None;
    let mut height = None;
    for attribute in root.attributes() {
        let attribute = attribute.map_err(|_| SvgProblem::Unreadable)?;
        match attribute.key.as_ref() {
            "width" => width = plain_number(&attribute.value),
            "height" => height = plain_number(&attribute.value),
            _ => {}
        }
    }
    match (width, height) {
        (Some(width), Some(height)) => Ok(SvgSize { width, height }),
        _ => Err(SvgProblem::Unreadable),
    }
}

fn plain_number(text: &str) -> Option<f64> {
    let plain = text
        .bytes()
        .all(|byte| byte.is_ascii_digit() || byte == b'.');
    if !plain || text.ends_with('.') {
        return None;
    }
    text.parse()
        .ok()
        .filter(|number: &f64| *number > 0.0 && number.is_finite())
}
