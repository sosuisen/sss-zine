use std::time::Duration;

use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::saving::{FakeDialog, press_save, says_that_the_save_failed, show};
use super::selection::frame_areas;
use super::sheet_view::{Area, area_of, drop_files, label_area, plain_png, sheet_area, show_sheet};
use super::text::{add_sample_text, click, items};
use super::typing::{compose, type_characters};

const DEFAULT_FONT: &str = "既定のフォント";
const TEXT_OBJECT: &str = "テキストのオブジェクト";
const RED: [u8; 3] = [255, 0, 0];

struct Menu {
    shown: String,
    area: Area,
}

fn menus(runner: &TestingRunner) -> Vec<Menu> {
    runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::ComboBox).then(|| Menu {
            shown: accessibility.builder.label().unwrap_or_default().to_owned(),
            area: area_of(&node),
        })
    })
}

fn menu(runner: &TestingRunner) -> Menu {
    let mut menus = menus(runner).into_iter();
    let menu = menus.next().expect("missing the font menu");
    assert!(menus.next().is_none(), "more than one font menu");
    menu
}

struct Row {
    name: String,
    font_families: Vec<String>,
    area: Area,
}

fn rows(runner: &TestingRunner) -> Vec<Row> {
    runner.find_many(|node, element| {
        if element.accessibility().builder.role() != AccessibilityRole::ListBoxOption {
            return None;
        }
        let label = Label::try_downcast(element)?;
        Some(Row {
            name: label.text.to_string(),
            font_families: label
                .text_style_data
                .font_families
                .iter()
                .map(ToString::to_string)
                .collect(),
            area: area_of(&node),
        })
    })
}

fn open_menu(runner: &mut TestingRunner) {
    let center = menu(runner).area.center();
    click(runner, center);
    runner.sync_and_update();
}

fn choose(runner: &mut TestingRunner, name: &str) {
    open_menu(runner);
    let row = rows(runner)
        .into_iter()
        .find(|row| row.name == name)
        .unwrap_or_else(|| panic!("missing the row: {name}"));
    click(runner, row.area.center());
    runner.sync_and_update();
}

fn shown_font_families(runner: &TestingRunner) -> Vec<Vec<String>> {
    runner.find_many(|_, element| {
        if element.accessibility().builder.label() != Some(TEXT_OBJECT) {
            return None;
        }
        let paragraph = Paragraph::try_downcast(element)?;
        Some(
            paragraph
                .text_style_data
                .font_families
                .iter()
                .map(ToString::to_string)
                .collect(),
        )
    })
}

type Close = fn(&mut TestingRunner);

// フォントのメニューは、テキストオブジェクトを選択している間だけ、ツールバーのフォントサイズの入力欄の右に出る。新しいテキストオブジェクトでは、「既定のフォント」と出る。
#[test]
fn font_menu_shows_the_font_of_the_selected_text_object_only() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    assert!(menus(&runner).is_empty());

    add_sample_text(&mut runner);
    let menu = menu(&runner);
    assert_eq!(menu.shown, DEFAULT_FONT);
    let unit = label_area(&runner, |text| text == "px").expect("missing the font size field");
    assert!(unit.right() <= menu.area.left, "{unit:?} {:?}", menu.area);

    drop_files(
        &mut runner,
        &[plain_png(dir.path(), "sample.png", 20, RED)],
        (100., 100.),
    );
    assert!(menus(&runner).is_empty());
}

// メニューを押すと、一覧が開く。先頭は「既定のフォント」の行で、その下に、フォントが名前の順に並ぶ。大文字と小文字は区別しない。各行は、そのフォントで名前を描く。「既定のフォント」の行は、フォントを指定しない。
#[test]
fn opened_menu_lists_the_default_font_and_the_families_by_name() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    assert!(rows(&runner).is_empty());

    open_menu(&mut runner);

    let rows = rows(&runner);
    let names: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(
        names,
        [DEFAULT_FONT, "another Sans", "Mono Sample", "Sample Serif"]
    );
    let families: Vec<Vec<String>> = rows.iter().map(|row| row.font_families.clone()).collect();
    assert_eq!(
        families,
        [
            vec![],
            vec!["another Sans".to_owned()],
            vec!["Mono Sample".to_owned()],
            vec!["Sample Serif".to_owned()]
        ]
    );
    assert!(
        rows.windows(2)
            .all(|pair| pair[0].area.top < pair[1].area.top)
    );
}

