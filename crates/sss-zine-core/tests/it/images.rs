use std::path::PathBuf;

use image::{ImageFormat, RgbImage, RgbaImage};
use sss_zine_core::{Effect, Event, FileEffect, Model, Selection};
use sss_zine_document::{ImageObject, Object, SheetSize};

use super::support::encoded;

pub(super) struct ImageFile {
    pub(super) path: PathBuf,
    pub(super) bytes: Vec<u8>,
}

pub(super) fn model_with_sheet() -> Model {
    let mut model = Model::new(None);
    model.handle(Event::SheetSizeChosen(SheetSize::new(1000, 800).unwrap()));
    model
}

pub(super) fn file(name: &str, bytes: &[u8]) -> ImageFile {
    ImageFile {
        path: PathBuf::from(name),
        bytes: bytes.to_vec(),
    }
}

fn image_file(name: &str, format: ImageFormat, width: u32, height: u32) -> ImageFile {
    file(name, &encoded(RgbImage::new(width, height), format))
}

fn file_read(model: &mut Model, file: &ImageFile, at: Option<(f32, f32)>) -> Vec<Effect> {
    model.handle(Event::FileRead {
        path: file.path.clone(),
        at,
        bytes: Some(file.bytes.clone()),
    })
}

fn drop_file(model: &mut Model, file: &ImageFile, at: Option<(f32, f32)>) {
    let effects = model.handle(Event::FilesDropped {
        paths: vec![file.path.clone()],
        at,
    });
    let [Effect::File(FileEffect::ReadFileHead { size, .. })] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    let head = file.bytes[..file.bytes.len().min(*size as usize)].to_vec();
    let effects = model.handle(Event::FileHeadRead {
        path: file.path.clone(),
        at,
        bytes: Some(head),
    });
    assert_eq!(
        effects,
        [Effect::File(FileEffect::ReadFile {
            path: file.path.clone(),
            at
        })]
    );
    file_read(model, file, at);
}

pub(super) fn images_of(model: &Model) -> Vec<ImageObject> {
    model
        .sheet()
        .unwrap()
        .objects()
        .iter()
        .filter_map(Object::as_image)
        .cloned()
        .collect()
}

pub(super) fn png(name: &str, width: u32, height: u32) -> ImageFile {
    image_file(name, ImageFormat::Png, width, height)
}

pub(super) fn drop_at(model: &mut Model, file: &ImageFile, x: f32, y: f32) {
    drop_file(model, file, Some((x, y)));
}

// ファイルを1つドロップすると、モデルは、そのファイルの先頭の64バイト以下だけを読むエフェクトを返す。中身が届くまで、画像は追加されず、選択も変わらない。
#[test]
fn dropping_one_file_returns_the_effect_that_reads_its_head() {
    let mut model = model_with_sheet();

    let effects = model.handle(Event::FilesDropped {
        paths: vec![PathBuf::from("sample.png")],
        at: Some((500., 400.)),
    });

    assert!(
        matches!(
            effects.as_slice(),
            [Effect::File(FileEffect::ReadFileHead { path, at: Some((500., 400.)), size })]
                if path == &PathBuf::from("sample.png") && (1..=64).contains(size)
        ),
        "{effects:?}"
    );
    assert!(images_of(&model).is_empty());
    assert_eq!(model.selection(), Selection::NoSelection);
}

// ファイルの中身が届いて画像が追加されるとき、エフェクトは返らない。
#[test]
fn adding_an_image_returns_no_effect() {
    let mut model = model_with_sheet();

    let effects = file_read(&mut model, &png("sample.png", 200, 100), Some((500., 400.)));

    assert_eq!(images_of(&model).len(), 1);
    assert_eq!(effects, []);
}

// 台紙を作った直後は、画像はなく、何も選択されていない。
#[test]
fn new_sheet_has_no_image_and_no_selection() {
    let model = model_with_sheet();

    assert!(images_of(&model).is_empty());
    assert_eq!(model.selection(), Selection::NoSelection);
}

// PNGのファイルを1枚ドロップすると、その画像が、元のピクセルの大きさで台紙に追加される。
#[test]
fn dropped_png_file_is_added_at_its_pixel_size() {
    let mut model = model_with_sheet();
    let file = png("sample.png", 200, 100);

    drop_at(&mut model, &file, 500., 400.);

    let images = images_of(&model);
    assert_eq!(images.len(), 1);
    assert_eq!(images[0].path(), file.path);
    assert_eq!((images[0].width(), images[0].height()), (200., 100.));
}

