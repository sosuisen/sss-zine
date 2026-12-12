use std::{
    fs,
    path::{Path, PathBuf},
};

use image::{ImageFormat, RgbImage, RgbaImage};
use sss_zine_core::{Event, Model, Selection, SheetSize, sheet_point};
use tempfile::TempDir;

pub(super) fn model_with_sheet(settings_dir: &Path) -> Model {
    let mut model = Model::new(settings_dir);
    model.handle(Event::CreateSheet(SheetSize::new(1000, 800).unwrap()));
    model
}

fn image_file(dir: &Path, name: &str, format: ImageFormat, width: u32, height: u32) -> PathBuf {
    let path = dir.join(name);
    RgbImage::new(width, height)
        .save_with_format(&path, format)
        .unwrap();
    path
}

pub(super) fn png(dir: &Path, name: &str, width: u32, height: u32) -> PathBuf {
    image_file(dir, name, ImageFormat::Png, width, height)
}

pub(super) fn drop_at(model: &mut Model, path: &Path, x: f32, y: f32) {
    model.handle(Event::DropFiles {
        paths: vec![path.to_path_buf()],
        at: Some((x, y)),
    });
}

// 台紙を作った直後は、画像はなく、何も選択されていない。
#[test]
fn new_sheet_has_no_image_and_no_selection() {
    let dir = TempDir::new().unwrap();

    let model = model_with_sheet(dir.path());

    assert!(model.sheet().unwrap().images().is_empty());
    assert_eq!(model.selection(), Selection::NoSelection);
}

// PNGのファイルを1枚落とすと、その画像が、元のピクセルの大きさで台紙に追加される。
#[test]
fn dropped_png_file_is_added_at_its_pixel_size() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let file = png(dir.path(), "sample.png", 200, 100);

    drop_at(&mut model, &file, 500., 400.);

    let images = model.sheet().unwrap().images();
    assert_eq!(images.len(), 1);
    assert_eq!(images[0].path(), file);
    assert_eq!((images[0].width(), images[0].height()), (200, 100));
}

// 画像は、ファイル名を答える。フォルダーの部分は含まない。
#[test]
fn image_tells_its_file_name() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let file = png(dir.path(), "sample.png", 20, 10);

    drop_at(&mut model, &file, 500., 400.);

    assert_eq!(model.sheet().unwrap().images()[0].file_name(), "sample.png");
}

// JPEGのファイルも、同じように追加される。
#[test]
fn dropped_jpeg_file_is_added_at_its_pixel_size() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let file = image_file(dir.path(), "sample.jpg", ImageFormat::Jpeg, 64, 48);

    drop_at(&mut model, &file, 500., 400.);

    let images = model.sheet().unwrap().images();
    assert_eq!(images.len(), 1);
    assert_eq!((images[0].width(), images[0].height()), (64, 48));
}

// 落とした画像は、デコードした画素を持つ。画素は、左上から右へ、行ごとに並ぶ。1つの点は、赤、緑、青、不透明度の4バイトである。不透明度は、色に掛けられていない。
#[test]
fn image_holds_its_decoded_pixels() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let file = dir.path().join("sample.png");
    let pixels = [
        255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 0, 10, 20, 30, 255,
    ];
    RgbaImage::from_raw(2, 2, pixels.to_vec())
        .unwrap()
        .save(&file)
        .unwrap();

    drop_at(&mut model, &file, 500., 400.);

    let images = model.sheet().unwrap().images();
    assert_eq!(images[0].pixels()[..], pixels);
}

// 不透明度のないJPEGの画像は、すべての点が不透明な画素になる。
#[test]
fn pixels_of_a_jpeg_image_are_opaque() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let file = image_file(dir.path(), "sample.jpg", ImageFormat::Jpeg, 3, 2);

    drop_at(&mut model, &file, 500., 400.);

    let pixels = model.sheet().unwrap().images()[0].pixels();
    assert_eq!(pixels.len(), 3 * 2 * 4);
    assert!(pixels.chunks(4).all(|pixel| pixel[3] == 255));
}

// 途中で切れたPNGのファイルを落としても、何も追加されない。
#[test]
fn dropping_a_truncated_png_file_does_nothing() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let whole = fs::read(png(dir.path(), "whole.png", 200, 100)).unwrap();
    let file = dir.path().join("sample.png");
    fs::write(&file, &whole[..whole.len() / 2]).unwrap();

    drop_at(&mut model, &file, 500., 400.);

    assert!(model.sheet().unwrap().images().is_empty());
}

