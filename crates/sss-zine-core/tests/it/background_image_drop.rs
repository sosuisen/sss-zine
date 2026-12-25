use std::path::PathBuf;

use sss_zine_core::{BackgroundImageChoice, Effect, Event, FileEffect, Model};

use super::images::{ImageFile, model_with_sheet, png};
use super::save_as::asked_name;
use super::saving::written;
use super::sheet_from_drop::drop_files;

fn drop_on_the_row(model: &mut Model, file: &ImageFile) {
    model.handle(Event::BackgroundImageDropped(vec![file.path.clone()]));
    model.handle(Event::BackgroundImageHeadRead {
        path: file.path.clone(),
        bytes: Some(file.bytes[..file.bytes.len().min(64)].to_vec()),
    });
    model.handle(Event::BackgroundImageRead {
        path: file.path.clone(),
        bytes: Some(file.bytes.clone()),
    });
}

fn background_file_name(model: &Model) -> Option<String> {
    let image = model.sheet().unwrap().background_image()?;
    Some(image.file_name())
}

// 台紙の行にファイルを1つドロップすると、モデルは、そのファイルの先頭の64バイト以下だけを読むエフェクトを返し、中身が届くのを待つ。
#[test]
fn dropping_one_file_returns_the_effect_that_reads_the_head_of_the_background_image() {
    let mut model = model_with_sheet();

    let effects = model.handle(Event::BackgroundImageDropped(vec![PathBuf::from(
        "sample.png",
    )]));

    assert!(
        matches!(
            effects.as_slice(),
            [Effect::File(FileEffect::ReadBackgroundImageHead { path, size })]
                if path == &PathBuf::from("sample.png") && (1..=64).contains(size)
        ),
        "{effects:?}"
    );
    assert!(model.is_asking_background_image());
}

// ドロップされたファイルを読めなかったとき、または中身が置ける形式（PNG、JPEG、BMP、GIF、WebP）でないときは、何も起きない。背景画像は前のままで、置き方の選びも待たず、失敗も残らない。
#[test]
fn dropped_file_that_cannot_be_used_changes_nothing() {
    for bytes in [None, Some(b"not an image".to_vec())] {
        let mut model = model_with_sheet();
        drop_on_the_row(&mut model, &png("sample.png", 30, 20));
        model.handle(Event::BackgroundImagePlaced(BackgroundImageChoice::Actual));
        model.handle(Event::BackgroundImageDropped(vec![PathBuf::from(
            "broken.png",
        )]));

        let effects = model.handle(Event::BackgroundImageRead {
            path: PathBuf::from("broken.png"),
            bytes: bytes.clone(),
        });

        assert_eq!(effects, [], "{bytes:?}");
        assert!(!model.has_background_image_failed(), "{bytes:?}");
        assert!(!model.is_asking_background_image(), "{bytes:?}");
        assert!(model.pending_background_image().is_none(), "{bytes:?}");
        assert_eq!(
            background_file_name(&model).as_deref(),
            Some("sample.png"),
            "{bytes:?}"
        );
    }
}

// 複数のファイルを一度にドロップしても、ファイルが1つもなくても、何も起きない。エフェクトは返らず、モデルは中身を待たない。
#[test]
fn dropping_several_files_or_none_does_nothing() {
    let several = vec![PathBuf::from("first.png"), PathBuf::from("second.png")];
    for paths in [several, Vec::new()] {
        let mut model = model_with_sheet();

        let effects = model.handle(Event::BackgroundImageDropped(paths.clone()));

        assert_eq!(effects, [], "{paths:?}");
        assert!(!model.is_asking_background_image(), "{paths:?}");
    }
}

// 台紙が作られる前に、台紙の行へのドロップが届くと、panicする。
#[test]
#[should_panic(expected = "contract")]
fn dropping_panics_before_the_sheet_is_made() {
    Model::new(None).handle(Event::BackgroundImageDropped(vec![PathBuf::from(
        "sample.png",
    )]));
}

// 背景画像のファイルを尋ねている間に、台紙の行へのドロップが届くと、panicする。
#[test]
#[should_panic(expected = "contract")]
fn dropping_panics_while_asking() {
    let mut model = model_with_sheet();
    model.handle(Event::BackgroundImagePressed);

    model.handle(Event::BackgroundImageDropped(vec![PathBuf::from(
        "sample.png",
    )]));
}

// 置き方の選びを待っている間に、台紙の行へのドロップが届くと、panicする。
#[test]
#[should_panic(expected = "contract")]
fn dropping_panics_while_a_choice_is_pending() {
    let mut model = model_with_sheet();
    drop_on_the_row(&mut model, &png("sample.png", 30, 20));

    model.handle(Event::BackgroundImageDropped(vec![PathBuf::from(
        "other.png",
    )]));
}

