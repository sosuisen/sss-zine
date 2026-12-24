use freya::prelude::*;
use freya_testing::prelude::*;
use image::RgbaImage;
use tempfile::TempDir;

use super::color_history::show_with_history;
use super::color_panel::button_area;
use super::drawing_menu::role_areas;
use super::drawing_options::with_drawing;
use super::edit_menu::open;
use super::format_dialog::{
    open_question, open_size_dialog, press_choice, press_deselect, show_choosing_an_image,
    show_with_text,
};
use super::number_sliders::open_slider;
use super::saving::FakeDialog;
use super::scrolling::show_large_sheet;
use super::sheet_view::{Area, area_of, label_area, start};
use super::text::click;
use super::undo_keys::image_selected;
use super::waiting::settle;

const AWAY: (f64, f64) = (3., 3.);
const MARGIN: f32 = 2.;
const BUTTON: AccessibilityRole = AccessibilityRole::Button;
const CHECK_BOX: AccessibilityRole = AccessibilityRole::CheckBox;
const COMBO_BOX: AccessibilityRole = AccessibilityRole::ComboBox;
const GROUP: AccessibilityRole = AccessibilityRole::Group;
const ICON: AccessibilityRole = AccessibilityRole::SvgRoot;
const LIST_ITEM: AccessibilityRole = AccessibilityRole::ListItem;
const PLAIN: AccessibilityRole = AccessibilityRole::GenericContainer;
const RADIO: AccessibilityRole = AccessibilityRole::RadioButton;
const ROW: AccessibilityRole = AccessibilityRole::ListBoxOption;
const SLIDER: AccessibilityRole = AccessibilityRole::Slider;
const HAND: CursorIcon = CursorIcon::Pointer;
const NORMAL: CursorIcon = CursorIcon::Default;

type Named = (AccessibilityRole, &'static str);

fn area_named(runner: &TestingRunner, (role, name): Named) -> Area {
    runner
        .find(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == role && accessibility.builder.label() == Some(name))
                .then(|| area_of(&node))
        })
        .unwrap_or_else(|| panic!("missing {role:?} {name}"))
}

fn area_of_text(runner: &TestingRunner, text: &str) -> Area {
    runner
        .find_many(|node, element| {
            Label::try_downcast(element)
                .filter(|label| label.text == text)
                .map(|_| area_of(&node))
        })
        .pop()
        .unwrap_or_else(|| panic!("missing {text}"))
}

fn press(runner: &mut TestingRunner, named: Named) {
    let at = area_named(runner, named).center();
    click(runner, at);
}

fn painted(runner: &mut TestingRunner, area: Area) -> RgbaImage {
    let picture = image::load_from_memory(runner.render().as_bytes())
        .unwrap()
        .to_rgba8();
    image::imageops::crop_imm(
        &picture,
        (area.left - MARGIN) as u32,
        (area.top - MARGIN) as u32,
        (area.width + 2. * MARGIN) as u32,
        (area.height + 2. * MARGIN) as u32,
    )
    .to_image()
}

fn look_with_the_pointer_at(
    runner: &mut TestingRunner,
    area: Area,
    at: (f64, f64),
) -> (RgbaImage, CursorIcon) {
    runner.move_cursor(at);
    settle(runner);
    (painted(runner, area), runner.cursor_icon())
}

struct Looks {
    normal: RgbaImage,
    hovered: RgbaImage,
}

fn assert_changes(runner: &mut TestingRunner, area: Area, cursor: CursorIcon, name: &str) -> Looks {
    let (x, y) = area.center();
    let (normal, outside) = look_with_the_pointer_at(runner, area, AWAY);
    let (hovered, over) = look_with_the_pointer_at(runner, area, (x.into(), y.into()));
    let left = look_with_the_pointer_at(runner, area, AWAY);
    assert!(normal != hovered, "{name} does not change");
    assert_eq!(over, cursor, "{name}");
    assert_ne!(outside, HAND, "beside {name}");
    assert!(
        left == (normal.clone(), outside),
        "{name} does not change back"
    );
    Looks { normal, hovered }
}

fn assert_all_change(runner: &mut TestingRunner, cursor: CursorIcon, elements: &[Named]) {
    for named in elements {
        let area = area_named(runner, *named);
        assert_changes(runner, area, cursor, named.1);
    }
}

