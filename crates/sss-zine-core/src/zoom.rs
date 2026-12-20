use sss_zine_document::SheetSize;

/// How the artist changes the scale of the sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zoom {
    /// Shows the sheet larger, at the next step.
    In,
    /// Shows the sheet smaller, at the next step.
    Out,
    /// Shows the sheet at 100%.
    Actual,
    /// Shows the whole sheet in the view, and follows the size of the view again.
    Fit,
}

/// Returns the largest scale at which the whole sheet fits the given area.
///
/// The width and the height of the area are in pixels.
/// The scale is 1 at most: a sheet smaller than the area is not enlarged.
/// The scale is 0 when the area has no room. The sheet cannot be shown then.
pub fn fit_scale(size: SheetSize, area_width: f32, area_height: f32) -> f32 {
    if area_width <= 0. || area_height <= 0. {
        return 0.;
    }
    let by_width = area_width / size.width() as f32;
    let by_height = area_height / size.height() as f32;
    by_width.min(by_height).min(1.)
}

const STEPS: [f32; 13] = [
    0.1, 0.25, 0.33, 0.5, 0.67, 0.75, 1., 1.25, 1.5, 2., 3., 4., 8.,
];

pub(crate) fn step_above(scale: f32) -> Option<f32> {
    STEPS
        .into_iter()
        .find(|step| percent(*step) > percent(scale))
}

pub(crate) fn step_below(scale: f32) -> Option<f32> {
    STEPS
        .into_iter()
        .rev()
        .find(|step| percent(*step) < percent(scale))
}

fn percent(scale: f32) -> f32 {
    (scale * 100.).round()
}
