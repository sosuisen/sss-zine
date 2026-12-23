use sss_zine_render::Resources;
use std::{
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_document::{MAX_SAVE_FILE_SIZE, read_zine};
use sss_zine_ui::{AppExit, FontFamilies, MenuBar, MenuCommand};
use tempfile::TempDir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::font_size::font_size_fields;
use super::format_dialog::drag as drag_by;
use super::format_spacing::dialog_area;
use super::keyboard;
use super::leaving::press_discard;
use super::modal_focus::focus_like_a_window;
use super::saving::{FakeDialog, press_save, says_that_the_save_failed, show};
use super::selection::{click_item, frame_areas};
use super::sheet_size_dialog::send_in_one_batch;
use super::sheet_view::{
    Area, area_of, cancelled_dialogs, drop_files, label_area, painted_color, plain_png, sheet_area,
    show_sheet, show_sheet_at_display_scale, show_sheet_with_fonts, show_sheet_with_fonts_in,
    show_sheet_with_menu_bar,
};
use super::text::{add_sample_text, click, items, press_add_text};
use super::typing::{compose, shown_text_objects, type_characters};
use super::waiting::{settle, wait_for_the_text_focus, wait_until};

const DEFAULT_FONT: &str = "既定のフォント";
const OPEN: &str = "開く";
const MISSING_FONT: &str = "No Such Font Sample";
const RED: [u8; 3] = [255, 0, 0];

struct Menu {
    shown: String,
    area: Area,
}

fn menus(runner: &TestingRunner) -> Vec<Menu> {
    let dialog = runner.find(|node, element| {
        let builder = &element.accessibility().builder;
        (builder.role() == AccessibilityRole::Dialog && builder.label() == Some(TITLE))
            .then(|| area_of(&node))
    });
    runner.find_many(|node, element| {
        let builder = &element.accessibility().builder;
        let area = area_of(&node);
        let is_in_the_dialog = dialog.is_some_and(|dialog| dialog.contains(area.center()));
        (builder.role() == AccessibilityRole::ComboBox && is_in_the_dialog).then(|| Menu {
            shown: builder.label().unwrap_or_default().to_owned(),
            area,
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
    let options: Vec<(String, Area)> = runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::ListBoxOption)
            .then(|| Some((accessibility.builder.label()?.to_owned(), area_of(&node))))
            .flatten()
    });
    runner.find_many(|node, element| {
        let label = Label::try_downcast(element)?;
        let area = area_of(&node);
        if !options
            .iter()
            .any(|(name, option)| *name == *label.text && option.contains(area.center()))
        {
            return None;
        }
        Some(Row {
            name: label.text.to_string(),
            font_families: label
                .text_style_data
                .font_families
                .iter()
                .map(ToString::to_string)
                .collect(),
            area,
        })
    })
}

fn open_menu(runner: &mut TestingRunner) {
    let center = menu(runner).area.center();
    click(runner, center);
    runner.sync_and_update();
}

pub(super) fn choose(runner: &mut TestingRunner, name: &str) {
    open_menu(runner);
    let row = rows(runner)
        .into_iter()
        .find(|row| row.name == name)
        .unwrap_or_else(|| panic!("missing the row: {name}"));
    click(runner, row.area.center());
    runner.sync_and_update();
}

fn shown_font_families(runner: &TestingRunner) -> Vec<Vec<String>> {
    shown_text_objects(runner, |shown| {
        shown
            .text
            .font_family()
            .map(str::to_owned)
            .into_iter()
            .collect()
    })
}

type Close = fn(&mut TestingRunner);

// フォントのメニューは、テキストオブジェクトを選択している間だけ、書式のダイアログに出る。新しいテキストオブジェクトでは、「既定のフォント」と出る。
#[test]
fn font_menu_shows_the_font_of_the_selected_text_object_only() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    assert!(menus(&runner).is_empty());

    add_sample_text(&mut runner);
    let menu = menu(&runner);
    assert_eq!(menu.shown, DEFAULT_FONT);

    drop_files(
        &mut runner,
        &[plain_png(dir.path(), "sample.png", 20, RED)],
        (100., 100.),
    );
    assert!(menus(&runner).is_empty());
}

// フォントのメニューの高さは、書式のダイアログのフォントサイズの欄の高さと同じである。メニューの上下の余白は、コンパクトな欄と同じに小さい。
#[test]
fn font_menu_is_as_tall_as_the_font_size_field() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);

    let menu = menu(&runner).area;

    let field = font_size_fields(&runner).remove(0).area;
    assert!(
        (menu.height - field.height).abs() <= 1.,
        "{menu:?} {field:?}"
    );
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

// 開いた一覧では、フォントの1つの行が、画面の読み上げに1つの選択肢として見え、その名前はフォントの名前である。
#[test]
fn each_font_row_is_one_option_for_the_screen_reader() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);

    open_menu(&mut runner);

    let options: Vec<String> = runner.find_many(|_, element| {
        let accessibility = element.accessibility();
        (accessibility.builder.role() == AccessibilityRole::ListBoxOption)
            .then(|| accessibility.builder.label().unwrap_or_default().to_owned())
    });
    assert_eq!(
        options,
        [DEFAULT_FONT, "another Sans", "Mono Sample", "Sample Serif"]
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

// メニューでフォントを選んでから「テキストを追加」を押すと、新しいテキストオブジェクトの文字は、そのフォントで描かれる。メニューにも、そのフォントの名前が出る。
#[test]
fn text_object_added_after_choosing_a_font_has_that_font() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    choose(&mut runner, "Sample Serif");

    add_sample_text(&mut runner);

    assert_eq!(
        shown_font_families(&runner),
        [["Sample Serif"], ["Sample Serif"]]
    );
    assert_eq!(menu(&runner).shown, "Sample Serif");
}

// テキストオブジェクトの今のフォントの行を選んでも、そのフォントを覚える。後から「テキストを追加」で足すテキストオブジェクトは、そのフォントで始まる。上の項目が、後から足したテキストオブジェクトである。
#[test]
fn choosing_the_row_of_the_current_font_remembers_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    choose(&mut runner, "Sample Serif");
    add_sample_text(&mut runner);
    choose(&mut runner, "Mono Sample");
    click_item(&mut runner, 1);

    choose(&mut runner, "Sample Serif");
    add_sample_text(&mut runner);

    assert_eq!(
        shown_font_families(&runner),
        [["Sample Serif"], ["Mono Sample"], ["Sample Serif"]]
    );
}

fn is_drawn_like_a_text_without_a_font(runner: &TestingRunner) -> bool {
    let boxes = shown_text_objects(runner, |shown| {
        let end = shown.text.text().encode_utf16().count();
        let resources = Resources::with_system_fonts();
        let mut plain = shown.text.clone();
        plain.set_font_family(None);
        let drawn = shown.layout().geometry().cell_boxes((0, end));
        let expected = resources.text_layout(&plain, shown.scale);
        !drawn.is_empty() && drawn == expected.geometry().cell_boxes((0, end))
    });
    boxes == [true]
}

fn shown_parts(runner: &TestingRunner) -> Vec<Vec<String>> {
    shown_text_objects(runner, |shown| {
        let units: Vec<u16> = shown.text.text().encode_utf16().collect();
        let composing = shown
            .composing
            .map(|(from, to)| String::from_utf16_lossy(&units[from..to]));
        [shown.text.text().to_owned()]
            .into_iter()
            .chain(composing)
            .collect()
    })
}