// 画像の中心が、落とした位置に来る。200px×100pxの画像を(500, 400)に落とすと、左上は(400, 350)である。
#[test]
fn center_of_the_image_comes_to_the_drop_point() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let file = png(dir.path(), "sample.png", 200, 100);

    drop_at(&mut model, &file, 500., 400.);

    let image = &model.sheet().unwrap().images()[0];
    assert_eq!((image.x(), image.y()), (400, 350));
}

// 台紙の端の近くに落とした画像は、台紙の外にはみ出す。左上の座標は、負になることがある。
#[test]
fn image_dropped_near_the_edge_sticks_out_of_the_sheet() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let file = png(dir.path(), "sample.png", 200, 100);

    drop_at(&mut model, &file, 10., 790.);

    let image = &model.sheet().unwrap().images()[0];
    assert_eq!((image.x(), image.y()), (-90, 740));
}

// 位置は、台紙のピクセルの整数である。端数は四捨五入される。3px×5pxの画像を(10.2, 10.2)に落とすと、左上は(8.7, 7.7)から(9, 8)になる。(10.7, 10.7)に落とすと、(9.2, 8.2)から(9, 8)になる。
#[test]
fn position_of_the_image_is_rounded_to_whole_pixels() {
    let dir = TempDir::new().unwrap();
    let file = png(dir.path(), "sample.png", 3, 5);

    for point in [10.2, 10.7] {
        let mut model = model_with_sheet(dir.path());

        drop_at(&mut model, &file, point, point);

        let image = &model.sheet().unwrap().images()[0];
        assert_eq!((image.x(), image.y()), (9, 8), "dropped at {point}");
    }
}

// 台紙の外に落とした画像は、台紙の中央に置かれる。
#[test]
fn image_dropped_outside_the_sheet_is_placed_at_the_center() {
    let dir = TempDir::new().unwrap();
    let file = png(dir.path(), "sample.png", 200, 100);

    for outside in [(-1., 400.), (1001., 400.), (500., -1.), (500., 801.)] {
        let mut model = model_with_sheet(dir.path());

        drop_at(&mut model, &file, outside.0, outside.1);

        let image = &model.sheet().unwrap().images()[0];
        assert_eq!((image.x(), image.y()), (400, 350), "{outside:?}");
    }
}

// 台紙の辺の上は、台紙の中である。角に落とした画像は、中心が角に来る。
#[test]
fn edge_of_the_sheet_is_inside_the_sheet() {
    let dir = TempDir::new().unwrap();
    let file = png(dir.path(), "sample.png", 200, 100);

    for (corner, expected) in [((0., 0.), (-100, -50)), ((1000., 800.), (900, 750))] {
        let mut model = model_with_sheet(dir.path());

        drop_at(&mut model, &file, corner.0, corner.1);

        let image = &model.sheet().unwrap().images()[0];
        assert_eq!((image.x(), image.y()), expected, "{corner:?}");
    }
}

// 落とした位置が分からないときも、画像は台紙の中央に置かれる。台紙が表示されていないときに起きる。
#[test]
fn image_dropped_at_an_unknown_point_is_placed_at_the_center() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let file = png(dir.path(), "sample.png", 200, 100);

    model.handle(Event::DropFiles {
        paths: vec![file],
        at: None,
    });

    let image = &model.sheet().unwrap().images()[0];
    assert_eq!((image.x(), image.y()), (400, 350));
}

// 追加された画像は、選択される。
#[test]
fn added_image_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let file = png(dir.path(), "sample.png", 200, 100);

    drop_at(&mut model, &file, 500., 400.);

    let id = model.sheet().unwrap().images()[0].id();
    assert_eq!(model.selection(), Selection::ImageSelected(id));
}