// 一覧の行を押すと、選択されているテキストオブジェクトの文字が、そのフォントで描かれる。メニューには、そのフォントの名前が出る。一覧は閉じる。
#[test]
fn chosen_row_changes_the_font_of_the_selected_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    assert_eq!(shown_font_families(&runner), [Vec::<String>::new()]);

    choose(&mut runner, "Mono Sample");

    assert_eq!(shown_font_families(&runner), [["Mono Sample"]]);
    assert_eq!(menu(&runner).shown, "Mono Sample");
    assert!(rows(&runner).is_empty());
}

// 「既定のフォント」の行を押すと、テキストオブジェクトのフォントの指定がなくなる。メニューには「既定のフォント」と出る。
#[test]
fn default_font_row_removes_the_font_of_the_selected_text_object() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    choose(&mut runner, "Sample Serif");

    choose(&mut runner, DEFAULT_FONT);

    assert_eq!(shown_font_families(&runner), [Vec::<String>::new()]);
    assert_eq!(menu(&runner).shown, DEFAULT_FONT);
}

// 一覧を開いても、テキストオブジェクトの選択は外れない。開いている間に打った文字と、日本語入力の変換中の文字は、テキストオブジェクトの文字に入らない。
#[test]
fn open_menu_keeps_the_text_object_selected_and_keeps_keys_out_of_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);

    open_menu(&mut runner);
    type_characters(&mut runner, "a");
    compose(&mut runner, "あ");

    assert!(items(&runner)[0].is_selected);
    assert_eq!(frame_areas(&runner).len(), 1);
    assert_eq!(items(&runner)[0].name, "テキスト");
    assert_eq!(rows(&runner).len(), 4);
}

// 行を選ぶか、Escを押すか、一覧の外の台紙をクリックすると、一覧は閉じ、フォーカスは、選択されているテキストオブジェクトに戻る。その後に打った文字は、テキストオブジェクトの文字に足される。
#[test]
fn focus_returns_to_the_text_object_when_the_menu_is_closed() {
    let close: [(&str, Close); 3] = [
        ("choose", |runner| {
            let row = rows(runner).remove(1);
            click(runner, row.area.center());
        }),
        ("escape", |runner| {
            runner.press_key(Key::Named(NamedKey::Escape));
            runner.poll(Duration::from_millis(10), Duration::from_millis(300));
        }),
        ("click", |runner| {
            let sheet = sheet_area(runner);
            click(runner, (sheet.right() - 5., sheet.bottom() - 5.));
        }),
    ];
    for (name, close) in close {
        let dir = TempDir::new().unwrap();
        let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
        add_sample_text(&mut runner);
        open_menu(&mut runner);

        close(&mut runner);
        type_characters(&mut runner, "a");

        assert!(rows(&runner).is_empty(), "{name}");
        assert_eq!(items(&runner)[0].name, "テキストa", "{name}");
        assert!(items(&runner)[0].is_selected, "{name}");
    }
}

// 今のフォントの行を選んでも、何も変わらないので、「保存できませんでした」の表示は消えない。別のフォントを選ぶと消える。
#[test]
fn choosing_the_current_font_keeps_the_save_failure_message() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("missing").join("sample.zine"));
    let mut runner = show(&dir, &dialog);
    add_sample_text(&mut runner);
    press_save(&mut runner);
    assert!(says_that_the_save_failed(&runner));

    choose(&mut runner, DEFAULT_FONT);
    assert!(says_that_the_save_failed(&runner));

    choose(&mut runner, "Sample Serif");
    assert!(!says_that_the_save_failed(&runner));
}
