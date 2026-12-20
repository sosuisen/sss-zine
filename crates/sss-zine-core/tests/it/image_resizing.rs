use sss_zine_core::{Event, ImageSelectedEvent, Model, ObjectGeometry, ResizeHandle};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, read_zine};

use super::images::{drop_at, images_of, model_with_sheet, png};
use super::saving::{entry, saved};

fn model_with_image() -> Model {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("sample.png", 200, 100), 500., 400.);
    model
}

fn resize(model: &mut Model, handle: ResizeHandle, to: (f32, f32), ratio: (f64, f64)) {
    let fixed = fixed_of(model, handle);
    model
        .selected_image_mut()
        .expect("an image is selected")
        .handle(ImageSelectedEvent::Resized {
            handle,
            x: to.0,
            y: to.1,
            ratio,
            fixed,
        });
}

fn frames(model: &Model) -> Vec<(f64, f64, f64, f64)> {
    images_of(model)
        .iter()
        .map(|image| (image.x(), image.y(), image.width(), image.height()))
        .collect()
}

fn model_with_image_off_center() -> Model {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("sample.png", 200, 100), 300., 200.);
    model
}

// 比を保つリサイズで、画像の辺のハンドルは、つかんだ辺をポインターに合わせ、もう一方の向きを比で変えて、枠の中心の線の両側へ同じだけ伸び縮みさせる。向かいの辺は動かない。最初の画像は、台紙の中央から外れた、左が200、上が150、右が400、下が250の画像で、比は2対1である。
#[test]
fn side_handle_of_an_image_keeps_the_ratio_around_the_center_line() {
    let cases = [
        (ResizeHandle::Top, (999., 130.), (180., 130., 240., 120.)),
        (ResizeHandle::Right, (440., 999.), (200., 140., 240., 120.)),
        (ResizeHandle::Bottom, (999., 270.), (180., 150., 240., 120.)),
        (ResizeHandle::Left, (160., 999.), (160., 140., 240., 120.)),
        (ResizeHandle::Right, (300., 0.), (200., 175., 100., 50.)),
    ];

    for (handle, to, expected) in cases {
        let mut model = model_with_image_off_center();
        assert_eq!(frames(&model), [(200., 150., 200., 100.)]);

        resize(&mut model, handle, to, (200., 100.));

        assert_eq!(frames(&model), [expected], "{handle:?} to {to:?}");
    }
}

// 比を保つリサイズで、辺のハンドルで縮めるとき、短いほうの辺が10pxで止まり、長いほうの辺は比を保つ。向かいの辺は動かず、枠の中心の線も動かない。比が2対1なら20px×10px、1対3なら10px×30pxで止まる。最初の画像は、左が200、上が150、右が400、下が250である。
#[test]
fn side_handle_stops_when_the_shorter_side_reaches_10_pixels() {
    let cases = [
        (
            ResizeHandle::Right,
            (0., 0.),
            (200., 100.),
            (200., 195., 20., 10.),
        ),
        (
            ResizeHandle::Top,
            (0., 900.),
            (200., 100.),
            (290., 240., 20., 10.),
        ),
        (
            ResizeHandle::Left,
            (999., 0.),
            (100., 300.),
            (390., 185., 10., 30.),
        ),
        (
            ResizeHandle::Bottom,
            (0., 0.),
            (100., 300.),
            (295., 150., 10., 30.),
        ),
    ];

    for (handle, to, ratio, expected) in cases {
        let mut model = model_with_image_off_center();

        resize(&mut model, handle, to, ratio);

        assert_eq!(frames(&model), [expected], "{handle:?} with {ratio:?}");
    }
}

