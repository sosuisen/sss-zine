use sss_zine_core::{Event, Model, SheetSize};
use tempfile::TempDir;

fn model_with_sheet_of(dir: &TempDir, width: u32, height: u32) -> Model {
    let mut model = Model::new(dir.path());
    model.handle(Event::SheetSizeChosen(
        SheetSize::new(width, height).unwrap(),
    ));
    model
}

fn view_resized(model: &mut Model, width: f32, height: f32) {
    model.handle(Event::ViewResized { width, height });
}

// 表示領域の大きさが伝わるまで、表示倍率は決まらない。台紙を作る前と、台紙を作った直後で確かめる。
#[test]
fn scale_is_unknown_until_the_size_of_the_view_is_told() {
    let dir = TempDir::new().unwrap();

    assert_eq!(Model::new(dir.path()).scale(), None);
    assert_eq!(model_with_sheet_of(&dir, 1000, 800).scale(), None);
}

// 表示倍率は、台紙の全体が、表示領域から周りの余白16pxずつを除いた所に収まる倍率である。2000px×1000pxの台紙は、1032px×1032pxの領域では、幅で決まって50%になる。
#[test]
fn scale_fits_the_whole_sheet_inside_the_margin_of_the_view() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet_of(&dir, 2000, 1000);

    view_resized(&mut model, 1032., 1032.);

    assert_eq!(model.scale(), Some(0.5));
}

// 縦に長い台紙の表示倍率は、高さで決まる。1000px×2000pxの台紙は、2032px×532pxの領域では、25%になる。
#[test]
fn scale_of_a_tall_sheet_is_set_by_the_height_of_the_view() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet_of(&dir, 1000, 2000);

    view_resized(&mut model, 2032., 532.);

    assert_eq!(model.scale(), Some(0.25));
}

// 表示領域より小さい台紙は、拡大されず、表示倍率は100%である。
#[test]
fn sheet_smaller_than_the_view_is_shown_at_full_size() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet_of(&dir, 600, 400);

    view_resized(&mut model, 1000., 700.);

    assert_eq!(model.scale(), Some(1.));
}

// 表示領域の大きさが変わると、表示倍率も変わる。
#[test]
fn scale_follows_the_size_of_the_view() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet_of(&dir, 2000, 1000);
    view_resized(&mut model, 1032., 1032.);

    view_resized(&mut model, 532., 1032.);

    assert_eq!(model.scale(), Some(0.25));
    assert_eq!(model.view_size(), Some((532., 1032.)));
}

// 表示領域に余白の分の広さもないとき、表示倍率は0である。
#[test]
fn scale_is_zero_when_the_view_has_no_room_for_the_margin() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet_of(&dir, 600, 400);

    view_resized(&mut model, 32., 500.);

    assert_eq!(model.scale(), Some(0.));
}

// 表示領域の大きさは、伝わるまでは分からない。
#[test]
fn size_of_the_view_is_unknown_until_it_is_told() {
    let dir = TempDir::new().unwrap();

    assert_eq!(model_with_sheet_of(&dir, 600, 400).view_size(), None);
}

// 台紙が作られる前に、表示領域の大きさを伝えるイベントが届くと、panicする。
#[test]
#[should_panic]
fn view_resized_event_panics_before_the_sheet_is_made() {
    let dir = TempDir::new().unwrap();
    let mut model = Model::new(dir.path());

    view_resized(&mut model, 1000., 700.);
}

// 画面の点は、台紙の左上の位置と表示倍率で、台紙の点に直される。台紙の左上が(100, 50)で倍率が50%のとき、画面の(300, 150)は台紙の(400, 200)である。
#[test]
fn point_on_the_screen_is_turned_into_a_point_on_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet_of(&dir, 2000, 1000);
    view_resized(&mut model, 1032., 1032.);

    assert_eq!(
        model.sheet_point((300., 150.), (100., 50.)),
        Some((400., 200.))
    );
}

// 台紙の左上より左や上の点は、負の座標になる。
#[test]
fn point_left_of_the_sheet_has_a_negative_coordinate() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet_of(&dir, 600, 400);
    view_resized(&mut model, 1000., 700.);

    assert_eq!(
        model.sheet_point((90., 40.), (100., 50.)),
        Some((-10., -10.))
    );
}

// 表示倍率が決まっていないときと、0のときは、台紙の点は決まらない。
#[test]
fn point_on_the_sheet_is_unknown_without_a_scale_above_zero() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet_of(&dir, 600, 400);
    assert_eq!(model.sheet_point((300., 150.), (100., 50.)), None);

    view_resized(&mut model, 32., 500.);

    assert_eq!(model.sheet_point((300., 150.), (100., 50.)), None);
}