// 画像は、ファイル名を答える。フォルダーの部分は含まない。
#[test]
fn image_tells_its_file_name() {
    let mut model = model_with_sheet();
    let file = png("sample.png", 20, 10);

    drop_at(&mut model, &file, 500., 400.);

    assert_eq!(images_of(&model)[0].file_name(), "sample.png");
}

// JPEGのファイルも、同じように追加される。
#[test]
fn dropped_jpeg_file_is_added_at_its_pixel_size() {
    let mut model = model_with_sheet();
    let file = image_file("sample.jpg", ImageFormat::Jpeg, 64, 48);

    drop_at(&mut model, &file, 500., 400.);

    let images = images_of(&model);
    assert_eq!(images.len(), 1);
    assert_eq!((images[0].width(), images[0].height()), (64., 48.));
}

// ドロップした画像は、デコードした画素を持つ。画素は、左上から右へ、行ごとに並ぶ。1つの点は、赤、緑、青、不透明度の4バイトである。不透明度は、色に掛けられていない。
#[test]
fn image_holds_its_decoded_pixels() {
    let mut model = model_with_sheet();
    let pixels = [
        255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 0, 10, 20, 30, 255,
    ];
    let image = RgbaImage::from_raw(2, 2, pixels.to_vec()).unwrap();
    let file = file("sample.png", &encoded(image, ImageFormat::Png));

    drop_at(&mut model, &file, 500., 400.);

    let images = images_of(&model);
    assert_eq!(images[0].pixels()[..], pixels);
}

// 不透明度のないJPEGの画像は、すべての点が不透明な画素になる。
#[test]
fn pixels_of_a_jpeg_image_are_opaque() {
    let mut model = model_with_sheet();
    let file = image_file("sample.jpg", ImageFormat::Jpeg, 3, 2);

    drop_at(&mut model, &file, 500., 400.);

    let images = images_of(&model);
    let pixels = images[0].pixels();
    assert_eq!(pixels.len(), 3 * 2 * 4);
    assert!(pixels.chunks(4).all(|pixel| pixel[3] == 255));
}

// 途中で切れたPNGのファイルの中身が届いても、何も追加されない。
#[test]
fn dropping_a_truncated_png_file_does_nothing() {
    let mut model = model_with_sheet();
    let whole = png("whole.png", 200, 100).bytes;
    let file = file("sample.png", &whole[..whole.len() / 2]);

    drop_at(&mut model, &file, 500., 400.);

    assert!(images_of(&model).is_empty());
}

// 画像の中心が、ドロップした位置に来る。200px×100pxの画像を(500, 400)にドロップすると、左上は(400, 350)である。
#[test]
fn center_of_the_image_comes_to_the_drop_point() {
    let mut model = model_with_sheet();
    let file = png("sample.png", 200, 100);

    drop_at(&mut model, &file, 500., 400.);

    let image = &images_of(&model)[0];
    assert_eq!((image.x(), image.y()), (400., 350.));
}

// 台紙の端の近くにドロップした画像は、台紙の外にはみ出す。左上の座標は、負になることがある。
#[test]
fn image_dropped_near_the_edge_sticks_out_of_the_sheet() {
    let mut model = model_with_sheet();
    let file = png("sample.png", 200, 100);

    drop_at(&mut model, &file, 10., 790.);

    let image = &images_of(&model)[0];
    assert_eq!((image.x(), image.y()), (-90., 740.));
}

// 位置は、台紙のピクセルの整数である。端数は四捨五入される。3px×5pxの画像を(10.2, 10.2)にドロップすると、左上は(8.7, 7.7)から(9, 8)になる。(10.7, 10.7)にドロップすると、(9.2, 8.2)から(9, 8)になる。
#[test]
fn position_of_the_image_is_rounded_to_whole_pixels() {
    let file = png("sample.png", 3, 5);

    for point in [10.2, 10.7] {
        let mut model = model_with_sheet();

        drop_at(&mut model, &file, point, point);

        let image = &images_of(&model)[0];
        assert_eq!((image.x(), image.y()), (9., 8.), "dropped at {point}");
    }
}

// 台紙の外にドロップした画像は、台紙の中央に置かれる。
#[test]
fn image_dropped_outside_the_sheet_is_placed_at_the_center() {
    let file = png("sample.png", 200, 100);

    for outside in [(-1., 400.), (1001., 400.), (500., -1.), (500., 801.)] {
        let mut model = model_with_sheet();

        drop_at(&mut model, &file, outside.0, outside.1);

        let image = &images_of(&model)[0];
        assert_eq!((image.x(), image.y()), (400., 350.), "{outside:?}");
    }
}