// 一覧を開いても、テキストオブジェクトの選択は外れない。開いている間に打った文字と、日本語入力の変換中の文字は、テキストオブジェクトに出ない。変換中の文字は、テキストオブジェクトの文字に足されて下線が付くので、文字が元のままで、変換中の文字がないことを確かめる。
#[test]
fn open_menu_keeps_the_text_object_selected_and_keeps_keys_out_of_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);

    open_menu(&mut runner);
    type_characters(&mut runner, "a");
    compose(&mut runner, "あ");

    assert_eq!(shown_parts(&runner), [["テキスト"]]);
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
        wait_for_the_text_focus(&mut runner);
        type_characters(&mut runner, "a");
        wait_until(&mut runner, "a in the text", |runner| {
            items(runner)[0].name == "テキストa"
        });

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

// パネルで別のテキストオブジェクトを選択すると、メニューは、そのテキストオブジェクトのフォントになる。上の項目が、後から足したテキストオブジェクトである。
#[test]
fn font_menu_follows_the_text_object_selected_in_the_panel() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    add_sample_text(&mut runner);
    choose(&mut runner, "Mono Sample");

    click_item(&mut runner, 1);
    assert_eq!(menu(&runner).shown, DEFAULT_FONT);

    click_item(&mut runner, 0);
    assert_eq!(menu(&runner).shown, "Mono Sample");
    assert_eq!(
        shown_font_families(&runner),
        [vec![], vec!["Mono Sample".to_owned()]]
    );
}

// 一覧が開いている間にメニューをもう一度押すと、一覧は閉じる。
#[test]
fn pressing_the_open_menu_closes_the_list() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    open_menu(&mut runner);
    assert_eq!(rows(&runner).len(), 4);

    open_menu(&mut runner);

    assert!(rows(&runner).is_empty());
}

fn file_with_a_font(dir: &Path, family: &str) -> PathBuf {
    let manifest = format!(
        r#"{{"version": 1, "sheet": {{"width": 600, "height": 400}}, "objects": [{{"type": "text", "x": 0, "y": 0, "width": 400, "height": 100, "font_size": 32, "font_family": "{family}", "text": "文字"}}]}}"#
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.as_bytes()).unwrap();
    let path = dir.join("font.zine");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

// この機械にないフォントのテキストオブジェクトを開くと、メニューには、そのフォントの名前が出る。選んだテキストの文字は、フォントを指定しないテキストと同じく、既定のフォントで描く。テキストオブジェクトを足して上書きで保存しても、名前は残る。
#[test]
fn font_missing_from_the_computer_keeps_its_name() {
    let dir = TempDir::new().unwrap();
    let saved = file_with_a_font(dir.path(), MISSING_FONT);
    let dialog = FakeDialog::default();
    dialog.open(Some(saved.clone()));
    let mut runner = show(&dir, &dialog);

    let open = label_area(&runner, |text| text == OPEN).expect("missing the open button");
    click(&mut runner, open.center());
    press_discard(&mut runner);
    runner.sync_and_update();
    click_item(&mut runner, 0);

    assert_eq!(menu(&runner).shown, MISSING_FONT);
    assert!(is_drawn_like_a_text_without_a_font(&runner));
    press_add_text(&mut runner);
    press_save(&mut runner);
    let read = read_zine(&fs::read(saved).unwrap(), MAX_SAVE_FILE_SIZE).unwrap();
    assert_eq!(
        read.objects()[0].as_text().unwrap().font_family(),
        Some(MISSING_FONT)
    );
}

fn many_fonts(dir: &Path) -> TestingRunner {
    let families = FontFamilies::new((1..=30).map(|number| format!("Sample {number:02}")));
    let mut runner = show_sheet_with_fonts(dir, families);
    add_sample_text(&mut runner);
    open_menu(&mut runner);
    runner
}

// 一覧の中でボタンを押し、一覧の中で離しても、一覧は閉じない。一覧の右の端のスクロールバーをドラッグして確かめる。
#[test]
fn dragging_inside_the_list_keeps_it_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = many_fonts(dir.path());
    let first = rows(&runner)[0].area;
    let from = (f64::from(first.left + 265.), f64::from(first.top + 5.));

    runner.move_cursor(from);
    runner.press_cursor(from);
    runner.move_cursor((from.0, from.1 + 150.));
    runner.release_cursor((from.0, from.1 + 150.));
    runner.sync_and_update();

    assert!(!rows(&runner).is_empty());
}

// 一覧の右の端のスクロールバーの溝をクリックしても、一覧は閉じない。
#[test]
fn clicking_the_scrollbar_track_keeps_the_list_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = many_fonts(dir.path());
    let first = rows(&runner)[0].area;
    let at = (f64::from(first.left + 266.), f64::from(first.top + 300.));

    runner.move_cursor(at);
    runner.click_cursor(at);
    settle(&mut runner);

    assert!(!rows(&runner).is_empty());
}

// 一覧の外でボタンを押すと、離す前に、一覧は閉じる。
#[test]
fn press_outside_the_list_closes_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = many_fonts(dir.path());
    let sheet = sheet_area(&runner);

    runner.press_cursor((
        f64::from(sheet.right() - 5.),
        f64::from(sheet.bottom() - 5.),
    ));
    wait_until(&mut runner, "the list closed", |runner| {
        rows(runner).is_empty()
    });

    assert!(rows(&runner).is_empty());
}

// 一覧が開いている間に、EnterかSpaceを押すと、一覧は閉じる。フォーカスは、テキストオブジェクトに戻る。
#[test]
fn enter_or_space_closes_the_open_list() {
    for key in [Key::Named(NamedKey::Enter), Key::Character(" ".to_owned())] {
        let dir = TempDir::new().unwrap();
        let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
        add_sample_text(&mut runner);
        open_menu(&mut runner);

        runner.press_key(key.clone());
        wait_for_the_text_focus(&mut runner);
        type_characters(&mut runner, "a");
        wait_until(&mut runner, "a in the text", |runner| {
            items(runner)[0].name == "テキストa"
        });

        assert!(rows(&runner).is_empty(), "{key:?}");
        assert_eq!(items(&runner)[0].name, "テキストa", "{key:?}");
    }
}

// 一覧が開いている間に、↑か↓を押しても、一覧は閉じない。
#[test]
fn arrow_keys_keep_the_list_open() {
    for key in [NamedKey::ArrowDown, NamedKey::ArrowUp] {
        let dir = TempDir::new().unwrap();
        let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
        add_sample_text(&mut runner);
        open_menu(&mut runner);

        runner.press_key(Key::Named(key));
        settle(&mut runner);

        assert_eq!(rows(&runner).len(), 4, "{key:?}");
    }
}

fn mouse(name: MouseEventName, at: (f32, f32)) -> PlatformEvent {
    PlatformEvent::Mouse {
        name,
        cursor: (f64::from(at.0), f64::from(at.1)).into(),
        button: Some(MouseButton::Left),
    }
}

fn choose_while_selecting_the_newer_text_object(row_first: bool) -> Vec<Option<String>> {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let file = dir.path().join("fonts.zine");
    dialog.answer(file.clone());
    let mut runner = show(&dir, &dialog);
    add_sample_text(&mut runner);
    add_sample_text(&mut runner);
    click_item(&mut runner, 1);
    open_menu(&mut runner);
    let row = rows(&runner)
        .into_iter()
        .find(|row| row.name == "Mono Sample")
        .expect("missing the row: Mono Sample")
        .area
        .center();
    let newer = items(&runner)[0].area.center();
    let (first, second) = if row_first {
        (row, newer)
    } else {
        (newer, row)
    };

    send_in_one_batch(
        &mut runner,
        vec![
            mouse(MouseEventName::MouseDown, first),
            mouse(MouseEventName::MouseDown, second),
        ],
    );
    send_in_one_batch(
        &mut runner,
        vec![
            mouse(MouseEventName::MouseUp, first),
            mouse(MouseEventName::MouseUp, second),
        ],
    );

    assert!(
        items(&runner)[0].is_selected,
        "the newer text object is not selected"
    );
    press_save(&mut runner);
    let read = read_zine(&fs::read(file).unwrap(), MAX_SAVE_FILE_SIZE).unwrap();
    read.objects()
        .iter()
        .map(|object| object.as_text().unwrap().font_family().map(str::to_owned))
        .collect()
}