// 画像の角のハンドルは、縦横の比を保つ。幅と高さのうち、元の大きさからの伸びの割合が大きいほうに合わせる。つかんだ角の反対の角は動かない。最初の画像は、左が400、上が350、右が600、下が450で、比は2対1である。
#[test]
fn corner_handle_of_an_image_keeps_the_ratio_and_follows_the_larger_change() {
    let cases = [
        (
            ResizeHandle::BottomRight,
            (700., 460.),
            (400., 350., 300., 150.),
        ),
        (
            ResizeHandle::BottomRight,
            (620., 600.),
            (400., 350., 500., 250.),
        ),
        (
            ResizeHandle::TopLeft,
            (300., 340.),
            (300., 300., 300., 150.),
        ),
        (
            ResizeHandle::TopRight,
            (700., 340.),
            (400., 300., 300., 150.),
        ),
        (
            ResizeHandle::BottomLeft,
            (380., 600.),
            (100., 350., 500., 250.),
        ),
    ];

    for (handle, to, expected) in cases {
        let mut model = model_with_image();

        resize(&mut model, handle, to, (200., 100.));

        assert_eq!(frames(&model), [expected], "{handle:?} to {to:?}");
    }
}

// 角のハンドルで縮めるとき、縦横の比を保ったまま、短いほうの辺が10pxで止まる。つかんだ角の反対の角は動かない。比が2対1なら20px×10px、1対3なら10px×30pxで止まる。最初の画像は、左が400、上が350、右が600、下が450である。
#[test]
fn corner_handle_stops_when_the_shorter_side_reaches_10_pixels() {
    let cases = [
        (
            ResizeHandle::BottomRight,
            (0., 0.),
            (200., 100.),
            (400., 350., 20., 10.),
        ),
        (
            ResizeHandle::TopLeft,
            (900., 900.),
            (200., 100.),
            (580., 440., 20., 10.),
        ),
        (
            ResizeHandle::BottomLeft,
            (900., 0.),
            (100., 300.),
            (590., 350., 10., 30.),
        ),
        (
            ResizeHandle::TopRight,
            (0., 900.),
            (100., 300.),
            (400., 420., 10., 30.),
        ),
    ];

    for (handle, to, ratio, expected) in cases {
        let mut model = model_with_image();

        resize(&mut model, handle, to, ratio);

        assert_eq!(frames(&model), [expected], "{handle:?} {ratio:?}");
    }
}

// 短いほうの辺が10pxより短い画像は、角のハンドルをつかんだまま動かさなければ、大きさが変わらない。縮める限りは、ドラッグを始めたときの大きさより大きくならない。100px×5pxの画像で確かめる。
#[test]
fn corner_handle_of_a_thin_image_does_not_jump_when_grabbed() {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("sample.png", 100, 5), 500., 400.);
    let [(x, y, width, height)] = frames(&model)[..] else {
        panic!("one image is on the sheet");
    };
    let corner = ((x + width) as f32, (y + height) as f32);

    resize(&mut model, ResizeHandle::BottomRight, corner, (100., 5.));
    assert_eq!(frames(&model), [(x, y, 100., 5.)]);

    resize(&mut model, ResizeHandle::BottomRight, (0., 0.), (100., 5.));
    assert_eq!(frames(&model), [(x, y, 100., 5.)]);
}

// 短いほうの辺が10pxより短い画像は、比を保つリサイズで辺のハンドルをつかんだまま動かさなければ、大きさが変わらない。縮める向きに引いても、ドラッグを始めたときの大きさより大きくならない。台紙の中央から外れた100px×5pxの画像の、右と下のハンドルで確かめる。
#[test]
fn side_handle_of_a_thin_image_does_not_jump_when_grabbed() {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("sample.png", 100, 5), 300., 200.);
    let [frame @ (x, y, width, height)] = frames(&model)[..] else {
        panic!("one image is on the sheet");
    };
    let cases = [
        (
            ResizeHandle::Right,
            ((x + width) as f32, (y + height / 2.) as f32),
        ),
        (
            ResizeHandle::Bottom,
            ((x + width / 2.) as f32, (y + height) as f32),
        ),
    ];

    for (handle, grabbed) in cases {
        resize(&mut model, handle, grabbed, (100., 5.));
        assert_eq!(frames(&model), [frame], "{handle:?} grabbed");

        resize(&mut model, handle, (0., 0.), (100., 5.));
        assert_eq!(frames(&model), [frame], "{handle:?} pulled in");
    }
}

