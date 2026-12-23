use std::path::PathBuf;

use sss_zine_core::{Event, Model, OpenFailure};
use sss_zine_document::SheetSize;

use super::creating::replace_sheet;
use super::images::{model_with_sheet, png};
use super::overwriting::{saved_as, saved_model};
use super::saving::{model_with_image_and_selected_text, saved, written};
use super::sheet_from_drop::drop_files;

fn open(model: &mut Model, path: &str, bytes: Option<Vec<u8>>) {
    model.handle(Event::SaveFileRead {
        path: PathBuf::from(path),
        bytes,
    });
}

// 開いているファイルがない間、窓のタイトルは「sss-zine」である。台紙がないとき、サイズを選んで台紙を作ったとき、画像のドロップで台紙を作ったときである。
#[test]
fn window_title_is_the_name_of_the_app_while_no_file_is_open() {
    let mut dropped = Model::new(None);
    drop_files(&mut dropped, &[png("sample.png", 30, 20)]);

    for model in [Model::new(None), model_with_sheet(), dropped] {
        assert_eq!(model.window_title(), "sss-zine");
    }
}

// 保存したファイルを開くと、窓のタイトルは、フォルダーを除いたファイル名と、アプリの名前になる。日本語と空白は、そのまま出る。
#[test]
fn window_title_has_the_name_of_the_opened_file() {
    let bytes = saved(&mut model_with_image_and_selected_text());
    for (path, title) in [
        ("folder/sample.zine", "sample.zine - sss-zine"),
        ("サンプル 1.zine", "サンプル 1.zine - sss-zine"),
    ] {
        let mut model = Model::new(None);

        open(&mut model, path, Some(bytes.clone()));

        assert_eq!(model.window_title(), title);
    }
}

// 初めて保存すると、窓のタイトルに、そのファイルの名前が出る。別の名前で保存すると、新しいファイルの名前に変わる。
#[test]
fn window_title_follows_the_saved_file() {
    let mut model = model_with_sheet();

    saved_as(&mut model, "folder/sample.zine");
    assert_eq!(model.window_title(), "sample.zine - sss-zine");

    saved_as(&mut model, "folder/other.zine");
    assert_eq!(model.window_title(), "other.zine - sss-zine");
}

// 新しい台紙に置き換えると、窓のタイトルは「sss-zine」に戻る。
#[test]
fn window_title_of_a_new_sheet_has_no_file_name() {
    let mut model = saved_model();

    replace_sheet(&mut model, SheetSize::new(30, 20).unwrap());

    assert_eq!(model.window_title(), "sss-zine");
}

// 初めての保存に失敗しても、別のファイルを開けなくても、窓のタイトルは変わらない。
#[test]
fn window_title_stays_after_a_failed_save_or_open() {
    let mut unsaved = model_with_sheet();
    written(&mut unsaved, false);
    assert!(unsaved.has_save_failed());
    assert_eq!(unsaved.window_title(), "sss-zine");

    let mut model = saved_model();
    open(&mut model, "broken.zine", None);
    assert_eq!(model.open_failure(), Some(OpenFailure::Unreadable));
    assert_eq!(model.window_title(), "sample.zine - sss-zine");
}
