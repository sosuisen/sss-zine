// Points on the screen and points on the sheet.

/// Turns a point on the screen into a point on the sheet, in pixels of the sheet.
///
/// `sheet_origin` is the top left corner of the sheet on the screen.
/// `scale` is the scale at which the sheet is shown.
/// Returns [`None`] when the scale is 0 or less: the sheet is not shown then.
pub fn sheet_point(view: (f32, f32), sheet_origin: (f32, f32), scale: f32) -> Option<(f32, f32)> {
    if scale <= 0. {
        return None;
    }
    Some((
        (view.0 - sheet_origin.0) / scale,
        (view.1 - sheet_origin.1) / scale,
    ))
}