// リサイズした画像は、新しい位置と大きさで保存される。保存するPNGの画素は、元の200px×100pxのままである。読み解いた画像も、元の画素を持つ。
#[test]
fn resized_image_is_saved_at_its_new_size_with_the_original_pixels() {
    let mut model = model_with_image();
    let pixels = images_of(&model)[0].pixels().clone();
    resize_freely(&mut model, ResizeHandle::Right, (700., 0.));

    let bytes = saved(&mut model);

    let png = image::load_from_memory(&entry(&bytes, "images/1.png")).unwrap();
    assert_eq!((png.width(), png.height()), (200, 100));
    let read = read_zine(&bytes, MAX_SAVE_FILE_SIZE).unwrap();
    let image = read.objects()[0].as_image().unwrap();
    assert_eq!(
        (image.x(), image.y(), image.width(), image.height()),
        (400., 350., 300., 100.)
    );
    assert_eq!(image.pixels(), &pixels);
}

// 角のハンドルが保つ比は、イベントが運ぶ比である。今の画像の幅と高さの比ではない。200px×100pxの画像を、1対1の比で広げる。
#[test]
fn corner_handle_keeps_the_ratio_that_the_event_carries() {
    let mut model = model_with_image();

    resize(
        &mut model,
        ResizeHandle::BottomRight,
        (700., 460.),
        (100., 100.),
    );

    assert_eq!(frames(&model), [(400., 350., 300., 300.)]);
}

// 角のハンドルでは、渡した点を0.01ピクセルに丸めてから、比を保った幅と高さを決め、それぞれを0.01ピクセルに丸める。比が3対2で、右の辺を700.704へ動かすと、幅は300.7px、高さは200.4666…pxを丸めた200.47pxになる。
#[test]
fn size_kept_in_ratio_is_rounded_to_hundredths() {
    let mut model = model_with_image();

    resize(
        &mut model,
        ResizeHandle::BottomRight,
        (700.704, 0.),
        (3., 2.),
    );

    assert_eq!(frames(&model), [(400., 350., 300.7, 200.47)]);
}

// 整数で表せないほど遠い点へ角のハンドルを動かしても、値は一周せず、表せる端で止まる。
#[test]
fn far_point_of_a_corner_handle_stops_at_the_limit_of_the_integers() {
    let mut model = model_with_image();

    resize(
        &mut model,
        ResizeHandle::TopLeft,
        (f32::MIN, f32::MIN),
        (200., 100.),
    );

    assert_eq!(
        frames(&model),
        [(
            f64::from(i32::MIN),
            f64::from(i32::MIN),
            f64::from(u32::MAX),
            2_147_484_098.,
        )]
    );
}

// 大きさが変わるのは、選択されている画像だけである。ほかの画像とテキストオブジェクトは変わらない。選択も変わらない。
#[test]
fn only_the_selected_image_is_resized() {
    let mut model = model_with_sheet();
    model.handle(Event::AddTextPressed);
    drop_at(&mut model, &png("first.png", 20, 10), 100., 100.);
    drop_at(&mut model, &png("second.png", 200, 100), 500., 400.);
    let before = model.sheet().unwrap().objects()[..2].to_vec();
    let selection = model.selection();

    resize_freely(&mut model, ResizeHandle::Right, (700., 0.));

    assert_eq!(model.sheet().unwrap().objects()[..2], before);
    assert_eq!(frames(&model)[1], (400., 350., 300., 100.));
    assert_eq!(model.selection(), selection);
}

// 画像のリサイズは、描き手の操作である。保存の失敗の表示は消える。
#[test]
fn resizing_an_image_forgets_a_failed_save() {
    let mut model = model_with_image();
    super::saving::written(&mut model, false);
    assert!(model.has_save_failed());

    resize(&mut model, ResizeHandle::Right, (700., 0.), (200., 100.));

    assert!(!model.has_save_failed());
}

// 比の幅が0のリサイズのイベントが届くと、panicする。画面は、ドラッグを始めたときの画像の大きさを送るので、0は送らない。
#[test]
#[should_panic]
fn resize_with_a_ratio_of_zero_width_panics() {
    let mut model = model_with_image();

    resize(&mut model, ResizeHandle::Right, (700., 0.), (0., 100.));
}

// 比の高さが0のリサイズのイベントが届くと、panicする。
#[test]
#[should_panic]
fn resize_with_a_ratio_of_zero_height_panics() {
    let mut model = model_with_image();

    resize(&mut model, ResizeHandle::Right, (700., 0.), (200., 0.));
}