// 台紙の辺の上は、台紙の中である。角にドロップした画像は、中心が角に来る。
#[test]
fn edge_of_the_sheet_is_inside_the_sheet() {
    let file = png("sample.png", 200, 100);

    for (corner, expected) in [((0., 0.), (-100., -50.)), ((1000., 800.), (900., 750.))] {
        let mut model = model_with_sheet();

        drop_at(&mut model, &file, corner.0, corner.1);

        let image = &images_of(&model)[0];
        assert_eq!((image.x(), image.y()), expected, "{corner:?}");
    }
}

// ドロップした位置が分からないときも、画像は台紙の中央に置かれる。台紙が表示されていないときに起きる。
#[test]
fn image_dropped_at_an_unknown_point_is_placed_at_the_center() {
    let mut model = model_with_sheet();
    let file = png("sample.png", 200, 100);

    drop_file(&mut model, &file, None);

    let image = &images_of(&model)[0];
    assert_eq!((image.x(), image.y()), (400., 350.));
}

// 追加された画像は、選択される。
#[test]
fn added_image_is_selected() {
    let mut model = model_with_sheet();
    let file = png("sample.png", 200, 100);

    drop_at(&mut model, &file, 500., 400.);

    let id = images_of(&model)[0].id();
    assert_eq!(model.selection(), Selection::ImageSelected(id));
}

// 2枚目の画像は、1枚目の上に重なる順で追加され、選択は2枚目に替わる。2枚のIDは違う。
#[test]
fn second_image_is_added_above_the_first_and_selected() {
    let mut model = model_with_sheet();
    let first = png("first.png", 200, 100);
    let second = png("second.png", 30, 40);

    drop_at(&mut model, &first, 500., 400.);
    drop_at(&mut model, &second, 100., 100.);

    let images = images_of(&model);
    assert_eq!(images.len(), 2);
    assert_eq!(images[0].path(), first.path);
    assert_eq!(images[1].path(), second.path);
    assert_ne!(images[0].id(), images[1].id());
    assert_eq!(model.selection(), Selection::ImageSelected(images[1].id()));
}

// 同じファイルを2回ドロップすると、画像は2つ追加される。
#[test]
fn same_file_dropped_twice_makes_two_images() {
    let mut model = model_with_sheet();
    let file = png("sample.png", 200, 100);

    drop_at(&mut model, &file, 500., 400.);
    drop_at(&mut model, &file, 500., 400.);

    let images = images_of(&model);
    assert_eq!(images.len(), 2);
    assert_ne!(images[0].id(), images[1].id());
}

// 複数のファイルを一度にドロップしても、何も追加されず、選択も変わらない。エフェクトも返らない。
#[test]
fn dropping_several_files_at_once_does_nothing() {
    let mut model = model_with_sheet();
    let first = png("first.png", 200, 100);
    let second = png("second.png", 30, 40);
    drop_at(&mut model, &first, 500., 400.);
    let selection = model.selection();

    let effects = model.handle(Event::FilesDropped {
        paths: vec![first.path, second.path],
        at: Some((500., 400.)),
    });

    assert_eq!(effects, []);
    assert_eq!(images_of(&model).len(), 1);
    assert_eq!(model.selection(), selection);
}

// 置ける形式（PNG、JPEG、BMP、GIF、WebP）でないファイルの中身が届いても、何も追加されず、選択も変わらない。エフェクトも返らない。TIFF、テキスト、空のファイルで確かめる。
#[test]
fn file_content_that_is_not_a_placeable_image_does_nothing() {
    let tiff = file("sample.tif", b"II*\x00\x08\x00\x00\x00\x00\x00");
    let text = file("sample.txt", b"sample");
    let empty = file("empty.png", b"");

    for file in [tiff, text, empty] {
        let mut model = model_with_sheet();

        let effects = file_read(&mut model, &file, Some((500., 400.)));

        assert_eq!(effects, [], "{:?}", file.path);
        assert!(images_of(&model).is_empty(), "{:?}", file.path);
        assert_eq!(model.selection(), Selection::NoSelection, "{:?}", file.path);
    }
}

// ファイルを読めなかったときは、中身のないイベントが届く。何も追加されず、選択も変わらない。エフェクトも返らない。
#[test]
fn file_that_could_not_be_read_does_nothing() {
    let mut model = model_with_sheet();

    let effects = model.handle(Event::FileRead {
        path: PathBuf::from("missing.png"),
        at: Some((500., 400.)),
        bytes: None,
    });

    assert_eq!(effects, []);
    assert!(images_of(&model).is_empty());
    assert_eq!(model.selection(), Selection::NoSelection);
}

