use std::path::PathBuf;

use image::{ImageFormat, RgbImage};
use sss_zine_core::{
    BackgroundImageChoice, Effect, Event, ExportKind, FileEffect, Model, ScreenEffect, Selection,
};
use sss_zine_document::{BackgroundFrame, BackgroundPlacement, SheetSize};

use super::images::{ImageFile, file, model_with_sheet, png};
use super::saving::written;
use super::support::encoded;

fn frame(x: i32, y: i32, width: u32, height: u32) -> BackgroundFrame {
    BackgroundFrame {
        x,
        y,
        width,
        height,
    }
}

fn pick(model: &mut Model, file: &ImageFile) {
    model.handle(Event::BackgroundImagePressed);
    model.handle(Event::BackgroundImagePathChosen(file.path.clone()));
    model.handle(Event::BackgroundImageRead {
        path: file.path.clone(),
        bytes: Some(file.bytes.clone()),
    });
}

pub(super) fn place(
    model: &mut Model,
    file: &ImageFile,
    choice: BackgroundImageChoice,
) -> Vec<Effect> {
    pick(model, file);
    model.handle(Event::BackgroundImagePlaced(choice))
}

fn placed(width: u32, height: u32, choice: BackgroundImageChoice) -> Model {
    let mut model = model_with_sheet();
    place(&mut model, &png("sample.png", width, height), choice);
    model
}

fn frame_of(model: &Model) -> BackgroundFrame {
    let sheet = model.sheet().unwrap();
    sheet.background_image().unwrap().frame(sheet.size())
}

fn has_background_image(model: &Model) -> bool {
    model.sheet().unwrap().background_image().is_some()
}

// 「選択」を押すと、モデルは、背景画像のファイルを尋ねる画面のエフェクトを返す。
#[test]
fn pressing_select_returns_the_effect_that_asks_for_the_file() {
    let mut model = model_with_sheet();

    let effects = model.handle(Event::BackgroundImagePressed);

    assert_eq!(
        effects,
        [Effect::Screen(ScreenEffect::AskBackgroundImagePath)]
    );
    assert!(model.is_asking_background_image());
}

// 背景画像のファイルが選ばれると、モデルは、そのファイルを読むファイルのエフェクトを返す。
#[test]
fn chosen_path_returns_the_effect_that_reads_the_file() {
    let mut model = model_with_sheet();
    model.handle(Event::BackgroundImagePressed);

    let effects = model.handle(Event::BackgroundImagePathChosen(PathBuf::from(
        "sample.png",
    )));

    assert_eq!(
        effects,
        [Effect::File(FileEffect::ReadBackgroundImage {
            path: PathBuf::from("sample.png")
        })]
    );
}

// 背景画像のファイルを尋ねるダイアログが取り消されると、何も変わらず、もう一度「選択」を押せる。
#[test]
fn cancelled_file_dialog_changes_nothing() {
    let mut model = model_with_sheet();
    model.handle(Event::BackgroundImagePressed);

    let effects = model.handle(Event::BackgroundImageCancelled);

    assert_eq!(effects, []);
    assert!(!model.is_asking_background_image());
    assert!(model.pending_background_image().is_none());
    assert!(!has_background_image(&model));
    model.handle(Event::BackgroundImagePressed);
}

// PNGとJPEGのファイルの中身が届くと、背景画像はまだ台紙に入らず、置き方を選ぶのを待つ。
#[test]
fn read_file_waits_for_the_choice_of_the_placement() {
    for (format, name) in [
        (ImageFormat::Png, "sample.png"),
        (ImageFormat::Jpeg, "sample.jpg"),
    ] {
        let mut model = model_with_sheet();
        model.handle(Event::BackgroundImagePressed);
        model.handle(Event::BackgroundImagePathChosen(PathBuf::from(name)));

        let effects = model.handle(Event::BackgroundImageRead {
            path: PathBuf::from(name),
            bytes: Some(encoded(RgbImage::new(30, 20), format)),
        });

        assert_eq!(effects, [], "{name}");
        let pending = model.pending_background_image().expect(name);
        assert_eq!(pending.file_name(), name);
        assert_eq!(pending.path(), std::path::Path::new(name));
        assert_eq!((pending.pixel_width(), pending.pixel_height()), (30, 20));
        assert_eq!(pending.pixels().len(), 30 * 20 * 4);
        assert!(!model.is_asking_background_image(), "{name}");
        assert!(!has_background_image(&model), "{name}");
    }
}