fn assert_text_buttons_change(runner: &mut TestingRunner, texts: &[&str]) {
    for text in texts {
        let area = area_of_text(runner, text);
        assert_changes(runner, area, HAND, text);
    }
}

fn assert_look_stays(runner: &mut TestingRunner, named: Named) -> CursorIcon {
    let area = area_named(runner, named);
    let (x, y) = area.center();
    let (normal, _) = look_with_the_pointer_at(runner, area, AWAY);
    let (hovered, over) = look_with_the_pointer_at(runner, area, (x.into(), y.into()));
    assert!(normal == hovered, "{} changes", named.1);
    over
}

fn assert_on_and_off_differ(
    runner: &mut TestingRunner,
    named: Named,
    turn_on: impl FnOnce(&mut TestingRunner),
) {
    let name = named.1;
    let area = area_named(runner, named);
    let off = assert_changes(runner, area, HAND, name);
    turn_on(runner);
    let on = assert_changes(runner, area, HAND, name);
    assert!(off.normal != on.normal, "{name} is not turned on");
    assert!(on.hovered != off.normal, "{name} looks off");
    assert!(on.hovered != off.hovered, "{name} looks hovered and off");
}

// ツールバーとオブジェクトパネルのボタンの上では、見た目が変わり、カーソルは指先の形になる。離れると、どちらも元に戻る。
#[test]
fn buttons_of_the_toolbar_and_the_object_panel_change_and_show_the_hand() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());

    assert_all_change(
        &mut runner,
        HAND,
        &[
            (BUTTON, "上下反転"),
            (BUTTON, "元画像へ戻す"),
            (BUTTON, "角度のスライダー"),
            (COMBO_BOX, "通常"),
            (BUTTON, "非表示にする"),
            (BUTTON, "削除"),
            (ICON, "テキストを追加"),
        ],
    );
    assert_text_buttons_change(&mut runner, &["－", "＋", "100%"]);
}

// チェックボックスとオブジェクトパネルの項目の上では、見た目だけが変わり、カーソルは元の形である。選択中の項目も、ほかの項目も同じである。
#[test]
fn check_box_and_the_items_of_the_object_panel_change_without_the_hand() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());

    assert_all_change(
        &mut runner,
        NORMAL,
        &[
            (CHECK_BOX, "縦横比固定"),
            (LIST_ITEM, "upper.png"),
            (LIST_ITEM, "lower.png"),
        ],
    );
}

// オブジェクトパネルの選択中の項目は、ポインターを重ねても青いままである。ほかの項目は、重ねても灰色である。
#[test]
fn selected_item_of_the_object_panel_stays_blue_under_the_pointer() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());

    let are_blue = ["upper.png", "lower.png"].map(|name| {
        let item = area_named(&runner, (LIST_ITEM, name));
        let looks = assert_changes(&mut runner, item, NORMAL, name);
        [looks.normal, looks.hovered].map(|look| {
            let [red, _, blue, _] = look.get_pixel(look.width() - 5, look.height() / 2).0;
            blue > red.saturating_add(20)
        })
    });

    assert_eq!(are_blue, [[true, true], [false, false]]);
}

// オンのボタンも、ポインターを重ねると見た目が変わり、カーソルは指先の形になる。そのときも、オフのボタンと同じ見た目にはならない。
#[test]
fn hovered_button_that_is_on_looks_different_from_the_one_that_is_off() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    let flip = (BUTTON, "左右反転");
    assert_on_and_off_differ(&mut runner, flip, |runner| press(runner, flip));

    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    for control in [(CHECK_BOX, "太字"), (RADIO, "中央")] {
        assert_on_and_off_differ(&mut runner, control, |runner| {
            press_choice(runner, control.1);
        });
    }
}

// 文字の書式のダイアログのフォントのボタン、▼、閉じるボタン、色の見本の上では、見た目が変わり、カーソルは指先の形になる。
#[test]
fn elements_of_the_format_dialog_change_under_the_pointer() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());

    assert_all_change(
        &mut runner,
        HAND,
        &[
            (COMBO_BOX, "既定のフォント"),
            (BUTTON, "フォントサイズのスライダー"),
            (ICON, "閉じる"),
        ],
    );
    let swatch = button_area(&runner, "文字の色");
    assert_changes(&mut runner, swatch, HAND, "the swatch");
}