// フォントの一覧を開いたまま、一覧の行とパネルの別のテキストオブジェクトのマウスダウンを1回にまとめて送り、次に、両方のマウスアップを1回にまとめて送ると、別のテキストオブジェクトが選ばれ、どのテキストオブジェクトのフォントも変わらない。どちらの順で送っても同じである。パネルのマウスダウンで一覧が閉じるので、行の押下は届かない。このテストは、メニューを描いたときのテキストオブジェクトを確かめる処理を見ていない。その処理がない前のコードでも通る。
#[test]
fn row_and_another_text_object_pressed_together_change_no_font() {
    for row_first in [true, false] {
        let fonts = choose_while_selecting_the_newer_text_object(row_first);

        assert_eq!(fonts, [None, None], "row first: {row_first}");
    }
}

fn contains(outer: Area, inner: Area) -> bool {
    outer.left <= inner.left
        && outer.top <= inner.top
        && inner.right() <= outer.right()
        && inner.bottom() <= outer.bottom()
}

fn list_area(runner: &TestingRunner) -> Area {
    let rows: Vec<Area> = rows(runner).into_iter().map(|row| row.area).collect();
    runner
        .find_many(|node, _| {
            let area = area_of(&node);
            rows.iter().all(|row| contains(area, *row)).then_some(area)
        })
        .into_iter()
        .min_by(|a, b| (a.width * a.height).total_cmp(&(b.width * b.height)))
        .expect("missing the font list")
}

// 開いた一覧の下の端のすぐ外の1pxの行に、灰色（110,110,110）の枠の線が描かれる。線の内側の画素は一覧の背景の色（70,70,70）で、線の2px下の画素は、線の灰色と違う色である。一覧の下の端は画素の境にあるので、線はぼけずに、その行にちょうど描かれる。
#[test]
fn open_list_has_a_grey_border_below_its_background() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    open_menu(&mut runner);
    let list = list_area(&runner);
    let x = list.left + list.width / 2.;
    let bottom = list.bottom();
    assert_eq!(bottom.fract(), 0., "{list:?}");

    let inside = painted_color(&mut runner, (x, bottom - 1.));
    let edge = painted_color(&mut runner, (x, bottom));
    let outside = painted_color(&mut runner, (x, bottom + 2.));

    assert_eq!(inside, LIST_COLOR);
    assert_eq!(edge, BORDER_COLOR);
    assert_ne!(outside, BORDER_COLOR);
}

// 表示の倍率が125%でも、開いた一覧の左の端と下の端は、画面の画素の境にある。枠の線はぼけない。計算の誤差として、0.01pxまでのずれは許す。一覧の左の端は、境に寄せても、メニューの左の端から2px以内にある。
#[test]
fn open_list_lies_on_whole_screen_pixels_at_125_percent() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_at_display_scale(dir.path(), (1280., 960.), (600, 400), 1.25);
    add_sample_text(&mut runner);
    open_menu(&mut runner);

    let list = list_area(&runner);
    let menu = menu(&runner).area;

    assert!(is_on_a_pixel_border(list.left), "{list:?}");
    assert!((list.left - menu.left).abs() <= 2., "{list:?} {menu:?}");
    assert!(is_on_a_pixel_border(list.bottom()), "{list:?}");
}

fn is_on_a_pixel_border(position: f32) -> bool {
    (position - position.round()).abs() < 0.01
}

// 書式のダイアログのフォントのメニューは、ダイアログの背景より明るい灰色のボタンで、フォントの名前を白い文字で描く。黒い文字の色は、使わない。
#[test]
fn font_menu_is_brighter_than_the_dialog_and_draws_its_name_in_white() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let area = menu(&runner).area;
    let dialog = dialog_area(&runner);
    let picture = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgb8();

    let pixels: Vec<[u8; 3]> = (area.top as u32 + 6..area.bottom() as u32 - 6)
        .flat_map(|y| (area.left as u32 + 6..area.right() as u32 - 6).map(move |x| (x, y)))
        .map(|(x, y)| picture.get_pixel(x, y).0)
        .collect();

    let dialog_color = picture
        .get_pixel(dialog.left as u32 + 4, dialog.center().1 as u32)
        .0;
    let button_color = picture
        .get_pixel(area.left as u32 + 3, area.center().1 as u32)
        .0;
    assert!(
        button_color
            .iter()
            .zip(dialog_color)
            .all(|(button, dialog)| *button > dialog),
        "{button_color:?} {dialog_color:?}"
    );
    assert!(pixels.contains(&button_color));
    assert!(
        pixels
            .iter()
            .any(|pixel| pixel.iter().all(|part| *part > 230))
    );
    assert!(
        !pixels
            .iter()
            .any(|pixel| pixel.iter().all(|part| *part < 40))
    );
}

const TITLE: &str = "文字の書式";
const APP_SETTINGS: &str = "アプリの設定";
const LAST_FONT: &str = "Sample 30";
const LIST_COLOR: [u8; 3] = [70, 70, 70];
const BORDER_COLOR: [u8; 3] = [110, 110, 110];

fn thirty_fonts() -> FontFamilies {
    FontFamilies::new((1..=30).map(|number| format!("Sample {number:02}")))
}

fn box_area(runner: &TestingRunner) -> Area {
    runner
        .find(|node, element| {
            (element.accessibility().builder.role() == AccessibilityRole::ListBox)
                .then(|| area_of(&node))
        })
        .expect("missing the font list")
}

fn choose_the_last_font_by_the_wheel(runner: &mut TestingRunner, list: Area) {
    let center = list.center();
    runner.scroll((f64::from(center.0), f64::from(center.1)), (0., -2000.));
    wait_until(runner, "the last font inside the list", |runner| {
        rows(runner)
            .iter()
            .any(|row| row.name == LAST_FONT && contains(list, row.area))
    });
    let last = rows(runner)
        .into_iter()
        .find(|row| row.name == LAST_FONT)
        .expect("the last font is not shown after the wheel");
    assert!(contains(list, last.area), "{list:?} {:?}", last.area);
    click(runner, last.area.center());
    runner.sync_and_update();
}

// メニューの下に400pxの場所がない低いウィンドウでは、開いた一覧は、メニューの下に出て、ウィンドウの下の端までの高さになる。一覧の下の端は、ウィンドウの下の端より下に出ない。ホイールで回すと、最後のフォントが一覧の中に出て、選べる。
#[test]
fn open_list_is_shortened_to_end_inside_a_low_window() {
    let dir = TempDir::new().unwrap();
    let window = (1024., 500.);
    let mut runner = show_sheet_with_fonts_in(dir.path(), window, thirty_fonts());
    add_sample_text(&mut runner);
    let button = menu(&runner).area;

    open_menu(&mut runner);

    let list = box_area(&runner);
    assert!(button.bottom() <= list.top, "{button:?} {list:?}");
    assert!(list.bottom() <= window.1, "{list:?}");
    assert!(list.bottom() > window.1 - 16., "{list:?}");
    assert_eq!(
        painted_color(&mut runner, (list.left + 2., list.bottom() - 2.)),
        LIST_COLOR
    );
    choose_the_last_font_by_the_wheel(&mut runner, list);
    assert_eq!(menu(&runner).shown, LAST_FONT);
}

