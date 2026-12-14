/// How the artist changes the scale of the sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zoom {
    /// Shows the sheet larger, at the next step.
    In,
    /// Shows the sheet smaller, at the next step.
    Out,
    /// Shows the sheet at 100%.
    Actual,
}

const STEPS: [f32; 13] = [
    0.1, 0.25, 0.33, 0.5, 0.67, 0.75, 1., 1.25, 1.5, 2., 3., 4., 8.,
];

pub(crate) fn zoomed_scale(zoom: Zoom, scale: f32) -> Option<f32> {
    match zoom {
        Zoom::In => STEPS
            .into_iter()
            .find(|step| percent(*step) > percent(scale)),
        Zoom::Out => STEPS
            .into_iter()
            .rev()
            .find(|step| percent(*step) < percent(scale)),
        Zoom::Actual => Some(1.),
    }
}

fn percent(scale: f32) -> f32 {
    (scale * 100.).round()
}