// 押せない要素の上では、見た目が変わらず、カーソルは指先の形にならない。影を付けていないときの影のずれの▼と影の色の見本、何も選択していないときの合成方法のボタン、角度の▼、反転のボタンがそうである。
#[test]
fn disabled_elements_do_not_change_and_do_not_show_the_hand() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    let shadow = (BUTTON, "影の横のずれのスライダー");
    assert_eq!(assert_look_stays(&mut runner, shadow), NORMAL);
    let shadow_color = button_area(&runner, "影の色").center();
    assert_eq!(cursor_at(&mut runner, shadow_color), NORMAL);

    press_deselect(&mut runner);

    for named in [
        (COMBO_BOX, ""),
        (BUTTON, "角度のスライダー"),
        (BUTTON, "左右反転"),
    ] {
        assert_eq!(assert_look_stays(&mut runner, named), NORMAL, "{}", named.1);
    }
}

// 色を選ぶパネルのスポイトのボタンの上では、オンでもオフでも、見た目が変わり、カーソルは指先の形になる。色の履歴の色の上では、見た目だけが変わる。
#[test]
fn history_colors_and_the_eyedropper_button_change_under_the_pointer() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_history(&dir, &["#ff0000", "#0000ff"]);
    let swatch = button_area(&runner, "文字の色").center();
    click(&mut runner, swatch);

    assert_all_change(&mut runner, NORMAL, &[(BUTTON, "履歴の色 #0000ff")]);
    let eyedropper = (BUTTON, "スポイト");
    assert_on_and_off_differ(&mut runner, eyedropper, |runner| press(runner, eyedropper));
}

// 帯や面の形の要素は、ポインターを重ねても見た目が変わらず、カーソルは指先の形にならない。色のパネルのRGBの帯、色相、彩度と明度、数の欄のスライダー、スクロールバーのつまみがそうである。
#[test]
fn bars_and_color_areas_do_not_change_under_the_pointer() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_history(&dir, &["#ff0000"]);
    let swatch = button_area(&runner, "文字の色").center();
    click(&mut runner, swatch);
    for (named, cursor) in [
        ((SLIDER, "Rのスライダー"), NORMAL),
        ((GROUP, "色相"), NORMAL),
        ((GROUP, "彩度と明度"), CursorIcon::Crosshair),
    ] {
        assert_eq!(assert_look_stays(&mut runner, named), cursor, "{}", named.1);
    }

    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    open_slider(&mut runner, "フォントサイズ");
    let slider = (SLIDER, "フォントサイズ");
    assert_eq!(assert_look_stays(&mut runner, slider), NORMAL);

    let dir = TempDir::new().unwrap();
    let mut runner = show_large_sheet(&dir);
    let thumb = (PLAIN, "横のスクロールバーのつまみ");
    assert_eq!(assert_look_stays(&mut runner, thumb), NORMAL);
}

// 描画オプションの選択肢の行の上では、見た目だけが変わる。選ばれている行も、ほかの行も同じである。「ランダム」のボタンの上では、カーソルも指先の形になる。
#[test]
fn rows_of_the_drawing_options_change_without_the_hand() {
    let dir = TempDir::new().unwrap();
    let mut runner = with_drawing(&dir);

    assert_all_change(&mut runner, NORMAL, &[(ROW, "STAR"), (ROW, "LOOP")]);
    assert_text_buttons_change(&mut runner, &["ランダム"]);
}

// 開始画面とダイアログの、文字のボタン、台紙サイズのボタン、言語のボタン、リンクの上では、見た目が変わり、カーソルは指先の形になる。
#[test]
fn buttons_and_the_link_of_the_dialogs_change_and_show_the_hand() {
    let dir = TempDir::new().unwrap();
    let mut runner = start(dir.path(), (1024., 768.), 1.);
    runner.sync_and_update();
    assert_text_buttons_change(&mut runner, &["新規作成", "保存したファイルを開く"]);

    let dir = TempDir::new().unwrap();
    let mut runner = show_choosing_an_image(&dir);
    open_question(&mut runner);
    assert_text_buttons_change(&mut runner, &["保存", "保存しない", "キャンセル"]);

    let dir = TempDir::new().unwrap();
    let mut runner = show_choosing_an_image(&dir);
    open_size_dialog(&mut runner);
    assert_all_change(&mut runner, HAND, &[(COMBO_BOX, "ユーザー指定値")]);

    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    choose_in_the_file_menu(&mut runner, "アプリの設定...");
    assert_all_change(&mut runner, HAND, &[(RADIO, "English"), (RADIO, "日本語")]);

    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    choose_in_the_file_menu(&mut runner, "このアプリについて");
    let link = label_area(&runner, |text| text.starts_with("https://")).expect("missing the link");
    assert_changes(&mut runner, link, HAND, "the link");
}

