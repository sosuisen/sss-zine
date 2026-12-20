use sss_zine_core::{Event, Model, ScrollAxis, ScrollBar, Zoom};
use sss_zine_document::SheetSize;

fn zoomed_model(view: (f32, f32)) -> Model {
    let mut model = Model::new(None);
    model.handle(Event::SheetSizeChosen(SheetSize::new(2000, 1000).unwrap()));
    model.handle(Event::ViewResized {
        width: view.0,
        height: view.1,
    });
    model.handle(Event::Zoomed {
        zoom: Zoom::Actual,
        anchor: None,
    });
    model
}

fn scroll(model: &mut Model, dx: f32, dy: f32) {
    model.handle(Event::Scrolled { dx, dy });
}

// 台紙が表示領域より大きいとき、表示を右へ100px、下へ50px動かすと、台紙は左へ100px、上へ50px動く。432px×332pxの領域で、100%の2000px×1000pxの台紙の左上は、(-784, -334)から(-884, -384)になる。
#[test]
fn scrolling_moves_the_sheet_the_other_way() {
    let mut model = zoomed_model((432., 332.));
    assert_eq!(model.sheet_position(), Some((-784., -334.)));

    scroll(&mut model, 100., 50.);

    assert_eq!(model.sheet_position(), Some((-884., -384.)));
}

// 表示は、台紙が50pxだけ見えている所まで動き、止まった後に逆へ動かすと、すぐに動く。432px×332pxの領域で、100%の2000px×1000pxの台紙の左上は、始めの側では、台紙の上と左の縁が領域の下と右の縁から50pxの(382, 282)で止まる。終わりの側では、台紙の下と右の縁が領域の上と左の縁から50pxの(-1950, -950)で止まる。そこから表示を左と上へ100px戻すと(-1850, -850)になる。
#[test]
fn scrolling_stops_where_50px_of_the_sheet_is_left_and_moves_back_at_once() {
    let mut model = zoomed_model((432., 332.));

    scroll(&mut model, -5000., -5000.);
    assert_eq!(model.sheet_position(), Some((382., 282.)));

    scroll(&mut model, 5000., 5000.);
    assert_eq!(model.sheet_position(), Some((50. - 2000., 50. - 1000.)));

    scroll(&mut model, -100., -100.);
    assert_eq!(model.sheet_position(), Some((-1850., -850.)));
}

// 台紙が作られる前に、表示を動かすイベントが届くと、panicする。
#[test]
#[should_panic(expected = "contract: Scrolled must not arrive before the sheet is made")]
fn scrolled_event_panics_before_the_sheet_is_made() {
    scroll(&mut Model::new(None), 10., 10.);
}

// 台紙が余白ごと収まる向きでは、台紙は中央のままで動かない。2100px×600pxの領域で、100%の2000px×1000pxの台紙は、横は中央の50pxのままで、縦だけが-200pxから-300pxへ動く。
#[test]
fn direction_where_the_sheet_fits_stays_centered() {
    let mut model = zoomed_model((2100., 600.));
    assert_eq!(model.sheet_position(), Some((50., -200.)));

    scroll(&mut model, 100., 100.);

    assert_eq!(model.sheet_position(), Some((50., -300.)));
}

// ウィンドウに合わせた倍率では、表示を動かしても何も変わらず、倍率はウィンドウに合わせたままである。
#[test]
fn scrolling_a_fitted_sheet_changes_nothing() {
    let mut model = Model::new(None);
    model.handle(Event::SheetSizeChosen(SheetSize::new(2000, 1000).unwrap()));
    model.handle(Event::ViewResized {
        width: 832.,
        height: 1000.,
    });

    scroll(&mut model, 100., 100.);

    assert_eq!(model.sheet_position(), Some((16., 300.)));
    model.handle(Event::ViewResized {
        width: 1032.,
        height: 1000.,
    });
    assert_eq!(model.scale(), Some(0.5));
}

// 表示領域の大きさが伝わる前に表示を動かしても、何も変わらない。
#[test]
fn scrolling_before_the_size_of_the_view_is_told_changes_nothing() {
    let mut model = Model::new(None);
    model.handle(Event::SheetSizeChosen(SheetSize::new(2000, 1000).unwrap()));

    scroll(&mut model, 100., 100.);

    assert_eq!(model.sheet_position(), None);
}

// スクロールバーは、台紙が余白ごと収まらない向きにだけある。中身の長さは、台紙が50pxだけ見えている所から反対側の同じ所までの範囲で、台紙の長さに、領域の長さから50pxを引いた長さの2倍を足したものである。2100px×600pxの領域の、100%の2000px×1000pxの台紙では、縦にだけあり、中身の長さは2100px、見えている長さは600px、上の縁が-200pxの所のずれは750pxである。
#[test]
fn scroll_bar_is_only_in_the_direction_where_the_sheet_overflows() {
    let model = zoomed_model((2100., 600.));

    assert_eq!(model.scroll_bar(ScrollAxis::Horizontal), None);
    assert_eq!(
        model.scroll_bar(ScrollAxis::Vertical),
        Some(ScrollBar {
            content_length: 2100.,
            view_length: 600.,
            offset: 750.,
        })
    );
}

// スクロールバーは、台紙と両側の16pxの余白が、表示領域より長い向きにだけある。100%の2000px×1000pxの台紙では、2020pxの幅の領域には横のバーがあり、台紙と両側の余白の長さとちょうど同じ2032pxの幅の領域にはない。
#[test]
fn scroll_bar_is_there_only_when_the_sheet_and_its_margins_are_longer_than_the_view() {
    let narrow = zoomed_model((2020., 1500.));
    let exact = zoomed_model((2032., 1500.));

    assert!(narrow.scroll_bar(ScrollAxis::Horizontal).is_some());
    assert_eq!(exact.scroll_bar(ScrollAxis::Horizontal), None);
}