// ダイアログを下へ動かして、メニューがウィンドウの下の端の近くにあるときは、開いた一覧は、メニューの上に出る。一覧は、ウィンドウの中にあり、ダイアログの上の端より上の部分も、一覧の背景の色で描かれる。ホイールで回すと、最後のフォントが一覧の中に出て、選べる。
#[test]
fn open_list_goes_above_the_menu_near_the_bottom_of_the_window() {
    let dir = TempDir::new().unwrap();
    let window = (1024., 768.);
    let mut runner = show_sheet_with_fonts_in(dir.path(), window, thirty_fonts());
    add_sample_text(&mut runner);
    let title = label_area(&runner, |text| text == TITLE).expect("missing the title");
    let down = window.1 - 10. - menu(&runner).area.bottom();
    drag_by(&mut runner, title.center(), (0., down), true);
    let button = menu(&runner).area;
    let title = label_area(&runner, |text| text == TITLE).expect("missing the title");
    assert!(button.bottom() <= window.1 && button.bottom() > window.1 - 20.);

    open_menu(&mut runner);

    let list = box_area(&runner);
    assert!(list.top >= 0., "{list:?}");
    assert!(list.bottom() <= button.top, "{list:?} {button:?}");
    assert!(button.top - list.bottom() < 4., "{list:?} {button:?}");
    assert!(list.top < title.top, "{list:?} {title:?}");
    assert_eq!(
        painted_color(&mut runner, (list.left + 2., title.top - 20.)),
        LIST_COLOR
    );
    choose_the_last_font_by_the_wheel(&mut runner, list);
    assert_eq!(menu(&runner).shown, LAST_FONT);
}

// メニューの上に400pxの場所がない低いウィンドウで、メニューの上に出た一覧は、短くなり、ウィンドウの上の端との間に小さなすき間を残す。
#[test]
fn open_list_above_the_menu_is_shortened_to_start_inside_a_low_window() {
    let dir = TempDir::new().unwrap();
    let window = (1024., 400.);
    let mut runner = show_sheet_with_fonts_in(dir.path(), window, thirty_fonts());
    add_sample_text(&mut runner);
    let title = label_area(&runner, |text| text == TITLE).expect("missing the title");
    let down = window.1 - 10. - menu(&runner).area.bottom();
    drag_by(&mut runner, title.center(), (0., down), true);
    let button = menu(&runner).area;
    assert!(button.bottom() <= window.1 && button.bottom() > window.1 - 20.);

    open_menu(&mut runner);

    let list = box_area(&runner);
    assert!(list.bottom() <= button.top, "{list:?} {button:?}");
    assert!(list.top >= 1., "{list:?}");
    assert!(list.top <= 8., "{list:?}");
    assert!(list.height < 400., "{list:?}");
}

// フォントの一覧の行の上でマウスのボタンを押したまま、アプリの設定のダイアログが出て、ボタンを離しても、フォーカスは一覧に戻らない。ダイアログを閉じると、一覧は閉じたままで、メニューを押せば、また開く。
#[test]
fn row_held_while_a_modal_dialog_comes_up_leaves_the_list_closed_and_ready_to_open() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = show_sheet_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    );
    add_sample_text(&mut runner);
    open_menu(&mut runner);
    let row = rows(&runner).remove(1).area.center();
    let cursor = (f64::from(row.0), f64::from(row.1));
    runner.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseDown,
        cursor: cursor.into(),
        button: Some(MouseButton::Left),
    });
    runner.sync_and_update();

    menu_bar.press(MenuCommand::AppSettings);
    wait_until(&mut runner, "the app settings shown", |runner| {
        label_area(runner, |text| text == APP_SETTINGS).is_some()
    });
    runner.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseUp,
        cursor: cursor.into(),
        button: Some(MouseButton::Left),
    });
    settle(&mut runner);

    assert!(rows(&runner).is_empty());
    assert_ne!(
        super::waiting::focused_role(&mut runner),
        Some(AccessibilityRole::ListBoxOption)
    );
    runner.press_key(Key::Named(NamedKey::Escape));
    wait_until(&mut runner, "the app settings closed", |runner| {
        label_area(runner, |text| text == APP_SETTINGS).is_none()
    });
    wait_for_the_text_focus(&mut runner);
    assert!(rows(&runner).is_empty());
    open_menu(&mut runner);
    settle(&mut runner);
    assert!(is_list_open(&runner));
}

// フォントの一覧を開いたまま、OSのメニューバーの「アプリの設定...」でアプリの設定のダイアログを出すと、一覧は閉じる。ダイアログを閉じると、フォーカスはテキストに戻り、一覧は閉じたままである。
#[test]
fn open_list_closes_when_a_modal_dialog_is_shown() {
    let dir = TempDir::new().unwrap();
    let menu_bar = MenuBar::new();
    let mut runner = show_sheet_with_menu_bar(
        dir.path(),
        cancelled_dialogs(),
        AppExit::new(|| ()),
        menu_bar.clone(),
    );
    add_sample_text(&mut runner);
    open_menu(&mut runner);
    assert_eq!(rows(&runner).len(), 4);

    menu_bar.press(MenuCommand::AppSettings);
    wait_until(
        &mut runner,
        "the app settings shown and the list closed",
        |runner| {
            label_area(runner, |text| text == APP_SETTINGS).is_some() && rows(runner).is_empty()
        },
    );

    assert!(label_area(&runner, |text| text == APP_SETTINGS).is_some());
    assert!(rows(&runner).is_empty());
    runner.press_key(Key::Named(NamedKey::Escape));
    wait_until(&mut runner, "the app settings closed", |runner| {
        label_area(runner, |text| text == APP_SETTINGS).is_none()
    });
    wait_for_the_text_focus(&mut runner);
    assert!(label_area(&runner, |text| text == APP_SETTINGS).is_none());
    assert!(rows(&runner).is_empty());
}

// 書式のダイアログを窓の下のほうへ動かすと、フォントの一覧は上に開き、ダイアログの上の端より上まで出る。ダイアログの外に出た行も描かれ、押すと、そのフォントになる。
#[test]
fn list_opened_above_the_dialog_is_drawn_and_pressed_outside_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let dialog = dialog_area(&runner);
    let title = (dialog.left + 40., dialog.top + 12.);
    drag_by(&mut runner, title, (400., 690. - dialog.top), true);
    let dialog = dialog_area(&runner);
    assert_eq!(dialog.top, 690.);

    open_menu(&mut runner);

    let row = rows(&runner)
        .into_iter()
        .find(|row| row.name == "Mono Sample")
        .expect("missing the row");
    assert!(
        row.area.center().1 < dialog.top,
        "{row:?} {dialog:?}",
        row = row.area
    );
    let list = box_area(&runner);
    let at = (
        f32::midpoint(row.area.right(), list.right()),
        row.area.center().1,
    );
    assert_eq!(painted_color(&mut runner, at), LIST_COLOR);
    click(&mut runner, row.area.center());
    runner.sync_and_update();
    assert_eq!(shown_font_families(&runner), [["Mono Sample"]]);
}

fn focus_the_menu_with_keys(runner: &mut TestingRunner) {
    let field = font_size_fields(runner)[0].area.center();
    click(runner, field);
    keyboard::shift_tab_to(runner, AccessibilityRole::ComboBox, DEFAULT_FONT);
}