// 読めなかったファイルと、置ける形式（PNG、JPEG、BMP、GIF、WebP）でないファイルが届くと、背景画像は前のままで、失敗が残る。
#[test]
fn unreadable_file_keeps_the_background_image_and_leaves_a_failure() {
    for bytes in [None, Some(b"not an image".to_vec())] {
        let mut model = placed(30, 20, BackgroundImageChoice::Actual);
        model.handle(Event::BackgroundImagePressed);
        model.handle(Event::BackgroundImagePathChosen(PathBuf::from(
            "broken.png",
        )));

        let effects = model.handle(Event::BackgroundImageRead {
            path: PathBuf::from("broken.png"),
            bytes: bytes.clone(),
        });

        assert_eq!(effects, [], "{bytes:?}");
        assert!(model.has_background_image_failed(), "{bytes:?}");
        assert!(model.pending_background_image().is_none(), "{bytes:?}");
        assert!(!model.is_asking_background_image(), "{bytes:?}");
        assert_eq!(frame_of(&model), frame(485, 390, 30, 20), "{bytes:?}");
    }
}

// 次に「選択」を押すと、背景画像の失敗は消える。
#[test]
fn next_press_clears_the_failure() {
    let mut model = model_with_sheet();
    model.handle(Event::BackgroundImagePressed);
    model.handle(Event::BackgroundImagePathChosen(PathBuf::from(
        "broken.png",
    )));
    model.handle(Event::BackgroundImageRead {
        path: PathBuf::from("broken.png"),
        bytes: None,
    });
    assert!(model.has_background_image_failed());

    model.handle(Event::BackgroundImagePressed);

    assert!(!model.has_background_image_failed());
}

// 等倍で置くと、画像は画素の大きさのまま、台紙の中央に置かれる。置き方は覚える。
#[test]
fn actual_places_the_image_at_its_pixel_size_in_the_center() {
    let model = placed(200, 100, BackgroundImageChoice::Actual);

    assert_eq!(frame_of(&model), frame(400, 350, 200, 100));
    let image = model.sheet().unwrap().background_image().unwrap();
    assert_eq!(image.placement(), BackgroundPlacement::Actual);
    assert!(model.pending_background_image().is_none());
}

// 台紙より大きい画像を等倍で置くと、四辺が台紙からはみ出し、左上は負の位置になる。
#[test]
fn actual_lets_a_large_image_stick_out_of_the_sheet() {
    let model = placed(1200, 1000, BackgroundImageChoice::Actual);

    assert_eq!(frame_of(&model), frame(-100, -100, 1200, 1000));
}

// 台紙との差が奇数のとき、画像の位置は小さいほうの整数に切り下げる。
#[test]
fn actual_rounds_the_position_down() {
    let model = placed(201, 101, BackgroundImageChoice::Actual);

    assert_eq!(frame_of(&model), frame(399, 349, 201, 101));
    let model = placed(1201, 1001, BackgroundImageChoice::Actual);
    assert_eq!(frame_of(&model), frame(-101, -101, 1201, 1001));
}

// フィットを選ぶと、横長の小さい画像は、縦横の比を保ったまま、幅が台紙の幅になるまで大きくなり、中央に置かれる。
#[test]
fn fit_enlarges_a_wide_image_to_the_width_of_the_sheet() {
    let model = placed(200, 100, BackgroundImageChoice::Fit);

    assert_eq!(frame_of(&model), frame(0, 150, 1000, 500));
    let image = model.sheet().unwrap().background_image().unwrap();
    assert_eq!(image.placement(), BackgroundPlacement::Fit);
}

// フィットを選ぶと、縦長の画像は、高さが台紙の高さになる。
#[test]
fn fit_makes_a_tall_image_as_high_as_the_sheet() {
    let model = placed(100, 200, BackgroundImageChoice::Fit);

    assert_eq!(frame_of(&model), frame(300, 0, 400, 800));
}