// 形式は、拡張子ではなく、ファイルの中身で決まる。中身がPNGなら、拡張子が違っても追加される。
#[test]
fn format_is_decided_by_the_content_of_the_file() {
    let mut model = model_with_sheet();
    let file = png("sample.dat", 20, 10);

    drop_at(&mut model, &file, 500., 400.);

    assert_eq!(images_of(&model).len(), 1);
}

// 台紙が作られる前にファイルをドロップするイベントが届くと、panicする。
#[test]
#[should_panic]
fn files_dropped_event_panics_before_the_sheet_is_made() {
    let mut model = Model::new(None);

    model.handle(Event::FilesDropped {
        paths: vec![PathBuf::from("sample.png")],
        at: Some((0., 0.)),
    });
}

// 台紙が作られる前にファイルの中身が届くと、panicする。
#[test]
#[should_panic]
fn file_read_event_panics_before_the_sheet_is_made() {
    let mut model = Model::new(None);

    file_read(&mut model, &png("sample.png", 20, 10), Some((0., 0.)));
}

// 台紙より幅の広い画像は、縦横比を保ったまま、台紙の幅に収まるまで縮小される。2000px×400pxの画像は、1000px×200pxになる。
#[test]
fn image_wider_than_the_sheet_is_scaled_down_to_the_sheet_width() {
    let mut model = model_with_sheet();
    let file = png("wide.png", 2000, 400);

    drop_at(&mut model, &file, 500., 400.);

    let image = &images_of(&model)[0];
    assert_eq!((image.width(), image.height()), (1000., 200.));
}

// 台紙より背の高い画像は、縦横比を保ったまま、台紙の高さに収まるまで縮小される。400px×1600pxの画像は、200px×800pxになる。
#[test]
fn image_taller_than_the_sheet_is_scaled_down_to_the_sheet_height() {
    let mut model = model_with_sheet();
    let file = png("tall.png", 400, 1600);

    drop_at(&mut model, &file, 500., 400.);

    let image = &images_of(&model)[0];
    assert_eq!((image.width(), image.height()), (200., 800.));
}

// 幅も高さも台紙より大きい画像は、台紙に収まる最大の大きさに縮小される。2000px×1000pxの画像は、1000px×500pxになる。1500px×2000pxの画像は、600px×800pxになる。
#[test]
fn image_larger_than_the_sheet_on_both_sides_is_scaled_to_the_largest_size_that_fits() {
    for (size, expected) in [((2000, 1000), (1000., 500.)), ((1500, 2000), (600., 800.))] {
        let mut model = model_with_sheet();
        let file = png("big.png", size.0, size.1);

        drop_at(&mut model, &file, 500., 400.);

        let image = &images_of(&model)[0];
        assert_eq!((image.width(), image.height()), expected, "{size:?}");
    }
}

// 台紙とちょうど同じ大きさの画像は、縮小されない。
#[test]
fn image_of_exactly_the_sheet_size_is_not_scaled() {
    let mut model = model_with_sheet();
    let file = png("exact.png", 1000, 800);

    drop_at(&mut model, &file, 500., 400.);

    let image = &images_of(&model)[0];
    assert_eq!((image.width(), image.height()), (1000., 800.));
}

// 台紙に収まる画像は、縮小されず、元のピクセルの大きさのままである。幅だけ、または高さだけが台紙と同じ画像も、縮小されない。
#[test]
fn image_that_fits_in_the_sheet_keeps_its_pixel_size() {
    for size in [(200, 100), (1000, 100), (100, 800)] {
        let mut model = model_with_sheet();
        let file = png("fit.png", size.0, size.1);

        drop_at(&mut model, &file, 500., 400.);

        let image = &images_of(&model)[0];
        let expected = (f64::from(size.0), f64::from(size.1));
        assert_eq!((image.width(), image.height()), expected, "{size:?}");
    }
}

// 縮小しても、辺は0pxにならない。5000px×1pxの画像は、1000px×1pxになる。
#[test]
fn scaled_down_image_keeps_at_least_one_pixel_on_each_side() {
    let mut model = model_with_sheet();
    let file = png("thin.png", 5000, 1);

    drop_at(&mut model, &file, 500., 400.);

    let image = &images_of(&model)[0];
    assert_eq!((image.width(), image.height()), (1000., 1.));
}

