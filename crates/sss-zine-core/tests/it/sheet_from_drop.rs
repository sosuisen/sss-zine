use std::{io::Cursor, path::PathBuf};

use image::{ImageFormat, RgbaImage};
use sss_zine_core::{
    BackgroundImageChoice, Effect, Event, FileEffect, Leave, Model, OpenFailure, Selection,
};
use sss_zine_document::{BackgroundPlacement, RgbColor, SheetSize};

use super::background_image::place;
use super::creating::{create_sheet, replace_sheet};
use super::image_formats::jpeg_turned_clockwise;
use super::images::{ImageFile, file, model_with_sheet, png};
use super::overwriting::saved_as;
use super::save_as::asked_name;
use super::saving::{saved, written};

const NAVY_SETTINGS: &str =
    r##"{"sheet_width": 300, "sheet_height": 200, "background": "#000080"}"##;

type Operation = (&'static str, fn(&mut Model));

pub(super) fn drop_files(model: &mut Model, files: &[ImageFile]) -> Vec<Effect> {
    let bytes_of = |path: &PathBuf| {
        let file = files.iter().find(|file| &file.path == path).unwrap();
        file.bytes.clone()
    };
    let mut left = Vec::new();
    let mut effects = model.handle(Event::FilesDropped {
        paths: files.iter().map(|file| file.path.clone()).collect(),
        at: None,
    });
    while let Some(effect) = effects.pop() {
        match effect {
            Effect::File(FileEffect::ReadFileHead { path, at, size }) => {
                let mut bytes = bytes_of(&path);
                bytes.truncate(size as usize);
                effects.extend(model.handle(Event::FileHeadRead {
                    path,
                    at,
                    bytes: Some(bytes),
                }));
            }
            Effect::File(FileEffect::ReadFile { path, at }) => {
                let bytes = Some(bytes_of(&path));
                effects.extend(model.handle(Event::FileRead { path, at, bytes }));
            }
            effect => left.push(effect),
        }
    }
    left
}

// 台紙がないときに画像ファイルを1枚ドロップすると、その画像のピクセルの大きさの台紙ができる。画像は、等倍の背景画像になる。画像オブジェクトはなく、何も選択されていない。
#[test]
fn image_dropped_without_a_sheet_becomes_a_sheet_of_its_size() {
    let mut model = Model::new(None);

    drop_files(&mut model, &[png("sample.png", 300, 200)]);

    let sheet = model.sheet().expect("the sheet is made");
    assert_eq!(sheet.size(), SheetSize::new(300, 200).unwrap());
    let image = sheet.background_image().expect("the image is behind");
    assert_eq!(image.file_name(), "sample.png");
    assert_eq!(image.placement(), BackgroundPlacement::Actual);
    assert!(sheet.objects().is_empty());
    assert_eq!(model.selection(), Selection::NoSelection);
}

// ドロップした画像からできた台紙の背景色は、前回の背景色が白でなくても、白である。前回の台紙のサイズと前回の背景色は変わらず、設定のファイルも書かれない。
#[test]
fn sheet_from_a_dropped_image_is_white_and_keeps_the_last_size_and_color() {
    let mut model = Model::new(Some(NAVY_SETTINGS));

    let effects = drop_files(&mut model, &[png("sample.png", 30, 20)]);

    assert_eq!(model.sheet().unwrap().background(), RgbColor::WHITE);
    assert_eq!(model.last_sheet_size(), SheetSize::new(300, 200).unwrap());
    assert_eq!(model.last_background(), RgbColor::new(0, 0, 128));
    assert_eq!(effects, []);
}

// ドロップした画像からできた台紙は、まだファイルがなく、保存していない変更がある。
#[test]
fn sheet_from_a_dropped_image_is_unsaved_work() {
    let mut model = Model::new(None);

    drop_files(&mut model, &[png("sample.png", 30, 20)]);

    assert!(model.has_unsaved_changes());
    assert_eq!(model.file_path(), None);
}

// 台紙がないときに複数のファイルを一度にドロップすると、1枚目が台紙になる。ほかのファイルは捨てられ、画像オブジェクトにもならない。
#[test]
fn first_of_several_files_dropped_without_a_sheet_becomes_the_sheet() {
    let mut model = Model::new(None);

    drop_files(
        &mut model,
        &[png("first.png", 30, 20), png("second.png", 50, 40)],
    );

    let sheet = model.sheet().expect("the sheet is made");
    assert_eq!(sheet.size(), SheetSize::new(30, 20).unwrap());
    assert_eq!(sheet.background_image().unwrap().file_name(), "first.png");
    assert!(sheet.objects().is_empty());
}

// 台紙がないときのドロップで、1つ目のファイルが画像でないか、途中で切れた画像か、一辺が16384pxを超える画像なら、台紙はできない。2つ目が画像でも、2つ目は使わない。
#[test]
fn first_file_that_cannot_be_a_sheet_makes_no_sheet() {
    let whole = png("whole.png", 200, 100).bytes;
    for first in [
        file("sample.txt", b"sample"),
        file("cut.png", &whole[..whole.len() / 2]),
        png("wide.png", 16385, 1),
        png("tall.png", 1, 16385),
    ] {
        let name = first.path.clone();
        let mut model = Model::new(None);

        let effects = drop_files(&mut model, &[first, png("second.png", 30, 20)]);

        assert!(model.sheet().is_none(), "{name:?}");
        assert_eq!(effects, [], "{name:?}");
    }
}

// 一辺がちょうど16384pxの画像は、台紙になる。
#[test]
fn image_with_the_largest_side_of_a_sheet_becomes_a_sheet() {
    let mut model = Model::new(None);

    drop_files(&mut model, &[png("wide.png", 16384, 1)]);

    assert_eq!(
        model.sheet().map(|sheet| sheet.size()),
        SheetSize::new(16384, 1).ok()
    );
}

// EXIFの向きが「時計回りに90度回す」のJPEGからできる台紙は、回した後の幅と高さになる。
#[test]
fn sheet_from_a_dropped_jpeg_has_the_size_after_its_exif_orientation() {
    let mut model = Model::new(None);

    drop_files(
        &mut model,
        &[file("sample.jpg", &jpeg_turned_clockwise(30, 20))],
    );

    assert_eq!(
        model.sheet().unwrap().size(),
        SheetSize::new(20, 30).unwrap()
    );
}

// 台紙がないときに出ていた、ファイルを開けなかった知らせは、画像のドロップで台紙ができると消える。画像でないファイルのドロップでは消えない。
#[test]
fn open_failure_is_forgotten_when_a_dropped_image_becomes_the_sheet() {
    let mut model = Model::new(None);
    model.handle(Event::SaveFileRead {
        path: PathBuf::from("broken.zine"),
        bytes: None,
    });

    drop_files(&mut model, &[file("sample.txt", b"sample")]);
    assert_eq!(model.open_failure(), Some(OpenFailure::Unreadable));

    drop_files(&mut model, &[png("sample.png", 30, 20)]);
    assert_eq!(model.open_failure(), None);
}

// ドロップした画像から台紙ができた後は、次にドロップした画像は、いつもどおり画像オブジェクトになる。
#[test]
fn image_dropped_after_the_sheet_is_made_is_added_as_an_object() {
    let mut model = Model::new(None);
    drop_files(&mut model, &[png("first.png", 300, 200)]);

    drop_files(&mut model, &[png("second.png", 30, 20)]);

    let sheet = model.sheet().unwrap();
    assert_eq!(sheet.objects().len(), 1);
    assert_eq!(sheet.background_image().unwrap().file_name(), "first.png");
}

// ファイルを1つも持たないドロップは、台紙がなくても、あっても、何もしない。
#[test]
fn drop_without_files_does_nothing() {
    for mut model in [Model::new(None), model_with_sheet()] {
        let had_sheet = model.sheet().is_some();

        assert_eq!(drop_files(&mut model, &[]), []);

        assert_eq!(model.sheet().is_some(), had_sheet);
    }
}

// 台紙がないときに、一辺が16384pxを超える画像をドロップすると、大きすぎて台紙にできなかったことがモデルに残る。画像でないファイル、途中で切れた画像、台紙にできる画像のドロップでは残らない。1つ目のファイルが画像でなければ、2つ目が大きすぎても残らない。
#[test]
fn only_a_dropped_image_larger_than_a_sheet_is_told_as_too_large() {
    let cut = png("whole.png", 200, 100).bytes[..60].to_vec();
    for (files, is_too_large) in [
        (vec![png("wide.png", 16385, 1)], true),
        (vec![png("tall.png", 1, 16385)], true),
        (vec![png("wide.png", 16384, 1)], false),
        (vec![file("cut.png", &cut)], false),
        (
            vec![file("sample.txt", b"sample"), png("wide.png", 16385, 1)],
            false,
        ),
    ] {
        let mut model = Model::new(None);
        assert!(!model.is_dropped_image_too_large());

        drop_files(&mut model, &files);

        let name = &files[0].path;
        assert_eq!(model.is_dropped_image_too_large(), is_too_large, "{name:?}");
    }
}

// 大きすぎて台紙にできなかったことは、「開く」を押すと忘れられる。台紙ができたときも忘れられる。台紙は、サイズを選んでも、画像をドロップしてもできる。
#[test]
fn too_large_dropped_image_is_forgotten_at_the_next_operation() {
    let operations: [Operation; 3] = [
        ("open", |model| {
            model.handle(Event::OpenPressed);
        }),
        ("size", |model| {
            create_sheet(model, SheetSize::new(30, 20).unwrap());
        }),
        ("drop", |model| {
            drop_files(model, &[png("sample.png", 30, 20)]);
        }),
    ];
    for (name, operate) in operations {
        let mut model = Model::new(None);
        drop_files(&mut model, &[png("wide.png", 16385, 1)]);

        operate(&mut model);

        assert!(!model.is_dropped_image_too_large(), "{name}");
    }
}

// ファイルを開けなかった知らせが出ているときに、大きすぎる画像をドロップすると、開けなかったことは忘れられ、大きすぎることだけが残る。
#[test]
fn too_large_dropped_image_takes_the_place_of_the_open_failure() {
    let mut model = Model::new(None);
    model.handle(Event::SaveFileRead {
        path: PathBuf::from("broken.zine"),
        bytes: None,
    });

    drop_files(&mut model, &[png("wide.png", 16385, 1)]);

    assert_eq!(model.open_failure(), None);
    assert!(model.is_dropped_image_too_large());
}

// 台紙があるときに、一辺が16384pxを超える画像をドロップすると、いつもどおり画像オブジェクトになる。大きすぎるとは言わない。
#[test]
fn large_image_dropped_on_a_sheet_is_not_told_as_too_large() {
    let mut model = model_with_sheet();

    drop_files(&mut model, &[png("wide.png", 16385, 1)]);

    assert!(!model.is_dropped_image_too_large());
    assert_eq!(model.sheet().unwrap().objects().len(), 1);
}

// 画素が多すぎて読み込めない画像も、一辺が16384pxを超えていれば、大きすぎて台紙にできなかったことがモデルに残る。
#[test]
fn image_with_too_many_pixels_to_decode_is_told_as_too_large() {
    let mut bytes = Cursor::new(Vec::new());
    RgbaImage::new(2, 2)
        .write_to(&mut bytes, ImageFormat::Bmp)
        .unwrap();
    let mut bytes = bytes.into_inner();
    bytes[18..22].copy_from_slice(&20000_i32.to_le_bytes());
    bytes[22..26].copy_from_slice(&20000_i32.to_le_bytes());
    let mut model = Model::new(None);

    drop_files(&mut model, &[file("huge.bmp", &bytes)]);

    assert!(model.sheet().is_none());
    assert!(model.is_dropped_image_too_large());
}

// ドロップした画像からできた台紙の保存の既定の名前は、画像のファイル名の最後の点から後ろを`.zine`に替えた名前である。点がないときと、点が先頭にしかないときは、`.zine`を足す。フォルダーは入らず、日本語と空白はそのまま残る。「保存」でも「別名で保存...」でも、閉じる前の「保存」でも同じである。
#[test]
fn sheet_from_a_dropped_image_is_saved_under_the_name_of_the_image() {
    let presses: [(&str, &[Event]); 3] = [
        ("save", &[Event::SavePressed]),
        ("save as", &[Event::SaveAsPressed]),
        (
            "save before leaving",
            &[Event::LeaveRequested(Leave::Quit), Event::LeaveSavePressed],
        ),
    ];
    for (image, name) in [
        ("folder/photo.JPG", "photo.zine"),
        ("archive.tar.png", "archive.tar.zine"),
        ("sample", "sample.zine"),
        ("sample.", "sample.zine"),
        ("a.zine.png", "a.zine.zine"),
        (".png", ".png.zine"),
        ("scan 1.5", "scan 1.zine"),
        ("サンプル 画像.png", "サンプル 画像.zine"),
    ] {
        for (press, events) in &presses {
            let mut model = Model::new(None);
            drop_files(&mut model, &[png(image, 30, 20)]);

            let effects = events
                .iter()
                .flat_map(|event| model.handle(event.clone()))
                .collect::<Vec<_>>();

            assert_eq!(
                asked_name(&effects).as_deref(),
                Some(name),
                "{image}: {press}"
            );
        }
    }
}

// ドロップした画像からできた台紙を、新しい台紙に置き換えると、画像の名前は忘れられ、名前を決めずに保存先を尋ねる。
#[test]
fn new_sheet_forgets_the_name_of_the_dropped_image() {
    let mut model = Model::new(None);
    drop_files(&mut model, &[png("sample.png", 30, 20)]);
    replace_sheet(&mut model, SheetSize::new(30, 20).unwrap());

    let effects = model.handle(Event::SavePressed);

    assert_eq!(asked_name(&effects), None);
}

// 複数のファイルを一度にドロップしてできた台紙の保存の既定の名前は、台紙になった1つ目の画像の名前である。
#[test]
fn first_of_several_dropped_files_names_the_save_file() {
    let mut model = Model::new(None);
    drop_files(
        &mut model,
        &[png("first.png", 30, 20), png("second.png", 50, 40)],
    );

    let effects = model.handle(Event::SavePressed);

    assert_eq!(asked_name(&effects).as_deref(), Some("first.zine"));
}

// ドロップした画像からできた台紙を別の名前で保存した後は、「別名で保存...」の既定の名前は、保存したファイルの名前である。
#[test]
fn saved_file_name_takes_the_place_of_the_name_of_the_dropped_image() {
    let mut model = Model::new(None);
    drop_files(&mut model, &[png("sample.png", 30, 20)]);
    saved_as(&mut model, "folder/other.zine");

    let effects = model.handle(Event::SaveAsPressed);

    assert_eq!(asked_name(&effects).as_deref(), Some("other.zine"));
}

// 台紙の設定のダイアログで背景画像を選んでも、保存の既定の名前は変わらない。画像のドロップでできた台紙では、ドロップした画像の名前のままである。ほかの台紙では、名前を決めない。
#[test]
fn background_image_chosen_later_does_not_name_the_save_file() {
    let mut dropped = Model::new(None);
    drop_files(&mut dropped, &[png("sample.png", 30, 20)]);
    for (mut model, name) in [(dropped, Some("sample.zine")), (model_with_sheet(), None)] {
        let image = png("later.png", 30, 20);
        place(&mut model, &image, BackgroundImageChoice::Actual);

        let effects = model.handle(Event::SavePressed);

        assert_eq!(asked_name(&effects).as_deref(), name);
    }
}

// 保存の名前がまだない台紙に、画像オブジェクトとしてドロップした画像は、保存の既定の名前になる。拡張子は`.zine`に替わる。
#[test]
fn image_dropped_on_a_sheet_without_a_name_names_the_save_file() {
    let mut model = model_with_sheet();
    drop_files(&mut model, &[png("sample.png", 30, 20)]);

    let effects = model.handle(Event::SavePressed);

    assert_eq!(asked_name(&effects).as_deref(), Some("sample.zine"));
}

// 保存の名前がすでにある台紙に、画像オブジェクトとしてドロップした画像は、保存の既定の名前を変えない。画像のドロップでできた台紙でも、先に画像をドロップした台紙でも、同じである。
#[test]
fn image_dropped_on_a_sheet_with_a_name_does_not_rename_the_save_file() {
    let mut made_from_drop = Model::new(None);
    drop_files(&mut made_from_drop, &[png("first.png", 30, 20)]);
    let mut dropped_on = model_with_sheet();
    drop_files(&mut dropped_on, &[png("first.png", 30, 20)]);
    for mut model in [made_from_drop, dropped_on] {
        drop_files(&mut model, &[png("second.png", 30, 20)]);

        let effects = model.handle(Event::SavePressed);

        assert_eq!(asked_name(&effects).as_deref(), Some("first.zine"));
    }
}

// 保存の既定の名前になった画像の追加を元に戻しても、名前は残る。続けて別の画像をドロップしても、最初の画像の名前のままである。
#[test]
fn undoing_the_drop_keeps_the_name_of_the_save_file() {
    let mut model = model_with_sheet();
    drop_files(&mut model, &[png("first.png", 30, 20)]);
    model.handle(Event::UndoPressed { random: 0 });
    assert_eq!(model.sheet().unwrap().objects().len(), 0);
    drop_files(&mut model, &[png("second.png", 30, 20)]);

    let effects = model.handle(Event::SavePressed);

    assert_eq!(asked_name(&effects).as_deref(), Some("first.zine"));
}

// ドロップした画像からできた台紙の後で、保存したファイルを開くと、「別名で保存...」の既定の名前は、開いたファイルの名前である。続けて新しい台紙に置き換えると、画像の名前は戻らず、名前を決めずに保存先を尋ねる。
#[test]
fn opened_file_name_takes_the_place_of_the_name_of_the_dropped_image() {
    let bytes = saved(&mut model_with_sheet());
    let mut model = Model::new(None);
    drop_files(&mut model, &[png("photo.png", 30, 20)]);
    model.handle(Event::SaveFileRead {
        path: PathBuf::from("other.zine"),
        bytes: Some(bytes),
    });

    let effects = model.handle(Event::SaveAsPressed);
    assert_eq!(asked_name(&effects).as_deref(), Some("other.zine"));

    replace_sheet(&mut model, SheetSize::new(30, 20).unwrap());
    let effects = model.handle(Event::SavePressed);
    assert_eq!(asked_name(&effects), None);
}

// ドロップした画像からできた台紙の初めての保存に失敗しても、保存のダイアログを取り消しても、次の「保存」の既定の名前は、画像の名前のままである。
#[test]
fn name_of_the_dropped_image_stays_after_a_failed_or_cancelled_save() {
    let operations: [Operation; 2] = [
        ("failed", |model| {
            written(model, false);
            assert!(model.has_save_failed());
        }),
        ("cancelled", |model| {
            model.handle(Event::SaveCancelled);
        }),
    ];
    for (name, operate) in operations {
        let mut model = Model::new(None);
        drop_files(&mut model, &[png("photo.png", 30, 20)]);
        model.handle(Event::SavePressed);

        operate(&mut model);

        let effects = model.handle(Event::SavePressed);
        assert_eq!(
            asked_name(&effects).as_deref(),
            Some("photo.zine"),
            "{name}"
        );
    }
}
