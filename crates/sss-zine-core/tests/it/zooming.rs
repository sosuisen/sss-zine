use std::path::PathBuf;

use sss_zine_core::{Event, Model, ScrollAxis, Zoom};
use sss_zine_document::SheetSize;

use super::saving::saved;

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

// 段の上の倍率からは、拡大で隣の段へ進む。10%から拡大を続けると、25%、33%、50%、67%、75%、100%、125%、150%、200%、300%、400%、800%の順に進む。
#[test]
fn zoom_in_goes_through_every_step_up_to_800_percent() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 832., 1000.);
    zoom(&mut model, Zoom::Out);
    zoom(&mut model, Zoom::Out);
    zoom(&mut model, Zoom::Out);
    assert_eq!(model.scale(), Some(0.1));

    let mut scales = Vec::new();
    for _ in 0..12 {
        zoom(&mut model, Zoom::In);
        scales.push(model.scale().unwrap());
    }

    assert_eq!(
        scales,
        [0.25, 0.33, 0.5, 0.67, 0.75, 1., 1.25, 1.5, 2., 3., 4., 8.]
    );
}

// 800%で拡大しても、倍率は変わらない。
#[test]
fn zoom_in_at_800_percent_changes_nothing() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 832., 1000.);
    for _ in 0..10 {
        zoom(&mut model, Zoom::In);
    }
    assert_eq!(model.scale(), Some(8.));

    zoom(&mut model, Zoom::In);

    assert_eq!(model.scale(), Some(8.));
}

// 10%で縮小しても、倍率は変わらない。
#[test]
fn zoom_out_at_10_percent_changes_nothing() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 832., 1000.);
    for _ in 0..3 {
        zoom(&mut model, Zoom::Out);
    }
    assert_eq!(model.scale(), Some(0.1));

    zoom(&mut model, Zoom::Out);

    assert_eq!(model.scale(), Some(0.1));
}

// 100%にすると、どの倍率からでも、倍率は100%になる。
#[test]
fn actual_size_shows_the_sheet_at_100_percent() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 832., 1000.);

    zoom(&mut model, Zoom::Actual);

    assert_eq!(model.scale(), Some(1.));
}

// 変えた倍率は、表示領域の大きさが変わっても残る。
#[test]
fn chosen_scale_stays_when_the_view_is_resized() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 832., 1000.);
    zoom(&mut model, Zoom::In);

    view_resized(&mut model, 1032., 1032.);

    assert_eq!(model.scale(), Some(0.5));
    view_resized(&mut model, 300., 200.);
    assert_eq!(model.scale(), Some(0.5));
}

// 倍率を変えた後にウィンドウに合わせると、全体が収まる倍率に戻り、台紙は表示領域の中央に置かれ、スクロールバーは消える。2000px×1000pxの台紙を832px×1000pxの領域で100%にしてから合わせると、40%に戻り、左上は(16, 300)になる。
#[test]
fn fit_goes_back_to_the_fitted_scale_at_the_center() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 832., 1000.);
    zoom(&mut model, Zoom::Actual);
    assert!(model.scroll_bar(ScrollAxis::Horizontal).is_some());

    zoom(&mut model, Zoom::Fit);

    assert_eq!(model.scale(), Some(0.4));
    assert_eq!(model.sheet_position(), Some((16., 300.)));
    assert_eq!(model.scroll_bar(ScrollAxis::Horizontal), None);
}

// ウィンドウに合わせた倍率のままウィンドウに合わせても、倍率も位置も変わらない。
#[test]
fn fit_at_the_fitted_scale_changes_nothing() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 832., 1000.);

    zoom(&mut model, Zoom::Fit);

    assert_eq!(model.scale(), Some(0.4));
    assert_eq!(model.sheet_position(), Some((16., 300.)));
}

// ウィンドウに合わせた後は、表示領域の大きさが変わると、倍率もそれに合わせて変わる。1032px×1032pxに広げると50%に、432px×332pxに狭めると20%になる。
#[test]
fn scale_follows_the_view_again_after_fit() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 832., 1000.);
    zoom(&mut model, Zoom::Actual);
    zoom(&mut model, Zoom::Fit);

    view_resized(&mut model, 1032., 1032.);

    assert_eq!(model.scale(), Some(0.5));
    view_resized(&mut model, 432., 332.);
    assert_eq!(model.scale(), Some(0.2));
}