fn sample_text_with_the_menu_focused_by_keys(dir: &Path) -> TestingRunner {
    let mut runner = show_sheet(dir, (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    keyboard::navigate_with_the_keyboard(&runner);
    focus_the_menu_with_keys(&mut runner);
    runner
}

fn open_the_list_with_enter(runner: &mut TestingRunner) {
    keyboard::press(runner, Key::Named(NamedKey::Enter));
    assert_eq!(rows(runner).len(), 4, "the list is not open");
}

fn press_down(runner: &mut TestingRunner, times: usize) {
    for _ in 0..times {
        keyboard::press(runner, Key::Named(NamedKey::ArrowDown));
    }
}

// キーボードで操作しているときに、Tabでフォントのメニューにフォーカスが来ても、一覧は開かず、メニューにフォーカスの枠が出る。
#[test]
fn keyboard_focus_on_the_menu_shows_the_ring_without_opening_the_list() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text_with_the_menu_focused_by_keys(dir.path());

    assert!(rows(&runner).is_empty());
    assert!(keyboard::has_focus_ring(&mut runner));
}

// フォントのメニューにキーでフォーカスを移し、EnterかSpaceを押すと、一覧が開く。
#[test]
fn enter_or_space_on_the_focused_menu_opens_the_list() {
    for key in [Key::Named(NamedKey::Enter), keyboard::space()] {
        let dir = TempDir::new().unwrap();
        let mut runner = sample_text_with_the_menu_focused_by_keys(dir.path());

        keyboard::press(&mut runner, key.clone());

        assert_eq!(rows(&runner).len(), 4, "{key:?}");
    }
}

// 既定のフォントのテキストで、キーで開いたフォントの一覧では、先頭の「既定のフォント」の行にフォーカスがある。↓を押すと次の行に移り、青く塗られるのはその行だけで、今のフォントの「既定のフォント」の行は塗られず、行に枠は出ない。
#[test]
fn arrow_down_moves_the_focus_over_the_font_rows() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text_with_the_menu_focused_by_keys(dir.path());
    open_the_list_with_enter(&mut runner);

    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        DEFAULT_FONT
    ));
    press_down(&mut runner, 1);

    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        "another Sans"
    ));
    assert_eq!(keyboard::filled_rows(&mut runner), ["another Sans"]);
    assert!(!keyboard::has_focus_ring(&mut runner));
}

// フォントの一覧の行でEnterかSpaceを押すと、選択しているテキストオブジェクトがそのフォントになり、一覧が閉じ、フォーカスはメニューに戻る。テキストオブジェクトは選択されたままである。
#[test]
fn keys_choose_a_font_and_bring_the_focus_back_to_the_menu() {
    for key in [Key::Named(NamedKey::Enter), keyboard::space()] {
        let dir = TempDir::new().unwrap();
        let mut runner = sample_text_with_the_menu_focused_by_keys(dir.path());
        open_the_list_with_enter(&mut runner);
        press_down(&mut runner, 2);

        keyboard::press(&mut runner, key.clone());

        assert!(rows(&runner).is_empty(), "{key:?}");
        assert_eq!(menu(&runner).shown, "Mono Sample", "{key:?}");
        assert_eq!(
            keyboard::focused_role(&mut runner),
            Some(AccessibilityRole::ComboBox),
            "{key:?}"
        );
        assert_eq!(shown_font_families(&runner)[0], ["Mono Sample"], "{key:?}");
    }
}

// フォントの一覧の行でTabを押すと、一覧が閉じ、フォーカスはメニューに戻る。
#[test]
fn tab_on_a_font_row_closes_the_list_and_focuses_the_menu() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text_with_the_menu_focused_by_keys(dir.path());
    open_the_list_with_enter(&mut runner);
    press_down(&mut runner, 2);

    keyboard::press(&mut runner, Key::Named(NamedKey::Tab));

    assert!(rows(&runner).is_empty());
    assert_eq!(
        keyboard::focused_role(&mut runner),
        Some(AccessibilityRole::ComboBox)
    );
}

// フォントの一覧をEnterで開いたあと、Tabでメニューから離れ、Shift+Tabでメニューに戻っても、一覧は開かない。
#[test]
fn font_list_stays_closed_after_tabbing_away_and_back() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text_with_the_menu_focused_by_keys(dir.path());
    open_the_list_with_enter(&mut runner);

    keyboard::press(&mut runner, Key::Named(NamedKey::Tab));
    keyboard::shift_tab_to(&mut runner, AccessibilityRole::ComboBox, DEFAULT_FONT);

    assert!(rows(&runner).is_empty());
}

// フォントの一覧の行にキーでフォーカスを移したあと、メニューを押すと、一覧が閉じる。
#[test]
fn pressing_the_menu_while_a_font_row_has_the_focus_closes_the_list() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text_with_the_menu_focused_by_keys(dir.path());
    open_the_list_with_enter(&mut runner);
    press_down(&mut runner, 1);

    let center = menu(&runner).area.center();
    click(&mut runner, center);

    assert!(rows(&runner).is_empty());
}

// フォントの一覧の行でEscを押すと、一覧が閉じ、フォーカスは選択されているテキストオブジェクトに戻る。
#[test]
fn escape_on_a_font_row_closes_the_list_and_returns_to_the_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text_with_the_menu_focused_by_keys(dir.path());
    open_the_list_with_enter(&mut runner);
    press_down(&mut runner, 2);

    keyboard::press(&mut runner, Key::Named(NamedKey::Escape));

    assert!(rows(&runner).is_empty());
    wait_for_the_text_focus(&mut runner);
}

// 30個のフォントの一覧をキーで開き、↓で一覧の下の端より先の行へ進むと、一覧がスクロールし、フォーカスのある行は一覧の中に見える。一覧を開き直し、先頭の行で↑を押すとメニューに、もう一度↑を押すと最後のフォントの行にフォーカスが移り、その行も一覧の中に見える。
#[test]
fn focused_font_row_is_scrolled_into_the_list() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_with_fonts(dir.path(), thirty_fonts());
    add_sample_text(&mut runner);
    focus_the_menu_with_keys(&mut runner);
    keyboard::press(&mut runner, Key::Named(NamedKey::Enter));

    press_down(&mut runner, 19);
    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        "Sample 19"
    ));
    let list = box_area(&runner);
    let row = keyboard::focused_area(&mut runner).unwrap();
    assert!(contains(list, row), "{row:?} {list:?}");
    keyboard::press(&mut runner, Key::Named(NamedKey::Escape));
    focus_the_menu_with_keys(&mut runner);
    keyboard::press(&mut runner, Key::Named(NamedKey::Enter));
    keyboard::press(&mut runner, Key::Named(NamedKey::ArrowUp));

    keyboard::press(&mut runner, Key::Named(NamedKey::ArrowUp));

    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        "Sample 30"
    ));
    let list = box_area(&runner);
    let row = keyboard::focused_area(&mut runner).unwrap();
    assert!(contains(list, row), "{row:?} {list:?}");
}

// フォントの一覧の行でShift+Tabを押すと、一覧が閉じ、フォーカスはメニューに戻る。
#[test]
fn shift_tab_on_a_font_row_closes_the_list_and_focuses_the_menu() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text_with_the_menu_focused_by_keys(dir.path());
    open_the_list_with_enter(&mut runner);
    press_down(&mut runner, 2);

    keyboard::shift_tab(&mut runner);

    assert!(rows(&runner).is_empty());
    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ComboBox,
        DEFAULT_FONT
    ));
}

