use std::path::PathBuf;

use sss_zine_core::{Event, Model};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, SheetSize, read_zine};

use super::creating::replace_sheet;
use super::font_family::change_font_family;
use super::images::model_with_sheet;
use super::saving::saved;
use super::text::add_text;

fn file_with_fonts(fonts: &[Option<&str>]) -> Vec<u8> {
    let mut model = model_with_sheet();
    for font in fonts {
        add_text(&mut model);
        change_font_family(&mut model, *font);
    }
    saved(&mut model)
}

fn model_knowing(families: &[&str]) -> Model {
    let mut model = Model::new(None);
    model.handle(Event::FontFamiliesFound(
        families.iter().map(|family| (*family).to_owned()).collect(),
    ));
    model
}

fn open(model: &mut Model, bytes: Vec<u8>) {
    model.handle(Event::SaveFileRead {
        path: PathBuf::from("sample.zine"),
        bytes: Some(bytes),
    });
}

// ファイルを開くと、テキストオブジェクトのフォントのうち、機械にないものの名前を持つ。同じ名前は1回だけで、フォントの指定のないテキストオブジェクトは数えない。
#[test]
fn opened_file_gives_the_fonts_that_the_machine_does_not_have() {
    let mut model = model_knowing(&["Sample Sans"]);
    let file = file_with_fonts(&[
        Some("Sample Sans"),
        Some("No Such Font Sample"),
        None,
        Some("No Such Font Sample"),
        Some("Another Missing Sample"),
    ]);

    open(&mut model, file);

    assert_eq!(
        model.missing_fonts(),
        ["No Such Font Sample", "Another Missing Sample"]
    );
}

// 機械のフォントの一覧を知らないときは、ないフォントを知らせない。
#[test]
fn no_font_is_missing_without_the_fonts_of_the_machine() {
    let mut model = Model::new(None);

    open(&mut model, file_with_fonts(&[Some("No Such Font Sample")]));

    assert!(model.missing_fonts().is_empty());
}

// 知らせを閉じると、ないフォントの名前は消える。台紙のフォントの名前は、そのままである。
#[test]
fn closing_the_notice_forgets_the_missing_fonts() {
    let mut model = model_knowing(&["Sample Sans"]);
    open(&mut model, file_with_fonts(&[Some("No Such Font Sample")]));

    model.handle(Event::MissingFontsClosed);

    assert!(model.missing_fonts().is_empty());
    let text = model.sheet().unwrap().objects()[0].as_text().unwrap();
    assert_eq!(text.font_family(), Some("No Such Font Sample"));
}

// 新しい台紙を作ると、前のファイルのないフォントの知らせは消える。
#[test]
fn new_sheet_forgets_the_missing_fonts() {
    let mut model = model_knowing(&["Sample Sans"]);
    open(&mut model, file_with_fonts(&[Some("No Such Font Sample")]));

    replace_sheet(&mut model, SheetSize::new(640, 480).unwrap());

    assert!(model.missing_fonts().is_empty());
}

// 別のファイルを開くと、ないフォントの名前は、そのファイルのものに替わる。
#[test]
fn opening_another_file_tells_only_its_missing_fonts() {
    let mut model = model_knowing(&["Sample Sans"]);
    open(&mut model, file_with_fonts(&[Some("No Such Font Sample")]));

    open(
        &mut model,
        file_with_fonts(&[Some("Another Missing Sample")]),
    );

    assert_eq!(model.missing_fonts(), ["Another Missing Sample"]);
}

// 別のファイルのフォントがすべて機械にあれば、前のファイルのないフォントは知らせない。
#[test]
fn opening_a_file_with_all_its_fonts_forgets_the_missing_fonts() {
    let mut model = model_knowing(&["Sample Sans"]);
    open(&mut model, file_with_fonts(&[Some("No Such Font Sample")]));

    open(&mut model, file_with_fonts(&[Some("Sample Sans"), None]));

    assert!(model.missing_fonts().is_empty());
}

// フォントの名前の大文字と小文字は、同じに数える。機械に`Sample Sans`があれば、`sample sans`のフォントは、ないと知らせない。
#[test]
fn font_differing_only_in_case_is_not_missing() {
    let mut model = model_knowing(&["Sample Sans"]);

    open(&mut model, file_with_fonts(&[Some("sample SANS")]));

    assert!(model.missing_fonts().is_empty());
}

// ないフォントの名前は、開いて保存しても、保存のファイルに残る。
#[test]
fn missing_font_stays_in_the_file_saved_again() {
    let mut model = model_knowing(&["Sample Sans"]);
    open(&mut model, file_with_fonts(&[Some("No Such Font Sample")]));
    model.handle(Event::MissingFontsClosed);

    let read = read_zine(&saved(&mut model), MAX_SAVE_FILE_SIZE).unwrap();

    let text = read.objects()[0].as_text().unwrap();
    assert_eq!(text.font_family(), Some("No Such Font Sample"));
}