// 保存の名前がまだない台紙で、台紙の行にドロップした画像を背景画像にすると、その画像の名前が保存の既定の名前になる。拡張子は`.zine`に替わる。
#[test]
fn image_dropped_on_the_sheet_row_names_the_save_file_when_placed() {
    let mut model = model_with_sheet();
    drop_on_the_row(&mut model, &png("sample.png", 30, 20));
    model.handle(Event::BackgroundImagePlaced(BackgroundImageChoice::Actual));

    let effects = model.handle(Event::SavePressed);

    assert_eq!(asked_name(&effects).as_deref(), Some("sample.zine"));
}

// 台紙の行にドロップした画像の置き方の選びを取り消すと、その画像は保存の既定の名前にならない。名前を決めずに保存先を尋ねる。
#[test]
fn image_dropped_on_the_sheet_row_does_not_name_the_save_file_when_cancelled() {
    let mut model = model_with_sheet();
    drop_on_the_row(&mut model, &png("sample.png", 30, 20));
    model.handle(Event::BackgroundImageChoiceCancelled);

    let effects = model.handle(Event::SavePressed);

    assert_eq!(asked_name(&effects), None);
}

// 保存の名前がすでにある台紙では、台紙の行にドロップした画像を背景画像にしても、保存の既定の名前は変わらない。
#[test]
fn image_dropped_on_the_sheet_row_does_not_rename_the_save_file() {
    let mut model = model_with_sheet();
    drop_files(&mut model, &[png("first.png", 30, 20)]);
    drop_on_the_row(&mut model, &png("second.png", 30, 20));
    model.handle(Event::BackgroundImagePlaced(BackgroundImageChoice::Actual));

    let effects = model.handle(Event::SavePressed);

    assert_eq!(asked_name(&effects).as_deref(), Some("first.zine"));
}

fn model_with_a_failed_choice() -> Model {
    let mut model = model_with_sheet();
    model.handle(Event::BackgroundImagePressed);
    model.handle(Event::BackgroundImageRead {
        path: PathBuf::from("broken.png"),
        bytes: None,
    });
    assert!(model.has_background_image_failed());
    model
}

// 「選択」で選んだファイルを読めなかったあとに、台紙の行に画像のファイルをドロップすると、読めなかったことの表示は消える。
#[test]
fn dropped_image_clears_the_failure_of_a_chosen_file() {
    let mut model = model_with_a_failed_choice();

    drop_on_the_row(&mut model, &png("sample.png", 30, 20));

    assert!(!model.has_background_image_failed());
    assert!(model.pending_background_image().is_some());
}

// 「選択」で選んだファイルを読めなかったあとに、台紙の行に画像でないファイルをドロップしても、読めなかったことの表示は残る。
#[test]
fn dropped_file_that_is_not_an_image_keeps_the_failure_of_a_chosen_file() {
    let mut model = model_with_a_failed_choice();
    model.handle(Event::BackgroundImageDropped(vec![PathBuf::from(
        "broken.txt",
    )]));

    model.handle(Event::BackgroundImageRead {
        path: PathBuf::from("broken.txt"),
        bytes: Some(b"not an image".to_vec()),
    });

    assert!(model.has_background_image_failed());
}

// 台紙の行に画像のファイルをドロップすると、描き手の操作に数えるので、保存の失敗は消える。
#[test]
fn dropped_image_clears_the_save_failure() {
    let mut model = model_with_sheet();
    written(&mut model, false);
    assert!(model.has_save_failed());

    drop_on_the_row(&mut model, &png("sample.png", 30, 20));

    assert!(!model.has_save_failed());
}

// 台紙の行にドロップしたファイルの先頭が置ける形式（PNG、JPEG、BMP、GIF、WebP）でないときは、全体を読まない。エフェクトは返らず、モデルは待つのをやめ、失敗も残らない。テキスト、空のファイル、読めなかったファイルで確かめる。
#[test]
fn dropped_file_whose_head_is_not_a_placeable_image_is_not_read_whole() {
    let heads: [Option<&[u8]>; 3] = [Some(b"sample"), Some(b""), None];

    for head in heads {
        let mut model = model_with_sheet();
        model.handle(Event::BackgroundImageDropped(vec![PathBuf::from(
            "sample.dat",
        )]));

        let effects = model.handle(Event::BackgroundImageHeadRead {
            path: PathBuf::from("sample.dat"),
            bytes: head.map(<[u8]>::to_vec),
        });

        assert_eq!(effects, [], "{head:?}");
        assert!(!model.is_asking_background_image(), "{head:?}");
        assert!(!model.has_background_image_failed(), "{head:?}");
        assert!(model.pending_background_image().is_none(), "{head:?}");
    }
}

// 背景画像を待っていないときに、背景画像のファイルの先頭が届くと、panicする。
#[test]
#[should_panic]
fn background_image_head_panics_when_no_image_is_awaited() {
    let mut model = model_with_sheet();

    model.handle(Event::BackgroundImageHeadRead {
        path: PathBuf::from("sample.png"),
        bytes: Some(png("sample.png", 30, 20).bytes),
    });
}