fn open_the_list_by_keys_on(runner: &mut TestingRunner, shown: &str) {
    let field = font_size_fields(runner)[0].area.center();
    click(runner, field);
    keyboard::navigate_with_the_keyboard(runner);
    keyboard::shift_tab_to(runner, AccessibilityRole::ComboBox, shown);
    keyboard::press(runner, Key::Named(NamedKey::Enter));
}

// キーで開いたフォントの一覧では、今のフォントの行にフォーカスがあり、青く塗られるのはその行だけである。↓を押すと、その次の行に移る。
#[test]
fn enter_opens_the_font_list_with_the_focus_on_the_current_font() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    choose(&mut runner, "Mono Sample");

    open_the_list_by_keys_on(&mut runner, "Mono Sample");

    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        "Mono Sample"
    ));
    assert_eq!(keyboard::filled_rows(&mut runner), ["Mono Sample"]);
    press_down(&mut runner, 1);
    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        "Sample Serif"
    ));
}

// 30個のフォントの一覧で、今のフォントが最後のフォントのとき、キーで一覧を開くと、その行にフォーカスがあり、その行は一覧の中に見える。
#[test]
fn current_font_far_down_is_scrolled_into_the_list_when_opened_by_keys() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_with_fonts(dir.path(), thirty_fonts());
    add_sample_text(&mut runner);
    open_menu(&mut runner);
    let list = box_area(&runner);
    choose_the_last_font_by_the_wheel(&mut runner, list);

    open_the_list_by_keys_on(&mut runner, LAST_FONT);

    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        LAST_FONT
    ));
    let list = box_area(&runner);
    let row = keyboard::focused_area(&mut runner).unwrap();
    assert!(contains(list, row), "{row:?} {list:?}");
}

// この機械にないフォントのテキストオブジェクトでは、キーで一覧を開くと、今のフォントの行がないので、先頭の「既定のフォント」の行にフォーカスがある。
#[test]
fn font_list_opened_by_keys_for_a_missing_font_starts_on_the_first_row() {
    let dir = TempDir::new().unwrap();
    let saved = file_with_a_font(dir.path(), MISSING_FONT);
    let dialog = FakeDialog::default();
    dialog.open(Some(saved));
    let mut runner = show(&dir, &dialog);
    let open = label_area(&runner, |text| text == OPEN).expect("missing the open button");
    click(&mut runner, open.center());
    press_discard(&mut runner);
    runner.sync_and_update();
    click_item(&mut runner, 0);

    open_the_list_by_keys_on(&mut runner, MISSING_FONT);

    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        DEFAULT_FONT
    ));
    assert_eq!(keyboard::filled_rows(&mut runner), [DEFAULT_FONT]);
}

// マウスで一覧を開いても、今のフォントの行が青く塗られる。
#[test]
fn clicking_the_menu_fills_the_current_font_row() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    choose(&mut runner, "Mono Sample");

    open_menu(&mut runner);
    settle(&mut runner);

    assert_eq!(keyboard::filled_rows(&mut runner), ["Mono Sample"]);
}

// 開いた一覧の上でポインターを動かすと、青い塗りは、ポインターの下の行に移る。
#[test]
fn pointer_over_a_font_row_moves_the_fill() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    open_menu(&mut runner);
    let row = rows(&runner)
        .into_iter()
        .find(|row| row.name == "another Sans")
        .expect("missing the row");

    let (x, y) = row.area.center();
    runner.move_cursor((f64::from(x), f64::from(y)));
    settle(&mut runner);

    assert_eq!(keyboard::filled_rows(&mut runner), ["another Sans"]);
}

// 実際の窓のように、フォーカスの頼みですぐにフォーカスのidが変わっても、キーで開いたフォントの一覧では、今のフォントの行にフォーカスがあり、↓で次の行に移る。
#[test]
fn enter_opens_the_font_list_on_the_current_font_when_the_window_takes_the_focus_at_once() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    choose(&mut runner, "Mono Sample");
    let field = font_size_fields(&runner)[0].area.center();
    click(&mut runner, field);
    keyboard::navigate_with_the_keyboard(&runner);
    keyboard::shift_tab_to(&mut runner, AccessibilityRole::ComboBox, "Mono Sample");
    focus_like_a_window(&runner);

    keyboard::press(&mut runner, Key::Named(NamedKey::Enter));

    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        "Mono Sample"
    ));
    press_down(&mut runner, 1);
    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        "Sample Serif"
    ));
    assert_eq!(rows(&runner).len(), 4);
}

// 実際の窓のように、フォーカスの頼みですぐにフォーカスのidが変わっても、マウスで開いたフォントの一覧は開いたままで、今のフォントの行が青く塗られる。行を押すと、フォーカスはテキストオブジェクトに戻る。
#[test]
fn clicking_the_menu_fills_the_current_font_row_when_the_window_takes_the_focus_at_once() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    choose(&mut runner, "Mono Sample");
    focus_like_a_window(&runner);

    open_menu(&mut runner);
    settle(&mut runner);

    assert_eq!(keyboard::filled_rows(&mut runner), ["Mono Sample"]);
    let row = rows(&runner).remove(1);
    click(&mut runner, row.area.center());
    wait_for_the_text_focus(&mut runner);
    assert!(rows(&runner).is_empty());
}

// キーで開いたフォントの一覧で、先頭の行で↑を押してメニューに戻り、EnterかSpaceを押すと、一覧が閉じ、フォーカスはメニューに残る。キーで開いた一覧を行で閉じたときと同じである。
#[test]
fn enter_or_space_on_the_menu_closes_a_list_opened_by_keys_and_keeps_the_focus_there() {
    for key in [Key::Named(NamedKey::Enter), keyboard::space()] {
        let dir = TempDir::new().unwrap();
        let mut runner = sample_text_with_the_menu_focused_by_keys(dir.path());
        open_the_list_with_enter(&mut runner);
        keyboard::press(&mut runner, Key::Named(NamedKey::ArrowUp));

        keyboard::press(&mut runner, key.clone());

        assert!(rows(&runner).is_empty(), "{key:?}");
        assert!(
            keyboard::is_focused_on(&mut runner, AccessibilityRole::ComboBox, DEFAULT_FONT),
            "{key:?}"
        );
    }
}

fn row_area(runner: &TestingRunner, name: &str) -> Area {
    rows(runner)
        .into_iter()
        .find(|row| row.name == name)
        .unwrap_or_else(|| panic!("missing the row of {name}"))
        .area
}

// 30個のフォントの一覧をキーで開き、↓で一覧の下の端より先へ進むと、一覧は、フォーカスのある行の下の端が一覧の下の端に来るまでだけスクロールする。↑で一覧の中に見えている行へ戻っても、一覧はスクロールしない。最後のフォントから↑で一覧の上の端より先へ進むと、フォーカスのある行の上の端が一覧の上の端に来るまでだけスクロールする。
#[test]
fn font_list_scrolls_only_when_the_focused_row_leaves_it() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_with_fonts(dir.path(), thirty_fonts());
    add_sample_text(&mut runner);
    focus_the_menu_with_keys(&mut runner);
    keyboard::press(&mut runner, Key::Named(NamedKey::Enter));
    let list = box_area(&runner);

    press_down(&mut runner, 19);
    let focused = keyboard::focused_area(&mut runner).unwrap();
    assert!(
        (focused.bottom() - list.bottom()).abs() < 1.,
        "{focused:?} {list:?}"
    );
    let bottom = row_area(&runner, "Sample 19");
    keyboard::press(&mut runner, Key::Named(NamedKey::ArrowUp));
    assert_eq!(row_area(&runner, "Sample 19"), bottom);
    keyboard::press(&mut runner, Key::Named(NamedKey::Escape));
    focus_the_menu_with_keys(&mut runner);
    keyboard::press(&mut runner, Key::Named(NamedKey::Enter));
    keyboard::press(&mut runner, Key::Named(NamedKey::ArrowUp));
    keyboard::press(&mut runner, Key::Named(NamedKey::ArrowUp));
    for _ in 0..14 {
        keyboard::press(&mut runner, Key::Named(NamedKey::ArrowUp));
    }

    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        "Sample 16"
    ));
    let row = keyboard::focused_area(&mut runner).unwrap();
    assert!((row.top - list.top).abs() < 1., "{row:?} {list:?}");
}