// フィットを選ぶと、台紙より大きい画像は、全体が台紙に収まるまで小さくなる。
#[test]
fn fit_shrinks_a_large_image_into_the_sheet() {
    let model = placed(2000, 2000, BackgroundImageChoice::Fit);

    assert_eq!(frame_of(&model), frame(100, 0, 800, 800));
}

// フィットの大きさは、四捨五入で整数にする。
#[test]
fn fit_rounds_the_size_to_the_nearest_integer() {
    let model = placed(3, 2, BackgroundImageChoice::Fit);

    assert_eq!(frame_of(&model), frame(0, 66, 1000, 667));
}

// フィットの大きさがちょうど半分の端数になるときは、切り上げる。
#[test]
fn fit_rounds_a_half_up() {
    let mut model = placed(2, 1, BackgroundImageChoice::Fit);

    model.handle(Event::SheetSizeChanged(SheetSize::new(1001, 800).unwrap()));

    assert_eq!(frame_of(&model), frame(0, 149, 1001, 501));
}

// フィットした結果の辺が0になるほど細長い画像も、辺は1pxになる。
#[test]
fn fit_keeps_each_side_at_least_one_pixel() {
    let mut model = placed(1, 16384, BackgroundImageChoice::Fit);

    model.handle(Event::SheetSizeChanged(SheetSize::new(10, 10).unwrap()));

    assert_eq!(frame_of(&model), frame(4, 0, 1, 10));
    let mut model = placed(16384, 1, BackgroundImageChoice::Fit);
    model.handle(Event::SheetSizeChanged(SheetSize::new(10, 10).unwrap()));
    assert_eq!(frame_of(&model), frame(0, 4, 10, 1));
}

// 台紙と同じ比の画像をフィットすると、台紙いっぱいになる。
#[test]
fn fit_fills_a_sheet_of_the_same_ratio() {
    let model = placed(500, 400, BackgroundImageChoice::Fit);

    assert_eq!(frame_of(&model), frame(0, 0, 1000, 800));
}

// 台紙のサイズを画像に合わせると、台紙が画像の画素の大きさになり、画像は等倍で置かれる。設定のファイルに前回のサイズを書くエフェクトを返す。
#[test]
fn sheet_to_image_sets_the_sheet_size_to_the_pixel_size() {
    let mut model = model_with_sheet();

    let effects = place(
        &mut model,
        &png("sample.png", 640, 480),
        BackgroundImageChoice::SheetToImage,
    );

    let sheet = model.sheet().unwrap();
    assert_eq!(sheet.size(), SheetSize::new(640, 480).unwrap());
    assert_eq!(frame_of(&model), frame(0, 0, 640, 480));
    assert_eq!(
        sheet.background_image().unwrap().placement(),
        BackgroundPlacement::Actual
    );
    assert_eq!(model.last_sheet_size(), SheetSize::new(640, 480).unwrap());
    let [Effect::File(FileEffect::WriteSettings(settings))] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    assert_eq!(
        Model::new(Some(settings)).last_sheet_size(),
        SheetSize::new(640, 480).unwrap()
    );
}

// 台紙のサイズを画像に合わせても、オブジェクトと選択は変わらない。
#[test]
fn sheet_to_image_keeps_the_objects_and_the_selection() {
    let mut model = model_with_sheet();
    model.handle(Event::AddTextPressed);
    let before = model.sheet().unwrap().objects().to_vec();

    place(
        &mut model,
        &png("sample.png", 640, 480),
        BackgroundImageChoice::SheetToImage,
    );

    assert_eq!(model.sheet().unwrap().objects(), before);
    assert!(matches!(model.selection(), Selection::TextSelected(_)));
}

// 一辺が16384pxを超える画像は、台紙のサイズを画像に合わせられない。候補の画像は、台紙のサイズを返さない。
#[test]
fn image_larger_than_a_sheet_has_no_sheet_size() {
    let mut model = model_with_sheet();
    pick(&mut model, &png("wide.png", 16385, 1));
    assert_eq!(model.pending_background_image().unwrap().sheet_size(), None);
    model.handle(Event::BackgroundImagePlaced(BackgroundImageChoice::Fit));

    pick(&mut model, &png("sample.png", 16384, 1));

    assert_eq!(
        model.pending_background_image().unwrap().sheet_size(),
        Some(SheetSize::new(16384, 1).unwrap())
    );
}