// 縮小した画像の画素の数は、元のままである。変わるのは、表示の大きさだけである。
#[test]
fn scaled_down_image_keeps_its_pixel_dimensions() {
    let mut model = model_with_sheet();
    let file = png("wide.png", 2000, 400);

    drop_at(&mut model, &file, 500., 400.);

    let image = &images_of(&model)[0];
    assert_eq!((image.pixel_width(), image.pixel_height()), (2000, 400));
}

// 縮小した画像も、ほかの画像と同じに置かれる。台紙の端の近くにドロップすると、中心がドロップした位置に来て、台紙からはみ出す。
#[test]
fn scaled_down_image_dropped_near_the_edge_is_centered_on_the_drop_point_and_sticks_out() {
    let mut model = model_with_sheet();
    let file = png("wide.png", 2000, 400);

    drop_at(&mut model, &file, 100., 50.);

    let image = &images_of(&model)[0];
    assert_eq!((image.x(), image.y()), (-400., -50.));
}

// 台紙の外にドロップした縮小済みの画像も、台紙の中央に置かれる。
#[test]
fn scaled_down_image_dropped_outside_the_sheet_is_placed_at_the_center() {
    let mut model = model_with_sheet();
    let file = png("tall.png", 400, 1600);

    drop_at(&mut model, &file, -1., 400.);

    let image = &images_of(&model)[0];
    assert_eq!((image.x(), image.y()), (400., 0.));
}

// 縮小した辺の小数は、四捨五入される。1000px×800pxの台紙で、333.67pxは334pxに、ちょうど半分の400.5pxは401pxになり、半分に少し足りない500.4998pxは500pxになる。幅に合わせた画像の高さも、高さに合わせた画像の幅も、同じである。
#[test]
fn fraction_of_the_scaled_side_is_rounded_to_the_nearest_integer() {
    for (size, expected) in [
        ((3000, 1001), (1000., 334.)),
        ((2000, 801), (1000., 401.)),
        ((3001, 1502), (1000., 500.)),
        ((801, 1600), (401., 800.)),
        ((1502, 2001), (600., 800.)),
    ] {
        let mut model = model_with_sheet();
        let file = png("odd.png", size.0, size.1);

        drop_at(&mut model, &file, 500., 400.);

        let image = &images_of(&model)[0];
        assert_eq!((image.width(), image.height()), expected, "{size:?}");
    }
}

// 先頭が置ける形式（PNG、JPEG、BMP、GIF、WebP）でないファイルは、全体を読まない。エフェクトは返らず、何も追加されず、選択も変わらない。TIFF、テキスト、空のファイル、読めなかったファイルで確かめる。
#[test]
fn file_whose_head_is_not_a_placeable_image_is_not_read_whole() {
    let heads: [Option<&[u8]>; 4] = [
        Some(b"II*\x00\x08\x00\x00\x00"),
        Some(b"sample"),
        Some(b""),
        None,
    ];

    for head in heads {
        let mut model = model_with_sheet();

        let effects = model.handle(Event::FileHeadRead {
            path: PathBuf::from("sample.dat"),
            at: Some((500., 400.)),
            bytes: head.map(<[u8]>::to_vec),
        });

        assert_eq!(effects, [], "{head:?}");
        assert!(images_of(&model).is_empty(), "{head:?}");
        assert_eq!(model.selection(), Selection::NoSelection, "{head:?}");
    }
}

// 台紙が作られる前にファイルの先頭が届くと、panicする。
#[test]
#[should_panic]
fn file_head_read_event_panics_before_the_sheet_is_made() {
    let mut model = Model::new(None);

    model.handle(Event::FileHeadRead {
        path: PathBuf::from("sample.png"),
        at: Some((0., 0.)),
        bytes: Some(png("sample.png", 20, 10).bytes),
    });
}

// BMP、GIF、WebPのファイルも、PNGと同じように、ピクセルの大きさで追加される。
#[test]
fn dropped_bmp_gif_and_webp_files_are_added_at_their_pixel_size() {
    for format in [ImageFormat::Bmp, ImageFormat::Gif, ImageFormat::WebP] {
        let mut model = model_with_sheet();
        let file = image_file("sample.dat", format, 64, 48);

        drop_at(&mut model, &file, 500., 400.);

        let images = images_of(&model);
        assert_eq!(images.len(), 1, "{format:?}");
        assert_eq!(
            (images[0].width(), images[0].height()),
            (64., 48.),
            "{format:?}"
        );
    }
}
