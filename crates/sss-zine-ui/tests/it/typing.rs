use freya::prelude::*;
use freya_testing::prelude::*;
use tempfile::TempDir;

use super::selection::frame_areas;
use super::sheet_view::{Area, area_of, assert_near, drop_files, plain_png, show_sheet};
use super::text::{add_sample_text, click, items, press_add_text};

const TEXT_OBJECT: &str = "テキストのオブジェクト";
const RED: [u8; 3] = [255, 0, 0];
const WINDOW: AccessibilityId = AccessibilityId(0);

pub(super) struct ShownText {
    pub(super) characters: String,
    pub(super) underlined: String,
    pub(super) cursor: Option<usize>,
    pub(super) highlights: Vec<(usize, usize)>,
    pub(super) area: Area,
}

pub(super) fn shown_texts(runner: &TestingRunner) -> Vec<ShownText> {
    runner.find_many(|node, element| {
        let accessibility = element.accessibility();
        if accessibility.builder.label() != Some(TEXT_OBJECT) {
            return None;
        }
        let shown = sss_zine_ui::shown_text_of(element)?;
        let units: Vec<u16> = shown.text.text().encode_utf16().collect();
        let underlined = shown
            .composing
            .map(|(from, to)| String::from_utf16_lossy(&units[from..to]))
            .unwrap_or_default();
        Some(ShownText {
            characters: shown.text.text().to_owned(),
            underlined,
            cursor: shown.caret,
            highlights: shown
                .selection
                .iter()
                .map(|&(from, to)| (from.min(to), from.max(to)))
                .collect(),
            area: area_of(&node),
        })
    })
}

pub(super) fn shown_text_objects<T>(
    runner: &TestingRunner,
    read: impl Fn(&sss_zine_ui::ShownText) -> T,
) -> Vec<T> {
    runner.find_many(|_, element| {
        if element.accessibility().builder.label() != Some(TEXT_OBJECT) {
            return None;
        }
        Some(read(&sss_zine_ui::shown_text_of(element)?))
    })
}

pub(super) fn press(runner: &mut TestingRunner, key: NamedKey) {
    runner.press_key(Key::Named(key));
    runner.sync_and_update();
}

pub(super) fn compose(runner: &mut TestingRunner, characters: &str) {
    compose_with_focus(runner, characters, None);
}

pub(super) fn compose_with_focus(
    runner: &mut TestingRunner,
    characters: &str,
    focus: Option<(usize, usize)>,
) {
    runner.send_event(PlatformEvent::ImePreedit {
        name: ImeEventName::Preedit,
        text: characters.to_owned(),
        cursor: focus,
    });
    runner.sync_and_update();
    runner.sync_and_update();
}

pub(super) fn type_characters(runner: &mut TestingRunner, characters: &str) {
    runner.write_text(characters);
    runner.sync_and_update();
}

// ボタンを押した直後のテキストには、文字がない。カーソルが、枠の左上に出る。パネルの項目の文字も、空である。
#[test]
fn added_text_has_no_characters_and_shows_the_caret_at_the_top_left_of_its_frame() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));

    press_add_text(&mut runner);

    let text = &shown_texts(&runner)[0];
    let frame = frame_areas(&runner)[0];
    assert_eq!(text.characters, "");
    assert_eq!(text.cursor, Some(0));
    assert_near(text.area.left, frame.left);
    assert_near(text.area.top, frame.top);
    assert!(text.area.height >= 32.);
    assert_eq!(items(&runner)[0].name, "");
}

// 足したテキストにキーボードで文字を打つと、台紙のテキストの末尾に足される。パネルの項目の文字も変わる。
#[test]
fn typed_characters_are_shown_at_the_end_of_the_added_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);

    type_characters(&mut runner, "a");
    type_characters(&mut runner, "日本");

    assert_eq!(shown_texts(&runner)[0].characters, "テキストa日本");
    assert_eq!(items(&runner)[0].name, "テキストa日本");
}

// Backspaceを押すと、台紙のテキストの末尾の1文字が消える。
#[test]
fn backspace_removes_the_last_shown_character() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);

    press(&mut runner, NamedKey::Backspace);

    assert_eq!(shown_texts(&runner)[0].characters, "テキス");
}

// Enterを押すと、行が増える。文字の高さは、1行のときより高くなる。
#[test]
fn enter_starts_a_new_line() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let one_line = shown_texts(&runner)[0].area.height;

    press(&mut runner, NamedKey::Enter);
    type_characters(&mut runner, "2行目");

    let text = &shown_texts(&runner)[0];
    assert_eq!(text.characters, "テキスト\n2行目");
    assert!(text.area.height > one_line * 1.5);
}

// 長い文字は、テキストの幅で折り返される。枠の高さ（100px）を超えても、すべて表示される。選択の枠は、100pxのままである。
#[test]
fn long_text_wraps_at_its_width_and_runs_over_the_height_of_its_frame() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    let one_line = shown_texts(&runner)[0].area.height;

    type_characters(&mut runner, &"あ".repeat(60));

    let text = &shown_texts(&runner)[0];
    assert_near(text.area.width, 400.);
    assert!(text.area.height > one_line * 2.5);
    assert!(text.area.height > 100.);
    assert_near(frame_areas(&runner)[0].height, 100.);
}