// 「新規作成」で作った台紙は、ウィンドウに合わせた倍率から始まる。
#[test]
fn new_sheet_starts_from_the_fitted_scale() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 832., 1000.);
    zoom(&mut model, Zoom::Actual);

    model.handle(Event::NewSheetSizeChosen(
        SheetSize::new(2000, 1000).unwrap(),
    ));

    assert_eq!(model.scale(), Some(0.4));
}

// 開いた台紙は、ウィンドウに合わせた倍率から始まる。
#[test]
fn opened_sheet_starts_from_the_fitted_scale() {
    let mut model = model_with_sheet_of(2000, 1000);
    let bytes = saved(&mut model);
    view_resized(&mut model, 832., 1000.);
    zoom(&mut model, Zoom::Actual);

    model.handle(Event::SaveFileRead {
        path: PathBuf::from("sample.zine"),
        bytes: Some(bytes),
    });

    assert_eq!(model.scale(), Some(0.4));
}

// 台紙のサイズを変えても、変えた倍率は残る。
#[test]
fn chosen_scale_stays_when_the_sheet_size_changes() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 832., 1000.);
    zoom(&mut model, Zoom::In);

    model.handle(Event::SheetSizeChanged(SheetSize::new(600, 400).unwrap()));

    assert_eq!(model.scale(), Some(0.5));
}

// 台紙が表示領域に余白ごと収まるときは、台紙は表示領域の中央に置かれる。2000px×1000pxの台紙は、832px×1000pxの領域では40%で800px×400pxになり、左上は(16, 300)である。
#[test]
fn fitted_sheet_is_placed_at_the_center_of_the_view() {
    let mut model = model_with_sheet_of(2000, 1000);

    view_resized(&mut model, 832., 1000.);

    assert_eq!(model.sheet_position(), Some((16., 300.)));
}

fn sheet_point_at(model: &Model, view: (f32, f32)) -> (f32, f32) {
    model
        .sheet_point(view, model.sheet_position().unwrap())
        .unwrap()
}

// 位置を指定して倍率を変えると、その位置の下の台紙の点は動かない。2000px×1000pxの台紙を432px×332pxの領域で20%から100%にすると、(116, 116)の下の台紙の点(500, 250)は、そのまま(116, 116)の下にある。
#[test]
fn zoom_at_a_point_keeps_the_sheet_point_under_it_still() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 432., 332.);
    assert_eq!(sheet_point_at(&model, (116., 116.)), (500., 250.));

    model.handle(Event::Zoomed {
        zoom: Zoom::Actual,
        anchor: Some((116., 116.)),
    });

    assert_eq!(model.scale(), Some(1.));
    assert_eq!(sheet_point_at(&model, (116., 116.)), (500., 250.));
}

// 位置を指定せずに倍率を変えると、表示領域の中央の下の台紙の点は動かない。(116, 116)を中心に100%にした台紙を拡大すると、領域の中央(216, 166)の下の台紙の点(600, 300)は、そのまま中央の下にある。
#[test]
fn zoom_without_a_point_keeps_the_sheet_point_at_the_center_of_the_view_still() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 432., 332.);
    model.handle(Event::Zoomed {
        zoom: Zoom::Actual,
        anchor: Some((116., 116.)),
    });
    assert_eq!(sheet_point_at(&model, (216., 166.)), (600., 300.));

    zoom(&mut model, Zoom::In);

    assert_eq!(model.scale(), Some(1.25));
    assert_eq!(sheet_point_at(&model, (216., 166.)), (600., 300.));
}

// 表示領域に収まらない台紙は、50pxだけ見えている所より外へは出ない。432px×332pxの領域で、20%の2000px×1000pxの台紙を左上の角を中心に100%にすると、左上は(80, 282)になり、縦は上の縁が領域の下の縁から50pxの所で止まる。右下の角を中心にすると、左上は(-1648, -950)になり、縦は下の縁が領域の上の縁から50pxの所で止まる。
#[test]
fn sheet_larger_than_the_view_stays_where_50px_of_it_is_left() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 432., 332.);
    let zoomed_at = |anchor: (f32, f32)| {
        let mut model = model.clone();
        model.handle(Event::Zoomed {
            zoom: Zoom::Actual,
            anchor: Some(anchor),
        });
        model.sheet_position()
    };

    assert_eq!(zoomed_at((0., 0.)), Some((80., 282.)));
    assert_eq!(zoomed_at((432., 332.)), Some((-1648., -950.)));
}

