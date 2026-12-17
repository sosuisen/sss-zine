use serde_json::{Value, json};
use sss_zine_core::{Event, ImageSelectedEvent, Model, ResizeHandle, SelectedEvent};

use super::drawing_file::open;
use super::image_resizing::fixed_of;
use super::images::model_with_sheet;
use super::reading::file_of;
use super::saving::{manifest, saved};

fn file_with(image: (Value, Value, Value, Value)) -> Vec<u8> {
    file_of(&json!({
        "version": 1,
        "sheet": { "width": 1200, "height": 1600 },
        "objects": [{
            "type": "image",
            "x": image.0, "y": image.1, "width": image.2, "height": image.3,
            "file": "images/1.png",
            "name": "sample.png"
        }]
    }))
}

fn opened(image: (Value, Value, Value, Value)) -> Model {
    let mut model = model_with_sheet();
    open(&mut model, file_with(image));
    model
}

// 位置と大きさに小数があるオブジェクトを保存すると、小数2桁までの数で書かれる。小数の部分が0の値は、整数の形で書かれる。
#[test]
fn place_and_size_are_written_with_decimals_only_when_they_have_them() {
    let mut model = opened((json!(87.27), json!(-0.5), json!(100), json!(33.3)));

    let objects = manifest(&saved(&mut model))["objects"].clone();

    let image = &objects[0];
    assert_eq!(
        (&image["x"], &image["y"], &image["width"], &image["height"]),
        (&json!(87.27), &json!(-0.5), &json!(100), &json!(33.3))
    );
    assert!(image["width"].is_u64());
}

fn frame(model: &Model) -> (f64, f64, f64, f64) {
    let object = &model.sheet().unwrap().objects()[0];
    (object.x(), object.y(), object.width(), object.height())
}

fn selected(image: (Value, Value, Value, Value)) -> Model {
    let mut model = opened(image);
    let id = model.sheet().unwrap().objects()[0].id();
    model.handle(Event::ObjectClicked(id));
    model
}

fn resize(model: &mut Model, event: ImageSelectedEvent) {
    model.selected_image_mut().unwrap().handle(event);
}

// ハンドルを、ピクセルの途中の点へ引くと、新しい幅と高さは、0.01ピクセルに丸めた値になる。反対の辺は動かない。位置に小数があっても、同じである。
#[test]
fn resized_frame_is_rounded_to_hundredths_and_keeps_the_opposite_side() {
    let cases = [
        (
            ResizeHandle::Right,
            (640.456, 0.),
            (400., 350., 240.46, 100.),
        ),
        (
            ResizeHandle::Left,
            (380.123, 0.),
            (380.12, 350., 219.88, 100.),
        ),
        (
            ResizeHandle::Bottom,
            (0., 480.004),
            (400., 350., 200., 130.),
        ),
        (ResizeHandle::Top, (0., 300.996), (400., 301., 200., 149.)),
    ];
    for (handle, (x, y), expected) in cases {
        let mut model = selected((json!(400), json!(350), json!(200), json!(100)));

        let fixed = fixed_of(&model, handle);
        resize(
            &mut model,
            ImageSelectedEvent::ResizedFreely {
                handle,
                x,
                y,
                fixed,
            },
        );

        assert_eq!(frame(&model), expected, "{handle:?}");
    }

    let mut model = selected((json!(87.27), json!(-0.5), json!(100), json!(33.3)));
    let fixed = fixed_of(&model, ResizeHandle::TopLeft);
    resize(
        &mut model,
        ImageSelectedEvent::ResizedFreely {
            handle: ResizeHandle::TopLeft,
            x: 50.004,
            y: -20.333,
            fixed,
        },
    );
    assert_eq!(frame(&model), (50., -20.33, 137.27, 53.13));
}

// 比を保つ角のハンドルでは、幅と高さを、0.01ピクセルに丸める。整数に丸めないので、比が、よく保たれる。
#[test]
fn ratio_kept_resize_rounds_the_size_to_hundredths() {
    let mut model = selected((json!(400), json!(350), json!(200), json!(100)));

    let fixed = fixed_of(&model, ResizeHandle::BottomRight);
    resize(
        &mut model,
        ImageSelectedEvent::Resized {
            handle: ResizeHandle::BottomRight,
            x: 700.3,
            y: 0.,
            ratio: (200., 100.),
            fixed,
        },
    );

    assert_eq!(frame(&model), (400., 350., 300.3, 150.15));
}

// 本体をドラッグして動かすと、位置は1ピクセルずつ動き、小数の部分は変わらない。
#[test]
fn moved_object_keeps_the_fraction_of_its_place() {
    let mut model = selected((json!(87.27), json!(-0.5), json!(100), json!(33.3)));

    model
        .selected_mut()
        .unwrap()
        .handle(SelectedEvent::Dragged { x: 100.5, y: 10.2 });

    assert_eq!(frame(&model), (100.27, 10.5, 100., 33.3));
}

// 位置と大きさに小数があるオブジェクトを複製すると、複製は、同じ大きさで、ちょうど16ピクセル右と下に置かれる。
#[test]
fn duplicate_keeps_the_fractions_and_moves_by_16() {
    let mut model = selected((json!(87.27), json!(-0.5), json!(100.4), json!(33.3)));

    model.handle(Event::DuplicatePressed { random: 5 });

    let copy = &model.sheet().unwrap().objects()[1];
    assert_eq!(
        (copy.x(), copy.y(), copy.width(), copy.height()),
        (103.27, 15.5, 100.4, 33.3)
    );
}