// 比の幅か高さが1より小さいリサイズのイベントが届くと、panicする。枠の幅と高さは1px以上なので、画面は1より小さい値を送らない。
#[test]
#[should_panic]
fn resize_with_a_ratio_below_1_panics() {
    let mut model = model_with_image();

    resize(
        &mut model,
        ResizeHandle::BottomRight,
        (0., 0.),
        (0.99, 100.),
    );
}

pub(super) fn fixed_of(model: &Model, handle: ResizeHandle) -> (f64, f64) {
    model
        .selected_object()
        .expect("an object is selected")
        .fixed_point(handle)
}

fn resize_freely(model: &mut Model, handle: ResizeHandle, to: (f32, f32)) {
    let fixed = fixed_of(model, handle);
    model
        .selected_image_mut()
        .expect("an image is selected")
        .handle(ImageSelectedEvent::ResizedFreely {
            handle,
            x: to.0,
            y: to.1,
            fixed,
        });
}

// 比を保たないリサイズでは、画像の角のハンドルは、つかんだ角を、届いた点へ動かす。幅と高さは、それぞれ変わる。つかんだ角の反対の角は動かない。最初の画像は、左が400、上が350、右が600、下が450である。
#[test]
fn corner_handle_of_an_image_follows_the_point_when_the_resize_is_free() {
    let cases = [
        (
            ResizeHandle::BottomRight,
            (700., 460.),
            (400., 350., 300., 110.),
        ),
        (
            ResizeHandle::TopLeft,
            (300., 340.),
            (300., 340., 300., 110.),
        ),
        (
            ResizeHandle::TopRight,
            (620., 200.),
            (400., 200., 220., 250.),
        ),
        (
            ResizeHandle::BottomLeft,
            (380., 600.),
            (380., 350., 220., 250.),
        ),
    ];

    for (handle, to, expected) in cases {
        let mut model = model_with_image();

        resize_freely(&mut model, handle, to);

        assert_eq!(frames(&model), [expected], "{handle:?}");
    }
}

// 比を保たないリサイズでも、幅と高さは、それぞれ10pxで止まる。つかんだ角の反対の角は動かない。最初の画像は、左が400、上が350、右が600、下が450である。
#[test]
fn free_resize_stops_the_width_and_the_height_at_10_pixels() {
    let cases = [
        (ResizeHandle::BottomRight, (0., 0.), (400., 350., 10., 10.)),
        (ResizeHandle::TopLeft, (900., 900.), (590., 440., 10., 10.)),
        (
            ResizeHandle::BottomRight,
            (700., 0.),
            (400., 350., 300., 10.),
        ),
    ];

    for (handle, to, expected) in cases {
        let mut model = model_with_image();

        resize_freely(&mut model, handle, to);

        assert_eq!(frames(&model), [expected], "{handle:?} to {to:?}");
    }
}

// 比を保たない画像のリサイズも、描き手の操作である。保存の失敗の表示は消える。
#[test]
fn resizing_an_image_freely_forgets_a_failed_save() {
    let mut model = model_with_image();
    super::saving::written(&mut model, false);
    assert!(model.has_save_failed());

    resize_freely(&mut model, ResizeHandle::BottomRight, (700., 500.));

    assert!(!model.has_save_failed());
}

// 比を保たないリサイズでも、画像の辺のハンドルは、その向きだけ伸び縮みする。使わない向きの値は、無視される。最初の画像は、左が400、上が350、右が600、下が450である。
#[test]
fn side_handle_of_an_image_stretches_only_its_own_direction_when_the_resize_is_free() {
    let cases = [
        (ResizeHandle::Top, (999., 330.), (400., 330., 200., 120.)),
        (ResizeHandle::Right, (640., 999.), (400., 350., 240., 100.)),
        (ResizeHandle::Bottom, (999., 480.), (400., 350., 200., 130.)),
        (ResizeHandle::Left, (380., 999.), (380., 350., 220., 100.)),
    ];

    for (handle, to, expected) in cases {
        let mut model = model_with_image();

        resize_freely(&mut model, handle, to);

        assert_eq!(frames(&model), [expected], "{handle:?}");
    }
}
