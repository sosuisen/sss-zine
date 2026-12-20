use sss_zine_core::{
    Model, ObjectGeometry, ResizeHandle, SelectedEvent, Selection, TextSelectedEvent,
};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, read_zine};

use super::image_resizing::fixed_of;
use super::images::{drop_at, images_of, model_with_sheet, png};
use super::saving::saved;
use super::text::{add_text, texts_of};

fn resize(model: &mut Model, handle: ResizeHandle, x: f32, y: f32) {
    let fixed = fixed_of(model, handle);
    model
        .selected_text_mut()
        .expect("a text object is selected")
        .handle(TextSelectedEvent::Resized {
            handle,
            x,
            y,
            fixed,
        });
}

fn frames(model: &Model) -> Vec<(f64, f64, f64, f64)> {
    texts_of(model)
        .iter()
        .map(|text| (text.x(), text.y(), text.width(), text.height()))
        .collect()
}

// 選択されているテキストオブジェクトの右の辺のハンドルを動かすと、右の辺が、渡した点の横の位置に来る。左の辺と、上下の辺は動かない。最初の枠は、左上が(300, 350)で、幅400px、高さ100pxである。
#[test]
fn right_handle_moves_the_right_side_to_the_given_point() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    assert_eq!(frames(&model), [(300., 350., 400., 100.)]);

    resize(&mut model, ResizeHandle::Right, 760., 0.);

    assert_eq!(frames(&model), [(300., 350., 460., 100.)]);
}

// どのハンドルを動かしても、つかんだ辺や角だけが、渡した点に来る。反対側の辺や角は動かない。辺の中央のハンドルは、辺に沿った向きの値を使わない。最初の枠は、左が300、上が350、右が700、下が450である。
#[test]
fn each_handle_moves_only_its_own_side_or_corner() {
    let cases = [
        (
            ResizeHandle::TopLeft,
            (280., 330.),
            (280., 330., 420., 120.),
        ),
        (ResizeHandle::Top, (280., 330.), (300., 330., 400., 120.)),
        (
            ResizeHandle::TopRight,
            (720., 330.),
            (300., 330., 420., 120.),
        ),
        (ResizeHandle::Right, (720., 330.), (300., 350., 420., 100.)),
        (
            ResizeHandle::BottomRight,
            (720., 480.),
            (300., 350., 420., 130.),
        ),
        (ResizeHandle::Bottom, (720., 480.), (300., 350., 400., 130.)),
        (
            ResizeHandle::BottomLeft,
            (280., 480.),
            (280., 350., 420., 130.),
        ),
        (ResizeHandle::Left, (280., 480.), (280., 350., 420., 100.)),
    ];

    for (handle, to, expected) in cases {
        let mut model = model_with_sheet();
        add_text(&mut model);

        resize(&mut model, handle, to.0, to.1);

        assert_eq!(frames(&model), [expected], "{handle:?}");
    }
}

// 幅も高さも、10pxより小さくならない。ハンドルを反対側の辺の向こうまで動かすと、大きさは10pxで止まり、反対側の辺や角は動かない。最初の枠は、左が300、上が350、右が700、下が450である。
#[test]
fn size_stops_at_10_pixels_and_the_opposite_side_stays() {
    let cases = [
        (ResizeHandle::TopLeft, (900., 900.), (690., 440., 10., 10.)),
        (ResizeHandle::Top, (900., 900.), (300., 440., 400., 10.)),
        (ResizeHandle::TopRight, (0., 900.), (300., 440., 10., 10.)),
        (ResizeHandle::Right, (0., 900.), (300., 350., 10., 100.)),
        (ResizeHandle::BottomRight, (0., 0.), (300., 350., 10., 10.)),
        (ResizeHandle::Bottom, (0., 0.), (300., 350., 400., 10.)),
        (ResizeHandle::BottomLeft, (900., 0.), (690., 350., 10., 10.)),
        (ResizeHandle::Left, (900., 0.), (690., 350., 10., 100.)),
    ];

    for (handle, to, expected) in cases {
        let mut model = model_with_sheet();
        add_text(&mut model);

        resize(&mut model, handle, to.0, to.1);

        assert_eq!(frames(&model), [expected], "{handle:?}");
    }
}

// 大きさは、ちょうど10pxにできる。11pxにも、できる。右の辺を、左の辺から10pxと11pxの所へ動かし、左の辺を、右の辺から10pxと11pxの所へ動かして確かめる。
#[test]
fn size_can_be_exactly_10_pixels() {
    let cases = [
        (ResizeHandle::Right, 310., (300., 350., 10., 100.)),
        (ResizeHandle::Right, 311., (300., 350., 11., 100.)),
        (ResizeHandle::Left, 690., (690., 350., 10., 100.)),
        (ResizeHandle::Left, 689., (689., 350., 11., 100.)),
    ];

    for (handle, x, expected) in cases {
        let mut model = model_with_sheet();
        add_text(&mut model);

        resize(&mut model, handle, x, 0.);

        assert_eq!(frames(&model), [expected], "{handle:?} to {x}");
    }
}

