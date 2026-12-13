use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::sheet_view::{Area, area_of, drop_files, label_area, plain_png, show_sheet};
use super::text::add_sample_text;

const FONT_SIZE: &str = "フォントサイズ";
const RED: [u8; 3] = [255, 0, 0];

struct Field {
    text: String,
    area: Area,
}

fn font_size_fields(runner: &TestingRunner) -> Vec<Field> {
    runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::TextInput).then(|| Field {
            text: accessibility.builder.label().unwrap_or_default().to_owned(),
            area: area_of(&node),
        })
    })
}

fn field_text(runner: &TestingRunner) -> String {
    let mut fields = font_size_fields(runner).into_iter();
    let field = fields.next().expect("missing the font size field");
    assert!(fields.next().is_none(), "more than one font size field");
    field.text
}

// フォントサイズの入力欄は、テキストオブジェクトを選択している間だけ、ツールバーに出る。入力欄には、そのテキストオブジェクトのフォントサイズが入っている。
#[test]
fn font_size_field_shows_the_size_of_the_selected_text_object_only() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    assert!(font_size_fields(&runner).is_empty());
    assert!(label_area(&runner, |text| text == FONT_SIZE).is_none());

    add_sample_text(&mut runner);
    assert_eq!(field_text(&runner), "32");
    let label = label_area(&runner, |text| text == FONT_SIZE).expect("missing the label");
    let field = &font_size_fields(&runner)[0].area;
    assert!(label.right() <= field.left, "{label:?} {field:?}");

    drop_files(
        &mut runner,
        &[plain_png(dir.path(), "sample.png", 20, RED)],
        (100., 100.),
    );
    assert!(font_size_fields(&runner).is_empty());
}