// 一辺が16384pxを超える画像で、台紙のサイズを画像に合わせると、契約の違反でpanicする。
#[test]
#[should_panic(expected = "contract")]
fn sheet_to_image_panics_for_an_image_larger_than_a_sheet() {
    let mut model = model_with_sheet();

    place(
        &mut model,
        &png("wide.png", 16385, 1),
        BackgroundImageChoice::SheetToImage,
    );
}

// 置き方の選びが取り消されると、背景画像は前のままで、候補だけが消える。
#[test]
fn cancelled_choice_keeps_the_background_image() {
    let mut model = placed(200, 100, BackgroundImageChoice::Actual);
    pick(&mut model, &png("other.png", 50, 50));

    let effects = model.handle(Event::BackgroundImageChoiceCancelled);

    assert_eq!(effects, []);
    assert!(model.pending_background_image().is_none());
    assert_eq!(frame_of(&model), frame(400, 350, 200, 100));
}

// 背景画像がすでにあるときに別の画像を置くと、前の背景画像と置き換わる。
#[test]
fn a_new_image_replaces_the_background_image() {
    let mut model = placed(200, 100, BackgroundImageChoice::Actual);

    place(
        &mut model,
        &png("other.png", 50, 50),
        BackgroundImageChoice::Fit,
    );

    let image = model.sheet().unwrap().background_image().unwrap();
    assert_eq!(image.file_name(), "other.png");
    assert_eq!(frame_of(&model), frame(100, 0, 800, 800));
}

// 台紙のサイズを変えると、背景画像は、覚えている置き方で置き直される。等倍は中央に、フィットは台紙に収まる大きさになる。
#[test]
fn changing_the_sheet_size_places_the_image_again() {
    let size = SheetSize::new(500, 400).unwrap();
    let mut actual = placed(200, 100, BackgroundImageChoice::Actual);
    let mut fit = placed(200, 100, BackgroundImageChoice::Fit);

    actual.handle(Event::SheetSizeChanged(size));
    fit.handle(Event::SheetSizeChanged(size));

    assert_eq!(frame_of(&actual), frame(150, 150, 200, 100));
    assert_eq!(frame_of(&fit), frame(0, 75, 500, 250));
}

// 台紙のサイズを画像に合わせた後に台紙のサイズを変えても、画像は等倍で、新しい台紙の中央に置かれる。
#[test]
fn sheet_to_image_is_placed_in_the_center_after_a_resize() {
    let mut model = placed(100, 100, BackgroundImageChoice::SheetToImage);

    model.handle(Event::SheetSizeChanged(SheetSize::new(300, 200).unwrap()));

    assert_eq!(frame_of(&model), frame(100, 50, 100, 100));
}

// 置き方を選ぶと、描き手の操作に数えるので、保存の失敗は消える。
#[test]
fn placing_clears_the_save_failure() {
    let mut model = model_with_sheet();
    pick(&mut model, &png("sample.png", 20, 10));
    written(&mut model, false);
    assert!(model.has_save_failed());

    model.handle(Event::BackgroundImagePlaced(BackgroundImageChoice::Fit));

    assert!(!model.has_save_failed());
}

// 「外す」を押すと、背景画像がなくなる。オブジェクトも選択も変わらない。
#[test]
fn removing_takes_the_background_image_off() {
    let mut model = placed(200, 100, BackgroundImageChoice::Actual);
    model.handle(Event::AddTextPressed);
    let before = model.sheet().unwrap().objects().to_vec();

    let effects = model.handle(Event::BackgroundImageRemoved);

    assert_eq!(effects, []);
    assert!(!has_background_image(&model));
    assert_eq!(model.sheet().unwrap().objects(), before);
    assert!(matches!(model.selection(), Selection::TextSelected(_)));
}

// 「外す」を押すと、描き手の操作に数えるので、保存の失敗は消える。
#[test]
fn removing_clears_the_save_failure() {
    let mut model = placed(200, 100, BackgroundImageChoice::Actual);
    written(&mut model, false);

    model.handle(Event::BackgroundImageRemoved);

    assert!(!model.has_save_failed());
}

