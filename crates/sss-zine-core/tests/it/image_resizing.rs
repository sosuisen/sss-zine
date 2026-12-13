use sss_zine_core::{ImageSelectedEvent, MAX_SAVE_FILE_SIZE, Model, ResizeHandle, read_zine};

use super::images::{drop_at, images_of, model_with_sheet, png};
use super::saving::{entry, saved};

fn model_with_image() -> Model {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("sample.png", 200, 100), 500., 400.);
    model
}

fn resize(model: &mut Model, handle: ResizeHandle, to: (f32, f32), ratio: (u32, u32)) {
    model
        .selected_image_mut()
        .expect("an image is selected")
        .handle(ImageSelectedEvent::Resized {
            handle,
            x: to.0,
            y: to.1,
            ratio,
        });
}

fn frames(model: &Model) -> Vec<(i32, i32, u32, u32)> {
    images_of(model)
        .iter()
        .map(|image| (image.x(), image.y(), image.width(), image.height()))
        .collect()
}

// 画像の辺のハンドルは、その向きだけ伸び縮みする。縦横の比は保たない。反対側の辺は動かない。最初の画像は、左が400、上が350、右が600、下が450である。
#[test]
fn side_handle_of_an_image_stretches_only_its_own_direction() {
    let cases = [
        (ResizeHandle::Top, (999., 330.), (400, 330, 200, 120)),
        (ResizeHandle::Right, (640., 999.), (400, 350, 240, 100)),
        (ResizeHandle::Bottom, (999., 480.), (400, 350, 200, 130)),
        (ResizeHandle::Left, (380., 999.), (380, 350, 220, 100)),
    ];

    for (handle, to, expected) in cases {
        let mut model = model_with_image();
        assert_eq!(frames(&model), [(400, 350, 200, 100)]);

        resize(&mut model, handle, to, (200, 100));

        assert_eq!(frames(&model), [expected], "{handle:?}");
    }
}

// 画像の角のハンドルは、縦横の比を保つ。幅と高さのうち、元の大きさからの伸びの割合が大きいほうに合わせる。つかんだ角の反対の角は動かない。最初の画像は、左が400、上が350、右が600、下が450で、比は2対1である。
#[test]
fn corner_handle_of_an_image_keeps_the_ratio_and_follows_the_larger_change() {
    let cases = [
        (
            ResizeHandle::BottomRight,
            (700., 460.),
            (400, 350, 300, 150),
        ),
        (
            ResizeHandle::BottomRight,
            (620., 600.),
            (400, 350, 500, 250),
        ),
        (ResizeHandle::TopLeft, (300., 340.), (300, 300, 300, 150)),
        (ResizeHandle::TopRight, (700., 340.), (400, 300, 300, 150)),
        (ResizeHandle::BottomLeft, (380., 600.), (100, 350, 500, 250)),
    ];

    for (handle, to, expected) in cases {
        let mut model = model_with_image();

        resize(&mut model, handle, to, (200, 100));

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
            (200, 100),
            (400, 350, 20, 10),
        ),
        (
            ResizeHandle::TopLeft,
            (900., 900.),
            (200, 100),
            (580, 440, 20, 10),
        ),
        (
            ResizeHandle::BottomLeft,
            (900., 0.),
            (100, 300),
            (590, 350, 10, 30),
        ),
        (
            ResizeHandle::TopRight,
            (0., 900.),
            (100, 300),
            (400, 420, 10, 30),
        ),
    ];

    for (handle, to, ratio, expected) in cases {
        let mut model = model_with_image();

        resize(&mut model, handle, to, ratio);

        assert_eq!(frames(&model), [expected], "{handle:?} {ratio:?}");
    }
}

// リサイズした画像は、新しい位置と大きさで保存される。保存するPNGの画素は、元の200px×100pxのままである。読み解いた画像も、元の画素を持つ。
#[test]
fn resized_image_is_saved_at_its_new_size_with_the_original_pixels() {
    let mut model = model_with_image();
    let pixels = images_of(&model)[0].pixels().clone();
    resize(&mut model, ResizeHandle::Right, (700., 0.), (200, 100));

    let bytes = saved(&mut model);

    let png = image::load_from_memory(&entry(&bytes, "images/1.png")).unwrap();
    assert_eq!((png.width(), png.height()), (200, 100));
    let read = read_zine(&bytes, MAX_SAVE_FILE_SIZE).unwrap();
    let image = read.objects()[0].as_image().unwrap();
    assert_eq!(
        (image.x(), image.y(), image.width(), image.height()),
        (400, 350, 300, 100)
    );
    assert_eq!(image.pixels(), &pixels);
}