// マウスで開いたフォントの一覧の外で、書式のダイアログの「フォント」の文字を押すと、一覧が閉じ、フォーカスは選択されているテキストオブジェクトに戻る。その後に打った文字は、テキストオブジェクトの文字に足される。
#[test]
fn press_on_the_dialog_outside_the_list_returns_the_focus_to_the_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    open_menu(&mut runner);

    let caption = label_area(&runner, |text| text == "フォント").expect("missing the caption");
    click(&mut runner, caption.center());
    wait_for_the_text_focus(&mut runner);
    type_characters(&mut runner, "a");
    wait_until(&mut runner, "a in the text", |runner| {
        items(runner)[0].name == "テキストa"
    });

    assert!(rows(&runner).is_empty());
}

// キーで開いたフォントの一覧で、先頭の行で↑を押してメニューに戻り、Escを押すと、一覧が閉じ、フォーカスは選択されているテキストオブジェクトに戻る。
#[test]
fn escape_on_the_menu_with_the_list_open_returns_to_the_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text_with_the_menu_focused_by_keys(dir.path());
    open_the_list_with_enter(&mut runner);
    keyboard::press(&mut runner, Key::Named(NamedKey::ArrowUp));

    keyboard::press(&mut runner, Key::Named(NamedKey::Escape));

    assert!(rows(&runner).is_empty());
    wait_for_the_text_focus(&mut runner);
}

// 30個のフォントの一覧をキーで開き、先頭の行で↑を押してメニューに戻ったあと、一覧の右の端のスクロールバーをドラッグしても、一覧は閉じない。
#[test]
fn dragging_the_scrollbar_after_going_back_to_the_menu_keeps_the_list_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_with_fonts(dir.path(), thirty_fonts());
    add_sample_text(&mut runner);
    focus_the_menu_with_keys(&mut runner);
    keyboard::press(&mut runner, Key::Named(NamedKey::Enter));
    keyboard::press(&mut runner, Key::Named(NamedKey::ArrowUp));
    let first = rows(&runner)[0].area;
    let from = (f64::from(first.left + 265.), f64::from(first.top + 5.));

    runner.move_cursor(from);
    runner.press_cursor(from);
    runner.move_cursor((from.0, from.1 + 150.));
    runner.release_cursor((from.0, from.1 + 150.));
    settle(&mut runner);

    assert!(!rows(&runner).is_empty());
}

// キーで開いたフォントの一覧の「Mono Sample」の行でマウスのボタンを押したまま、Enterでその行を選んで一覧を閉じ、そのあとボタンを離しても、フォーカスはメニューにあり、次にキーで開いた一覧でも↓で行を移れる。
#[test]
fn closing_the_list_by_keys_while_the_mouse_is_held_keeps_the_keys_working() {
    let dir = TempDir::new().unwrap();
    let mut runner = sample_text_with_the_menu_focused_by_keys(dir.path());
    open_the_list_with_enter(&mut runner);
    let row = row_area(&runner, "Mono Sample").center();
    let at = (f64::from(row.0), f64::from(row.1));
    runner.move_cursor(at);
    runner.press_cursor(at);
    settle(&mut runner);

    keyboard::press(&mut runner, Key::Named(NamedKey::Enter));
    runner.release_cursor(at);
    settle(&mut runner);

    assert!(rows(&runner).is_empty());
    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ComboBox,
        "Mono Sample"
    ));
    open_the_list_with_enter(&mut runner);
    press_down(&mut runner, 1);
    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        "Sample Serif"
    ));
}

fn turn_the_wheel(runner: &mut TestingRunner, at: (f32, f32)) {
    runner.send_event(PlatformEvent::Wheel {
        name: WheelEventName::Wheel,
        scroll: (0., -120.).into(),
        cursor: (f64::from(at.0), f64::from(at.1)).into(),
        source: WheelSource::Line,
        phase: TouchPhase::Moved,
    });
}

fn draw_a_frame(runner: &mut TestingRunner) {
    runner.poll_n(std::time::Duration::from_millis(16), 1);
}

fn is_list_open(runner: &TestingRunner) -> bool {
    !rows(runner).is_empty()
}

// スクロールバーの出ているフォントの一覧で、行の上にカーソルを置いたまま、ホイールで勢いよく回しても、一覧は開いたままである。
#[test]
fn hard_wheel_scroll_keeps_the_font_list_open() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_with_fonts_in(dir.path(), (1024., 768.), thirty_fonts());
    add_sample_text(&mut runner);
    focus_like_a_window(&runner);
    open_menu(&mut runner);
    let row = rows(&runner).remove(3).area.center();
    runner.move_cursor((f64::from(row.0), f64::from(row.1)));
    settle(&mut runner);

    for _ in 0..3 {
        turn_the_wheel(&mut runner, row);
        draw_a_frame(&mut runner);
    }
    settle(&mut runner);

    assert!(is_list_open(&runner));
}

// スクロールバーの出ているフォントの一覧を、ホイールで勢いよく回したあと、一覧の外を押して閉じても、メニューを押せば、一覧はまた開き、今のフォントの行が一覧の中に見える。
#[test]
fn font_list_opens_again_on_the_current_font_after_a_hard_wheel_scroll() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_with_fonts_in(dir.path(), (1024., 768.), thirty_fonts());
    add_sample_text(&mut runner);
    focus_like_a_window(&runner);
    open_menu(&mut runner);
    let list = box_area(&runner);
    let title = label_area(&runner, |text| text == TITLE).expect("missing the title");
    for _ in 0..3 {
        turn_the_wheel(&mut runner, list.center());
        draw_a_frame(&mut runner);
    }
    settle(&mut runner);

    click(&mut runner, title.center());
    assert!(!is_list_open(&runner));
    open_menu(&mut runner);
    settle(&mut runner);

    assert!(
        rows(&runner)
            .iter()
            .any(|row| row.name == DEFAULT_FONT && contains(list, row.area))
    );
}

fn first_row_inside(runner: &TestingRunner, list: Area) -> Option<Row> {
    rows(runner)
        .into_iter()
        .filter(|row| contains(list, row.area))
        .min_by(|a, b| a.area.top.total_cmp(&b.area.top))
}

// ホイールを回したのと同じフレームで、一覧の外を押して閉じ、メニューで開き直すと、今のフォントの行が一覧の中に見え、ホイールで回すと、行が送られる。
#[test]
fn font_list_closed_right_after_a_wheel_turn_opens_on_the_current_font_and_scrolls_again() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_with_fonts_in(dir.path(), (1024., 768.), thirty_fonts());
    add_sample_text(&mut runner);
    focus_like_a_window(&runner);
    open_menu(&mut runner);
    let list = box_area(&runner);
    let title = label_area(&runner, |text| text == TITLE).expect("missing the title");
    turn_the_wheel(&mut runner, list.center());

    runner.click_cursor((f64::from(title.center().0), f64::from(title.center().1)));
    settle(&mut runner);
    open_menu(&mut runner);
    settle(&mut runner);

    let first = first_row_inside(&runner, list).expect("no row inside the list");
    assert_eq!(first.name, DEFAULT_FONT);
    turn_the_wheel(&mut runner, list.center());
    for _ in 0..3 {
        draw_a_frame(&mut runner);
    }
    settle(&mut runner);
    let moved = first_row_inside(&runner, list).expect("no row inside the list");
    assert_ne!(moved.name, DEFAULT_FONT);
}