// 台紙と表示領域の長さの和が、両側で50pxずつ見せる100pxに足りない向きでは、台紙は中央に置かれ、スクロールバーはない。800px×20pxの領域では、ウィンドウに合わせた倍率は0になり、台紙の左上は中央の(400, 10)になる。
#[test]
fn sheet_is_centered_where_the_view_is_too_small_to_show_50px_of_it() {
    let mut model = Model::new(None);
    model.handle(Event::SheetSizeChosen(SheetSize::new(2000, 1000).unwrap()));
    model.handle(Event::ViewResized {
        width: 800.,
        height: 20.,
    });

    assert_eq!(model.sheet_position(), Some((400., 10.)));
}

// 台紙と表示領域の長さの和が100pxちょうどか、それより少し短い向きでも、台紙は中央に置かれ、スクロールバーはない。100%の40px×40pxの台紙は、高さ60pxの領域では上が10pxの所、高さ50pxの領域では上が5pxの所に置かれる。
#[test]
fn sheet_is_centered_where_it_and_the_view_are_100px_or_less() {
    let model_in = |height: f32| {
        let mut model = Model::new(None);
        model.handle(Event::SheetSizeChosen(SheetSize::new(40, 40).unwrap()));
        model.handle(Event::ViewResized {
            width: 1000.,
            height,
        });
        model.handle(Event::Zoomed {
            zoom: Zoom::Actual,
            anchor: None,
        });
        model
    };

    for (height, top) in [(60., 10.), (50., 5.)] {
        let model = model_in(height);
        assert_eq!(model.sheet_position(), Some((480., top)));
        assert_eq!(model.scroll_bar(ScrollAxis::Vertical), None);
    }
}

// スクロールバーのずれは、表示が中身の始めからどれだけ動いたかである。432px×332pxの領域で、100%の2000px×1000pxの台紙の左上が(-884, -384)のとき、横のずれは、始めの左上382pxから1266px、縦のずれは、始めの上282pxから666pxである。
#[test]
fn scroll_bar_offset_is_how_far_the_view_has_moved() {
    let mut model = zoomed_model((432., 332.));

    scroll(&mut model, 100., 50.);

    assert_eq!(
        model.scroll_bar(ScrollAxis::Horizontal),
        Some(ScrollBar {
            content_length: 2764.,
            view_length: 432.,
            offset: 1266.,
        })
    );
    assert_eq!(
        model.scroll_bar(ScrollAxis::Vertical),
        Some(ScrollBar {
            content_length: 1564.,
            view_length: 332.,
            offset: 666.,
        })
    );
}

// ウィンドウに合わせた倍率では、どちらの向きにもスクロールバーはない。
#[test]
fn fitted_sheet_has_no_scroll_bar() {
    let mut model = Model::new(None);
    model.handle(Event::SheetSizeChosen(SheetSize::new(2000, 1000).unwrap()));
    model.handle(Event::ViewResized {
        width: 832.,
        height: 1000.,
    });

    assert_eq!(model.scroll_bar(ScrollAxis::Horizontal), None);
    assert_eq!(model.scroll_bar(ScrollAxis::Vertical), None);
}

// ウィンドウに合わせた倍率では、表示の領域が余白の分より狭くても、スクロールバーはない。台紙は、動かせないためである。
#[test]
fn fitted_sheet_in_a_view_narrower_than_the_margins_has_no_scroll_bar() {
    let mut model = Model::new(None);
    model.handle(Event::SheetSizeChosen(SheetSize::new(2000, 1000).unwrap()));
    model.handle(Event::ViewResized {
        width: 20.,
        height: 20.,
    });

    assert_eq!(model.scroll_bar(ScrollAxis::Horizontal), None);
    assert_eq!(model.scroll_bar(ScrollAxis::Vertical), None);
}

const HALFWAY_BAR: ScrollBar = ScrollBar {
    content_length: 1000.,
    view_length: 250.,
    offset: 375.,
};

// つまみの長さは、見えている割合に比例し、位置は、ずれに比例する。中身が1000pxで250pxが見え、ずれが動ける範囲の半分の375pxのとき、200pxのバーのつまみは、長さ50pxで、75pxの所から始まる。
#[test]
fn thumb_is_in_proportion_to_the_view_and_the_offset() {
    assert_eq!(HALFWAY_BAR.thumb(200.), (75., 50.));
}

// つまみは、20pxより短くならない。中身が100000pxで100pxだけが見え、表示が終わりにあるとき、200pxのバーのつまみは、長さ20pxで、180pxの所から始まる。
#[test]
fn thumb_is_at_least_20_pixels_long() {
    let bar = ScrollBar {
        content_length: 100_000.,
        view_length: 100.,
        offset: 99_900.,
    };

    assert_eq!(bar.thumb(200.), (180., 20.));
}

// つまみを動かした量は、表示を動かす量に直せる。つまみが150px動ける200pxのバーで、表示が750px動けるとき、つまみを30px動かすと、表示は150px動く。
#[test]
fn thumb_move_turns_into_a_view_move() {
    assert_eq!(HALFWAY_BAR.view_move(200., 30.), 150.);
}

// つまみが動けないほど短いバーでは、つまみを動かしても、表示は動かない。
#[test]
fn thumb_move_in_a_track_without_room_moves_nothing() {
    assert_eq!(HALFWAY_BAR.view_move(10., 30.), 0.);
}