// 渡した点は、いちばん近い0.01ピクセルに丸められる。負の値も同じである。
#[test]
fn point_of_a_resize_is_rounded_to_the_nearest_hundredth() {
    let mut model = model_with_sheet();
    add_text(&mut model);

    resize(&mut model, ResizeHandle::BottomRight, 710.604, 460.396);
    assert_eq!(frames(&model), [(300., 350., 410.6, 110.4)]);

    resize(&mut model, ResizeHandle::TopLeft, 289.596, -0.606);
    assert_eq!(frames(&model), [(289.6, -0.61, 421., 461.01)]);
}

// 大きさが変わるのは、選択されているテキストオブジェクトだけである。ほかのオブジェクトの位置と大きさ、文字、重ね順、選択は変わらない。画像、テキストオブジェクト、テキストオブジェクトの順に足して、最後のテキストオブジェクトをリサイズする。
#[test]
fn only_the_selected_text_object_is_resized() {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("sample.png", 20, 10), 500., 400.);
    add_text(&mut model);
    let selected = add_text(&mut model);
    let image = images_of(&model)[0].clone();
    let ids: Vec<_> = model
        .sheet()
        .unwrap()
        .objects()
        .iter()
        .map(|object| object.id())
        .collect();

    resize(&mut model, ResizeHandle::TopLeft, 100., 200.);

    assert_eq!(
        frames(&model),
        [(300., 350., 400., 100.), (100., 200., 600., 250.)]
    );
    assert_eq!(images_of(&model), [image]);
    let texts = texts_of(&model);
    assert_eq!((texts[0].text(), texts[1].text()), ("テキスト", "テキスト"));
    assert_eq!(texts[1].font_size(), 32);
    let after: Vec<_> = model
        .sheet()
        .unwrap()
        .objects()
        .iter()
        .map(|object| object.id())
        .collect();
    assert_eq!(after, ids);
    assert_eq!(model.selection(), Selection::TextSelected(selected));
}

// 台紙の外へも、リサイズできる。左上が負の座標でもよく、台紙より大きくてもよい。台紙は、幅1000px、高さ800pxである。
#[test]
fn text_object_can_be_resized_beyond_the_sheet() {
    let mut model = model_with_sheet();
    add_text(&mut model);

    resize(&mut model, ResizeHandle::TopLeft, -500., -600.);
    resize(&mut model, ResizeHandle::BottomRight, 3000., 2000.);

    assert_eq!(frames(&model), [(-500., -600., 3500., 2600.)]);
}

// 整数で表せないほど遠い点を渡しても、値は一周せず、表せる端で止まる。左の辺を動かしたとき、幅がu32の上限で止まっても、右の辺は動かない。右の辺がi32の上限を超える所にあるテキストオブジェクトで確かめる。
#[test]
fn far_point_stops_at_the_limit_of_the_integers() {
    let mut model = model_with_sheet();
    add_text(&mut model);

    resize(&mut model, ResizeHandle::Right, f32::MAX, 0.);
    assert_eq!(
        frames(&model),
        [(300., 350., f64::from(i32::MAX) - 300., 100.)]
    );

    let mut model = model_with_sheet();
    add_text(&mut model);
    model
        .selected_mut()
        .unwrap()
        .handle(SelectedEvent::Dragged {
            x: f32::MAX,
            y: 350.,
        });
    assert_eq!(frames(&model), [(f64::from(i32::MAX), 350., 400., 100.)]);

    resize(&mut model, ResizeHandle::Left, f32::MIN, 0.);
    assert_eq!(
        frames(&model),
        [(f64::from(i32::MIN) + 400., 350., f64::from(u32::MAX), 100.)]
    );
}

// リサイズしたテキストオブジェクトは、新しい位置と大きさで保存される。保存の中身を読み解いて確かめる。
#[test]
fn resized_text_object_is_saved_at_its_new_size() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    resize(&mut model, ResizeHandle::TopLeft, 120., 80.);

    let read = read_zine(&saved(&mut model), MAX_SAVE_FILE_SIZE).unwrap();

    let text = read.objects()[0].as_text().unwrap();
    assert_eq!(
        (text.x(), text.y(), text.width(), text.height()),
        (120., 80., 580., 370.)
    );
}

// ハンドルは8つあり、枠の四隅と、四辺の中央にある。幅が401pxで高さが100pxの枠を、左上が(300, 350)になるように置いて確かめる。
#[test]
fn handles_are_on_the_corners_and_the_middles_of_the_sides() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    resize(&mut model, ResizeHandle::Right, 701., 0.);
    let text = &model.sheet().unwrap().objects()[0];
    let cases = [
        (ResizeHandle::TopLeft, (300., 350.)),
        (ResizeHandle::Top, (500.5, 350.)),
        (ResizeHandle::TopRight, (701., 350.)),
        (ResizeHandle::Right, (701., 400.)),
        (ResizeHandle::BottomRight, (701., 450.)),
        (ResizeHandle::Bottom, (500.5, 450.)),
        (ResizeHandle::BottomLeft, (300., 450.)),
        (ResizeHandle::Left, (300., 400.)),
    ];

    assert_eq!(ResizeHandle::ALL.len(), cases.len());
    for (handle, point) in cases {
        assert!(ResizeHandle::ALL.contains(&handle), "{handle:?}");
        assert_eq!(text.handle_point(handle), point, "{handle:?}");
    }
}
