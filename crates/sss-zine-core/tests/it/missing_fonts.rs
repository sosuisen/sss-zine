use std::path::PathBuf;

use sss_zine_core::{Event, Model};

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
