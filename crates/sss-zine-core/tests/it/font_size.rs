use sss_zine_core::{Model, Selection, TextSelectedEvent};
use sss_zine_document::{FontSize, MAX_SAVE_FILE_SIZE, read_zine};

use super::images::{drop_at, images_of, model_with_sheet, png};
use super::saving::saved;
use super::text::{add_text, texts_of};

fn change_font_size(model: &mut Model, text: &str) {
    model
        .selected_text_mut()
        .expect("a text object is selected")
        .handle(TextSelectedEvent::FontSizeChanged(
            FontSize::parse(text).unwrap(),
        ));
}

fn font_sizes(model: &Model) -> Vec<u32> {
    texts_of(model)
        .iter()
        .map(|text| text.font_size())
        .collect()
}

// フォントサイズが変わるのは、選択されているテキストオブジェクトだけである。ほかのオブジェクト、文字、枠、選択は変わらない。画像、テキストオブジェクト、テキストオブジェクトの順に足して、最後のテキストオブジェクトのフォントサイズを変える。
#[test]
fn font_size_changes_only_on_the_selected_text_object() {
    let mut model = model_with_sheet();
    drop_at(&mut model, &png("sample.png", 20, 10), 500., 400.);
    add_text(&mut model);
    let selected = add_text(&mut model);
    let image = images_of(&model)[0].clone();
    let before = texts_of(&model);

    change_font_size(&mut model, "48");

    assert_eq!(font_sizes(&model), [32, 48]);
    let after = texts_of(&model);
    assert_eq!(after[0], before[0]);
    assert_eq!(after[1].text(), before[1].text());
    assert_eq!(
        (
            after[1].x(),
            after[1].y(),
            after[1].width(),
            after[1].height()
        ),
        (
            before[1].x(),
            before[1].y(),
            before[1].width(),
            before[1].height()
        )
    );
    assert_eq!(images_of(&model), [image]);
    assert_eq!(model.selection(), Selection::TextSelected(selected));
}

// フォントサイズを変えたテキストオブジェクトは、新しいフォントサイズで保存される。保存の中身を読み解いて確かめる。
#[test]
fn changed_font_size_is_saved() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    change_font_size(&mut model, "1000");

    let read = read_zine(&saved(&mut model), MAX_SAVE_FILE_SIZE).unwrap();

    assert_eq!(read.objects()[0].as_text().unwrap().font_size(), 1000);
}