// 台紙が表示領域に収まっても、両側の16pxの余白の分が足りない向きでは、中央に置かれない。2020px×1500pxの領域で、2000px×1000pxの台紙を右の縁を中心に100%にすると、右の縁の点が動かず、左上の横は中央の10pxではなく、約3.9pxになる。
#[test]
fn sheet_that_fits_the_view_without_the_margins_is_not_centered() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 2020., 1500.);

    model.handle(Event::Zoomed {
        zoom: Zoom::Actual,
        anchor: Some((2020., 750.)),
    });

    let (left, top) = model.sheet_position().unwrap();
    assert!((left - 3.9).abs() < 0.01);
    assert_eq!(top, 250.);
}

// 表示領域の大きさが変わると、台紙の位置は、収まる所に直る。広げて台紙が余白ごと収まると中央に置かれ、戻すと元の位置に戻る。
#[test]
fn sheet_moves_into_place_when_the_view_is_resized() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 432., 332.);
    model.handle(Event::Zoomed {
        zoom: Zoom::Actual,
        anchor: Some((116., 116.)),
    });
    let position = model.sheet_position();

    view_resized(&mut model, 2100., 1100.);
    assert_eq!(model.sheet_position(), Some((50., 50.)));

    view_resized(&mut model, 432., 332.);
    assert_eq!(model.sheet_position(), position);
}

// 余白の分の広さもない表示領域（倍率0）から拡大すると、倍率は10%になり、台紙は中央の位置から始まる。
#[test]
fn zoom_in_from_a_view_without_room_goes_to_10_percent_at_the_center() {
    let mut model = model_with_sheet_of(2000, 1000);
    view_resized(&mut model, 32., 500.);
    assert_eq!(model.scale(), Some(0.));

    zoom(&mut model, Zoom::In);

    assert_eq!(model.scale(), Some(0.1));
    assert_eq!(model.sheet_position(), Some((-84., 200.)));
}

// 台紙が作られる前に、倍率を変えるイベントが届くと、panicする。
#[test]
#[should_panic(expected = "contract: Zoomed must not arrive before the sheet is made")]
fn zoomed_event_panics_before_the_sheet_is_made() {
    zoom(&mut Model::new(None), Zoom::In);
}

// 表示領域の大きさが伝わる前に倍率を変えても、ウィンドウに合わせても、何も変わらない。大きさが伝わると、ウィンドウに合わせた倍率になる。
#[test]
fn zoom_before_the_size_of_the_view_is_told_changes_nothing() {
    let mut model = model_with_sheet_of(2000, 1000);

    zoom(&mut model, Zoom::In);
    zoom(&mut model, Zoom::Fit);

    assert_eq!(model.scale(), None);
    view_resized(&mut model, 832., 1000.);
    assert_eq!(model.scale(), Some(0.4));
}

// 台紙の位置は、表示領域の大きさが伝わるまでは決まらない。
#[test]
fn sheet_position_is_unknown_until_the_size_of_the_view_is_told() {
    assert_eq!(model_with_sheet_of(2000, 1000).sheet_position(), None);
}

// ウィンドウに合わせた倍率が、表示では段と同じ百分率になるとき、拡大すると、その段を飛ばして次の段へ進む。32.96%は「33%」と表示されるので、拡大すると50%になる。
#[test]
fn zoom_in_skips_the_step_shown_as_the_same_percent() {
    let mut model = model_with_sheet_of(1000, 1000);
    view_resized(&mut model, 361.6, 2000.);

    zoom(&mut model, Zoom::In);

    assert_eq!(model.scale(), Some(0.5));
}

// ウィンドウに合わせた倍率が、表示では段と同じ百分率になるとき、縮小すると、その段を飛ばして次の段へ進む。33.04%は「33%」と表示されるので、縮小すると25%になる。
#[test]
fn zoom_out_skips_the_step_shown_as_the_same_percent() {
    let mut model = model_with_sheet_of(1000, 1000);
    view_resized(&mut model, 362.4, 2000.);

    zoom(&mut model, Zoom::Out);

    assert_eq!(model.scale(), Some(0.25));
}