fn choose_in_the_file_menu(runner: &mut TestingRunner, item: &str) {
    open(runner, "ファイル");
    let at = area_of_text(runner, item).center();
    click(runner, at);
    settle(runner);
}

// メニューの行の見出しの上では、カーソルは元の形である。
#[test]
fn title_of_the_menu_row_does_not_show_the_hand() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    let title = area_of_text(&runner, "ファイル");

    assert_changes(&mut runner, title, NORMAL, "the title");
}

fn cursor_at(runner: &mut TestingRunner, (x, y): (f32, f32)) -> CursorIcon {
    runner.move_cursor((f64::from(x), f64::from(y)));
    settle(runner);
    runner.cursor_icon()
}

fn assert_no_hand_after_moving_onto(runner: &mut TestingRunner, cover: Area) {
    const STEP: f32 = 6.;
    const BESIDE: f32 = 3.;
    let (right, bottom) = (cover.left + cover.width, cover.top + cover.height);
    let columns = (1..).map(|step| cover.left + STEP * step as f32);
    let rows = (1..).map(|step| cover.top + STEP * step as f32);
    let across_the_edge = columns
        .take_while(|x| *x < right - STEP)
        .flat_map(|x| {
            [
                ((x, cover.top - BESIDE), (x, cover.top + BESIDE)),
                ((x, bottom + BESIDE), (x, bottom - BESIDE)),
            ]
        })
        .chain(rows.take_while(|y| *y < bottom - STEP).flat_map(|y| {
            [
                ((cover.left - BESIDE, y), (cover.left + BESIDE, y)),
                ((right + BESIDE, y), (right - BESIDE, y)),
            ]
        }));
    let mut hands = 0;
    for (outside, inside) in across_the_edge {
        if cursor_at(runner, outside) == HAND {
            hands += 1;
            assert_eq!(cursor_at(runner, inside), NORMAL, "{outside:?} {inside:?}");
        }
    }
    assert!(hands > 0, "no button beside {cover:?}");
}

// ボタンを押してダイアログが出たあと、ポインターが動くと、ボタンのあった所でも、カーソルは元の形に戻る。暗くなった背景の下のボタンは、指先の形を頼まない。
#[test]
fn hand_goes_away_when_the_pointer_moves_on_a_dialog_that_covers_the_pressed_button() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_choosing_an_image(&dir);
    let button = area_named(&runner, (ICON, "新規作成")).center();
    assert_eq!(cursor_at(&mut runner, button), HAND);

    open_question(&mut runner);
    settle(&mut runner);

    assert_eq!(cursor_at(&mut runner, button), NORMAL);
}

// ボタンの一部に重なったメニューの上へポインターを移すと、カーソルは元の形に戻る。
#[test]
fn hand_goes_away_on_a_menu_that_covers_a_part_of_a_button() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    open(&mut runner, "編集");
    let menu = role_areas(&runner, AccessibilityRole::Menu)[0];

    assert_no_hand_after_moving_onto(&mut runner, menu);
}

// ボタンの一部に重なったフォントの一覧の上へポインターを移すと、カーソルは元の形に戻る。
#[test]
fn hand_goes_away_on_a_list_that_covers_a_part_of_a_button() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    press(&mut runner, (COMBO_BOX, "既定のフォント"));
    settle(&mut runner);
    let list = role_areas(&runner, AccessibilityRole::ListBox)[0];

    assert_no_hand_after_moving_onto(&mut runner, list);
}

// ボタンの一部に重なったスライダーの箱の上へポインターを移すと、カーソルは元の形に戻る。
#[test]
fn hand_goes_away_on_the_box_of_a_slider_that_covers_a_part_of_a_button() {
    let dir = TempDir::new().unwrap();
    let mut runner = show_with_text(&dir, &FakeDialog::default());
    open_slider(&mut runner, "フォントサイズ");
    let slider = role_areas(&runner, AccessibilityRole::Pane)[0];

    assert_no_hand_after_moving_onto(&mut runner, slider);
}