// 背景画像を外した後に、また画像を置ける。
#[test]
fn an_image_can_be_placed_again_after_removing() {
    let mut model = placed(200, 100, BackgroundImageChoice::Actual);
    model.handle(Event::BackgroundImageRemoved);

    place(
        &mut model,
        &png("other.png", 50, 50),
        BackgroundImageChoice::Actual,
    );

    assert_eq!(frame_of(&model), frame(475, 375, 50, 50));
}

// PNGで書き出すときに描く台紙は、背景画像を持っている。
#[test]
fn the_sheet_to_draw_has_the_background_image() {
    let mut model = placed(200, 100, BackgroundImageChoice::Actual);

    let effects = model.handle(Event::ExportPathChosen {
        kind: ExportKind::Png,
        path: PathBuf::from("sample.png"),
    });

    let [Effect::Screen(ScreenEffect::DrawSheetPng { sheet, .. })] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    assert!(sheet.background_image().is_some());
}

// 置き方の選びを待っている間に保存したファイルを開くと、選びは捨てられる。
#[test]
fn opening_a_file_drops_the_pending_choice() {
    let mut source = model_with_sheet();
    let bytes = super::saving::saved(&mut source);
    let mut model = model_with_sheet();
    pick(&mut model, &png("sample.png", 20, 10));

    model.handle(Event::SaveFileRead {
        path: PathBuf::from("sample.zine"),
        bytes: Some(bytes),
    });

    assert!(model.pending_background_image().is_none());
}

fn model_asking() -> Model {
    let mut model = model_with_sheet();
    model.handle(Event::BackgroundImagePressed);
    model
}

fn sample() -> ImageFile {
    file("sample.png", &png("sample.png", 20, 10).bytes)
}

// 台紙が作られる前に「選択」が届くと、panicする。
#[test]
#[should_panic(expected = "contract")]
fn pressing_select_panics_before_the_sheet_is_made() {
    Model::new(None).handle(Event::BackgroundImagePressed);
}

// 背景画像のファイルを尋ねている間に「選択」が届くと、panicする。
#[test]
#[should_panic(expected = "contract")]
fn pressing_select_panics_while_asking() {
    model_asking().handle(Event::BackgroundImagePressed);
}

// 置き方の選びを待っている間に「選択」が届くと、panicする。
#[test]
#[should_panic(expected = "contract")]
fn pressing_select_panics_while_a_choice_is_pending() {
    let mut model = model_with_sheet();
    pick(&mut model, &sample());

    model.handle(Event::BackgroundImagePressed);
}

// 尋ねていないのに背景画像のファイルが選ばれると、panicする。
#[test]
#[should_panic(expected = "contract")]
fn chosen_path_panics_when_not_asking() {
    model_with_sheet().handle(Event::BackgroundImagePathChosen(PathBuf::from(
        "sample.png",
    )));
}

// 尋ねていないのに背景画像のダイアログの取り消しが届くと、panicする。
#[test]
#[should_panic(expected = "contract")]
fn cancelled_panics_when_not_asking() {
    model_with_sheet().handle(Event::BackgroundImageCancelled);
}

// 尋ねていないのに背景画像のファイルの中身が届くと、panicする。
#[test]
#[should_panic(expected = "contract")]
fn read_panics_when_not_asking() {
    model_with_sheet().handle(Event::BackgroundImageRead {
        path: PathBuf::from("sample.png"),
        bytes: None,
    });
}

// 置き方の選びを待っていないのに、置き方が選ばれると、panicする。
#[test]
#[should_panic(expected = "contract")]
fn placed_panics_without_a_pending_choice() {
    model_with_sheet().handle(Event::BackgroundImagePlaced(BackgroundImageChoice::Fit));
}

// 置き方の選びを待っていないのに、選びが取り消されると、panicする。
#[test]
#[should_panic(expected = "contract")]
fn choice_cancelled_panics_without_a_pending_choice() {
    model_with_sheet().handle(Event::BackgroundImageChoiceCancelled);
}

// 背景画像がないのに「外す」が届くと、panicする。
#[test]
#[should_panic(expected = "contract")]
fn removing_panics_without_a_background_image() {
    model_with_sheet().handle(Event::BackgroundImageRemoved);
}
