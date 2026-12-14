use sss_zine_core::{Event, Model, SheetSize, Zoom};

fn model_with_sheet_of(width: u32, height: u32) -> Model {
    let mut model = Model::new(None);
    model.handle(Event::SheetSizeChosen(
        SheetSize::new(width, height).unwrap(),
    ));
    model
}

fn view_resized(model: &mut Model, width: f32, height: f32) {
    model.handle(Event::ViewResized { width, height });
}

fn zoom(model: &mut Model, zoom: Zoom) {
    model.handle(Event::Zoomed { zoom, anchor: None });
}

// ウィンドウに合わせた倍率が段の上にないとき、拡大すると、すぐ上の段へ進む。2000px×1000pxの台紙は、832px×1000pxの領域では40%で、拡大すると50%になる。
#[test]
fn zoom_in_from_a_fitted_scale_goes_to_the_next_step_above() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 832., 1000.);

    zoom(&mut model, Zoom::In);

    assert_eq!(model.scale(), Some(0.5));
}

// ウィンドウに合わせた倍率が段の上にないとき、縮小すると、すぐ下の段へ進む。40%から縮小すると33%になる。
#[test]
fn zoom_out_from_a_fitted_scale_goes_to_the_next_step_below() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 832., 1000.);

    zoom(&mut model, Zoom::Out);

    assert_eq!(model.scale(), Some(0.33));
}