// 2枚目の画像は、1枚目の上に重なる順で追加され、選択は2枚目に替わる。2枚のIDは違う。
#[test]
fn second_image_is_added_above_the_first_and_selected() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let first = png(dir.path(), "first.png", 200, 100);
    let second = png(dir.path(), "second.png", 30, 40);

    drop_at(&mut model, &first, 500., 400.);
    drop_at(&mut model, &second, 100., 100.);

    let images = model.sheet().unwrap().images();
    assert_eq!(images.len(), 2);
    assert_eq!(images[0].path(), first);
    assert_eq!(images[1].path(), second);
    assert_ne!(images[0].id(), images[1].id());
    assert_eq!(model.selection(), Selection::ImageSelected(images[1].id()));
}

// 同じファイルを2回落とすと、画像は2つ追加される。
#[test]
fn same_file_dropped_twice_makes_two_images() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let file = png(dir.path(), "sample.png", 200, 100);

    drop_at(&mut model, &file, 500., 400.);
    drop_at(&mut model, &file, 500., 400.);

    let images = model.sheet().unwrap().images();
    assert_eq!(images.len(), 2);
    assert_ne!(images[0].id(), images[1].id());
}

// 複数のファイルを一度に落としても、何も追加されず、選択も変わらない。
#[test]
fn dropping_several_files_at_once_does_nothing() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let first = png(dir.path(), "first.png", 200, 100);
    let second = png(dir.path(), "second.png", 30, 40);
    drop_at(&mut model, &first, 500., 400.);
    let selection = model.selection();

    model.handle(Event::DropFiles {
        paths: vec![first, second],
        at: Some((500., 400.)),
    });

    assert_eq!(model.sheet().unwrap().images().len(), 1);
    assert_eq!(model.selection(), selection);
}

// PNGでもJPEGでもないファイルを落としても、何も追加されず、選択も変わらない。GIF、テキスト、空のファイル、存在しないファイルで確かめる。
#[test]
fn dropping_a_file_that_is_not_png_or_jpeg_does_nothing() {
    let dir = TempDir::new().unwrap();
    let gif = dir.path().join("sample.gif");
    fs::write(&gif, b"GIF89a\x10\x00\x10\x00\x00\x00\x00;").unwrap();
    let text = dir.path().join("sample.txt");
    fs::write(&text, "sample").unwrap();
    let empty = dir.path().join("empty.png");
    fs::write(&empty, "").unwrap();
    let missing = dir.path().join("missing.png");

    for file in [gif, text, empty, missing] {
        let mut model = model_with_sheet(dir.path());

        drop_at(&mut model, &file, 500., 400.);

        assert!(model.sheet().unwrap().images().is_empty(), "{file:?}");
        assert_eq!(model.selection(), Selection::NoSelection, "{file:?}");
    }
}

// 形式は、拡張子ではなく、ファイルの中身で決まる。中身がPNGなら、拡張子が違っても追加される。
#[test]
fn format_is_decided_by_the_content_of_the_file() {
    let dir = TempDir::new().unwrap();
    let mut model = model_with_sheet(dir.path());
    let file = png(dir.path(), "sample.dat", 20, 10);

    drop_at(&mut model, &file, 500., 400.);

    assert_eq!(model.sheet().unwrap().images().len(), 1);
}

// 台紙が作られる前にファイルを落とすイベントが届くと、panicする。
#[test]
#[should_panic]
fn drop_files_event_panics_before_the_sheet_is_made() {
    let dir = TempDir::new().unwrap();
    let file = png(dir.path(), "sample.png", 20, 10);
    let mut model = Model::new(dir.path());

    drop_at(&mut model, &file, 0., 0.);
}

// 画面の点は、台紙の左上の位置と倍率で、台紙の点に直される。台紙の左上が(100, 50)で倍率が50%のとき、画面の(300, 150)は台紙の(400, 200)である。
#[test]
fn point_on_the_screen_is_turned_into_a_point_on_the_sheet() {
    assert_eq!(
        sheet_point((300., 150.), (100., 50.), 0.5),
        Some((400., 200.))
    );
}

// 台紙の左上より左や上の点は、負の座標になる。
#[test]
fn point_left_of_the_sheet_has_a_negative_coordinate() {
    assert_eq!(sheet_point((90., 40.), (100., 50.), 1.), Some((-10., -10.)));
}

// 倍率が0のとき、台紙は表示されていないので、台紙の点は決まらない。
#[test]
fn point_on_the_sheet_is_unknown_when_the_scale_is_zero() {
    assert_eq!(sheet_point((300., 150.), (100., 50.), 0.), None);
}