fn point_at_the_scrollbar(runner: &mut TestingRunner, list: Area, at: (f64, f64)) {
    let first_row = (f64::from(list.right() - 5.), f64::from(list.top + 6.));
    runner.move_cursor(first_row);
    runner.move_cursor(at);
}

fn font_list_with_the_thumb_dragged(dir: &Path) -> (TestingRunner, Area) {
    let mut runner = show_sheet_with_fonts_in(dir, (1024., 768.), thirty_fonts());
    add_sample_text(&mut runner);
    open_menu(&mut runner);
    settle(&mut runner);
    let list = box_area(&runner);
    let before = first_row_inside(&runner, list).expect("no row inside the list");
    let from = (f64::from(list.right() - 5.), f64::from(list.top + 6.));
    let to = (from.0, from.1 + 100.);
    point_at_the_scrollbar(&mut runner, list, from);
    runner.press_cursor(from);
    runner.move_cursor(to);
    runner.release_cursor(to);
    settle(&mut runner);
    let after = first_row_inside(&runner, list).expect("no row inside the list");
    assert_ne!(after.name, before.name);
    (runner, list)
}

fn visible_rows(runner: &TestingRunner, list: Area) -> Vec<Row> {
    let mut rows: Vec<Row> = rows(runner)
        .into_iter()
        .filter(|row| contains(list, row.area))
        .collect();
    rows.sort_by(|a, b| a.area.top.total_cmp(&b.area.top));
    rows
}

// スクロールバーの出ているフォントの一覧で、スクロールバーのつまみをドラッグして離したあと、ポインターを行に乗せると、その行が青く塗られる。
#[test]
fn row_under_the_pointer_is_filled_after_the_scrollbar_thumb_is_dragged() {
    let dir = TempDir::new().unwrap();
    let (mut runner, list) = font_list_with_the_thumb_dragged(dir.path());
    let row = visible_rows(&runner, list).remove(2);

    let (x, y) = row.area.center();
    runner.move_cursor((f64::from(x), f64::from(y)));
    settle(&mut runner);

    assert_eq!(keyboard::filled_rows(&mut runner), [row.name]);
}

// スクロールバーの出ているフォントの一覧で、スクロールバーのつまみをドラッグして離し、ポインターを少し動かしたあと、↓を押すと、先頭の「既定のフォント」の行にフォーカスが移り、その行が一覧の中に見える。
#[test]
fn arrow_down_moves_to_the_first_row_after_the_scrollbar_thumb_is_dragged() {
    let dir = TempDir::new().unwrap();
    let (mut runner, list) = font_list_with_the_thumb_dragged(dir.path());
    let at = (
        f64::from(list.right() - 5.),
        f64::from(list.center().1 + 20.),
    );
    runner.move_cursor(at);
    settle(&mut runner);

    press_down(&mut runner, 1);
    settle(&mut runner);

    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        DEFAULT_FONT
    ));
    assert!(
        rows(&runner)
            .iter()
            .any(|row| row.name == DEFAULT_FONT && contains(list, row.area))
    );
}

// スクロールバーの出ているフォントの一覧で、スクロールバーのつまみをドラッグして離したあと、ポインターをメニューへ動かして押すと、一覧が閉じる。
#[test]
fn pressing_the_menu_after_the_scrollbar_thumb_is_dragged_closes_the_list() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = font_list_with_the_thumb_dragged(dir.path());
    let (x, y) = menu(&runner).area.center();
    runner.move_cursor((f64::from(x), f64::from(y)));
    settle(&mut runner);

    open_menu(&mut runner);
    settle(&mut runner);

    assert!(!is_list_open(&runner));
}

// スクロールバーの出ているフォントの一覧で、つまみの見える部分の左の、透明な所（一覧の右の端から15px）を押して、一覧の下の外までドラッグして離し、マウスを動かしても、一覧は開いたままで、↓を押すと「既定のフォント」の行に移る。
#[test]
fn thumb_dragged_from_its_clear_left_edge_leaves_the_list_open_and_the_keys_working() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_with_fonts_in(dir.path(), (1024., 768.), thirty_fonts());
    add_sample_text(&mut runner);
    open_menu(&mut runner);
    settle(&mut runner);
    let list = box_area(&runner);
    let from = (f64::from(list.right() - 15.), f64::from(list.top + 6.));
    let below = (from.0, f64::from(list.bottom() + 40.));
    point_at_the_scrollbar(&mut runner, list, from);
    settle(&mut runner);
    runner.press_cursor(from);
    runner.move_cursor(below);
    runner.release_cursor(below);
    settle(&mut runner);

    runner.move_cursor((below.0, below.1 + 10.));
    settle(&mut runner);
    assert!(is_list_open(&runner));
    press_down(&mut runner, 1);
    settle(&mut runner);

    assert!(keyboard::is_focused_on(
        &mut runner,
        AccessibilityRole::ListBoxOption,
        DEFAULT_FONT
    ));
}

// フォントの一覧の「another Sans」の行でマウスのボタンを押したまま、「Mono Sample」の行へ動かし、一覧の外へ出てから離すと、一覧は開いたままで、フォントは変わらず、「Mono Sample」の行が青く塗られている。
#[test]
fn row_held_and_moved_off_the_list_chooses_nothing_and_keeps_a_row_filled() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    open_menu(&mut runner);
    settle(&mut runner);
    let list = box_area(&runner);
    let at = |runner: &TestingRunner, name: &str| {
        let (x, y) = row_area(runner, name).center();
        (f64::from(x), f64::from(y))
    };
    let pressed = at(&runner, "another Sans");
    runner.move_cursor(pressed);
    settle(&mut runner);
    runner.press_cursor(pressed);
    settle(&mut runner);
    let next = at(&runner, "Mono Sample");
    runner.move_cursor(next);
    settle(&mut runner);
    let outside = (f64::from(list.left - 40.), next.1);
    runner.move_cursor(outside);
    settle(&mut runner);

    runner.release_cursor(outside);
    settle(&mut runner);

    assert!(is_list_open(&runner));
    assert_eq!(menu(&runner).shown, DEFAULT_FONT);
    assert_eq!(keyboard::filled_rows(&mut runner), ["Mono Sample"]);
}

// スクロールバーの出ているフォントの一覧で、スクロールバーの溝（つまみでない所）を押して離しても、一覧は送られず、今のフォントの行が青く塗られたままで、↓を押すと次の行に移る。
#[test]
fn pressing_the_scrollbar_track_keeps_the_focused_row() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet_with_fonts_in(dir.path(), (1024., 768.), thirty_fonts());
    add_sample_text(&mut runner);
    open_menu(&mut runner);
    settle(&mut runner);
    let list = box_area(&runner);
    let at = (f64::from(list.right() - 5.), f64::from(list.bottom() - 10.));
    point_at_the_scrollbar(&mut runner, list, at);
    settle(&mut runner);

    runner.press_cursor(at);
    runner.release_cursor(at);
    settle(&mut runner);

    assert!(is_list_open(&runner));
    assert_eq!(keyboard::filled_rows(&mut runner), [DEFAULT_FONT]);
    press_down(&mut runner, 1);
    assert_eq!(keyboard::filled_rows(&mut runner), ["Sample 01"]);
}
