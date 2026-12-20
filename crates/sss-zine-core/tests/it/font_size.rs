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

// フォントサイズは、入力欄の文字列から作られる。1と10000も、フォントサイズになる。
#[test]
fn font_size_is_parsed_from_the_text_of_the_field() {
    for (text, size) in [("24", 24), ("1", 1), ("10000", 10000)] {
        assert_eq!(FontSize::parse(text).unwrap().get(), size, "{text:?}");
    }
}

// 1から10000までの整数でない文字列は、フォントサイズにならない。
#[test]
fn text_that_is_not_a_whole_number_from_1_to_10000_is_rejected() {
    for text in [
        "",
        " ",
        "0",
        "10001",
        "12a",
        "-3",
        "+3",
        "1.5",
        " 12",
        "12 ",
        "4294967296",
    ] {
        assert!(FontSize::parse(text).is_err(), "{text:?}");
    }
}

// 全角の数字は、半角の数字として読まれる。日本語のIMEがオンのまま打った数を、そのまま使えるようにするためである。
#[test]
fn full_width_digits_are_read_as_a_font_size() {
    assert_eq!(FontSize::parse("４８").unwrap().get(), 48);
    assert_eq!(FontSize::parse("1０").unwrap().get(), 10);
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