// 選択されているテキストの末尾に、カーソルが出る。選択されていないテキストには、出ない。カーソルの位置は、UTF-16の単位で数える。
#[test]
fn caret_is_shown_at_the_end_of_the_selected_text_only() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    add_sample_text(&mut runner);

    type_characters(&mut runner, "😀");

    let texts = shown_texts(&runner);
    assert_eq!(texts[0].cursor, None);
    assert_eq!(texts[1].characters, "テキスト😀");
    assert_eq!(texts[1].cursor, Some(6));
}

// 日本語入力が働くように、文字の入力欄の役割を持つ要素は、選択されているテキストの中に1つだけある。
#[test]
fn only_the_selected_text_has_the_role_of_a_text_input() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    add_sample_text(&mut runner);

    let inputs = runner.find_many(|node, element| {
        (element.accessibility().builder.role() == AccessibilityRole::MultilineTextInput)
            .then(|| area_of(&node))
    });
    let texts = shown_texts(&runner);
    assert_eq!(inputs.len(), 1);
    assert_eq!(texts[0].cursor, None);
    assert!(texts[1].cursor.is_some());
    assert!(inputs[0].left >= texts[1].area.left - 1.);
    assert!(inputs[0].top >= texts[1].area.top - 1.);
}

// 日本語入力の変換中の文字は、テキストの末尾に、下線つきで出る。カーソルは、その後ろに出る。パネルの項目には、出ない。
#[test]
fn composing_characters_are_shown_underlined_after_the_text() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);

    compose(&mut runner, "にほ");

    let text = &shown_texts(&runner)[0];
    assert_eq!(text.characters, "テキストにほ");
    assert_eq!(text.underlined, "にほ");
    assert_eq!(text.cursor, Some(6));
    assert_eq!(items(&runner)[0].name, "テキスト");
}

// 変換を確定すると、下線つきの文字は消え、確定した文字がテキストに足される。
#[test]
fn committed_characters_replace_the_composing_characters() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    compose(&mut runner, "にほん");

    compose(&mut runner, "");
    type_characters(&mut runner, "日本");

    let text = &shown_texts(&runner)[0];
    assert_eq!(text.characters, "テキスト日本");
    assert_eq!(text.underlined, "");
}

// パネルでテキストの項目をクリックして選択を切り替えると、打った文字は、選択したテキストに入る。
#[test]
fn typed_characters_go_to_the_text_selected_in_the_panel() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    add_sample_text(&mut runner);
    type_characters(&mut runner, "上");

    let lower = items(&runner)[1].area.center();
    click(&mut runner, lower);
    type_characters(&mut runner, "下");

    let texts = shown_texts(&runner);
    assert_eq!(texts[0].characters, "テキスト下");
    assert_eq!(texts[1].characters, "テキスト上");
}

// 画像を選択した後、パネルで同じテキストを選択し直すと、また文字を打てる。
#[test]
fn text_selected_again_after_an_image_takes_typed_characters() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    drop_files(
        &mut runner,
        &[plain_png(dir.path(), "sample.png", 20, RED)],
        (100., 100.),
    );
    type_characters(&mut runner, "あ");

    let text_item = items(&runner)[1].area.center();
    click(&mut runner, text_item);
    type_characters(&mut runner, "い");

    assert_eq!(shown_texts(&runner)[0].characters, "テキストい");
}

// テキストの選択が外れると、キーボードのフォーカスは、テキストから外れてウィンドウに戻る。フォーカスが、画面にない要素を指したままにならない。
#[test]
fn focus_leaves_the_text_when_another_object_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    assert_ne!(runner.sync_and_update().focus, WINDOW);

    drop_files(
        &mut runner,
        &[plain_png(dir.path(), "sample.png", 20, RED)],
        (100., 100.),
    );

    assert_eq!(runner.sync_and_update().focus, WINDOW);
}

// 画像を選択しているときに文字を打っても、テキストは変わらない。
#[test]
fn typing_does_nothing_while_an_image_is_selected() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);
    drop_files(
        &mut runner,
        &[plain_png(dir.path(), "sample.png", 20, RED)],
        (100., 100.),
    );
    assert!(items(&runner)[0].is_selected);

    type_characters(&mut runner, "あ");
    press(&mut runner, NamedKey::Backspace);

    assert_eq!(shown_texts(&runner)[0].characters, "テキスト");
}

// Ctrlを押しながら打った文字は、テキストに入らない。ショートカットのためのキーである。
#[test]
fn characters_typed_with_the_control_key_are_not_added() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_sheet(dir.path(), (1024., 768.), (600, 400));
    add_sample_text(&mut runner);

    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character("s".to_owned()),
        code: Code::KeyS,
        modifiers: Modifiers::CONTROL,
    });
    runner.sync_and_update();

    assert_eq!(shown_texts(&runner)[0].characters, "テキスト");
}
