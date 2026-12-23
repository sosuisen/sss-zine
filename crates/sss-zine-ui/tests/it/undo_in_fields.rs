use freya::prelude::*;
use freya_testing::prelude::*;
use sss_zine_ui::{EditCommand, MenuBar, MenuCommand};
use tempfile::TempDir;

use super::SHORTCUT_KEY;
use super::angle_field::OPACITY;
use super::blend_menu::image_opened_by_the_menu_bar;
use super::color_panel::{TEXT_COLOR, button_area, type_in_panel};
use super::dragging::point;
use super::edit_menu;
use super::format_dialog::press_choice;
use super::format_spacing::{focus, input, replace};
use super::leaving::press_discard;
use super::modal_input::{press_menu, with_menu_bar};
use super::saving::{FakeDialog, show};
use super::selection::frame_areas;
use super::sheet_size_dialog::{fields, focus_width, send_in_one_batch, typed_character};
use super::size_fields::width_name;
use super::text::{add_sample_text, click};
use super::typing::compose;
use super::undo_keys::{
    assert_frame, characters, image_selected, key, move_by, moved_twice_and_undone, redo,
    type_apart, undo,
};
use super::waiting::{focused_role, settle};

const ANGLE: &str = "角度";
const WAYS: [Way; 4] = [Way::Key, Way::KeyBesideMenuBar, Way::Row, Way::MenuBar];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Key,
    KeyBesideMenuBar,
    Row,
    MenuBar,
}

struct Screen {
    way: Way,
    runner: TestingRunner,
    menu_bar: MenuBar,
}

impl Screen {
    fn with_image(dir: &TempDir, way: Way) -> Self {
        let (runner, menu_bar) = if matches!(way, Way::Key | Way::Row) {
            (image_selected(dir, &FakeDialog::default()), MenuBar::new())
        } else {
            let opened = image_opened_by_the_menu_bar(dir);
            (opened.runner, opened.menu_bar)
        };
        Self {
            way,
            runner,
            menu_bar,
        }
    }

    fn with_text(dir: &TempDir, way: Way) -> Self {
        let menu_bar = MenuBar::new();
        let dialog = FakeDialog::default();
        let mut runner = if matches!(way, Way::Key | Way::Row) {
            show(dir, &dialog)
        } else {
            with_menu_bar(dir, &dialog, &menu_bar)
        };
        add_sample_text(&mut runner);
        settle(&mut runner);
        Self {
            way,
            runner,
            menu_bar,
        }
    }

    fn give(&mut self, command: EditCommand) {
        match (self.way, command) {
            (Way::Key | Way::KeyBesideMenuBar, EditCommand::Undo) => undo(&mut self.runner),
            (Way::Key | Way::KeyBesideMenuBar, EditCommand::Redo) => redo(&mut self.runner),
            (Way::Row, EditCommand::Undo) => {
                edit_menu::choose(&mut self.runner, edit_menu::UNDO);
            }
            (Way::Row, EditCommand::Redo) => {
                edit_menu::choose(&mut self.runner, edit_menu::REDO);
            }
            (Way::MenuBar, _) => {
                self.menu_bar.press_edit(command);
                settle(&mut self.runner);
            }
        }
    }

    fn is_in_a_field(&mut self) -> bool {
        focused_role(&mut self.runner) == Some(AccessibilityRole::TextInput)
    }
}

// 履歴が空のときに欄に打った値は、確定する前でも、1回の取り消しで全体が戻り、欄はフォーカスを失う。やり直すと、打ち終えた値に進む。打ちながら効く不透明度の欄でも、離れたときに効く幅と角度の欄でも、キーでも、どちらのメニューの項目でも、同じである。
#[test]
fn value_typed_with_an_empty_history_is_taken_back_by_one_undo() {
    for way in WAYS {
        for (name, text) in [(OPACITY, "42"), (width_name(), "57"), (ANGLE, "15")] {
            let dir = TempDir::new().unwrap();
            let mut screen = Screen::with_image(&dir, way);
            let frame = frame_areas(&screen.runner)[0];
            let before = input(&screen.runner, name).text;
            replace(&mut screen.runner, name, text);
            assert_eq!(input(&screen.runner, name).text, text, "{way:?} {name}");

            screen.give(EditCommand::Undo);
            assert!(!screen.is_in_a_field(), "{way:?} {name}");
            assert_eq!(input(&screen.runner, name).text, before, "{way:?} {name}");
            assert_frame(&screen.runner, frame);

            screen.give(EditCommand::Redo);
            assert_eq!(input(&screen.runner, name).text, text, "{way:?} {name}");
            screen.give(EditCommand::Undo);
            assert_eq!(input(&screen.runner, name).text, before, "{way:?} {name}");
        }
    }
}

// テキストの書式の欄に打った値も、1回の取り消しで全体が戻る。その前の移動は戻らない。キーでも、どちらのメニューの項目でも、同じである。
#[test]
fn value_typed_in_a_format_field_is_taken_back_without_the_step_before() {
    for way in WAYS {
        for (name, text) in [
            ("フォントサイズ", "31"),
            ("文字の間隔", "12"),
            ("行の高さ", "140"),
            ("影の横のずれ", "23"),
            ("影のぼかし", "23"),
            ("影の色のコード", "#123456"),
        ] {
            let dir = TempDir::new().unwrap();
            let mut screen = Screen::with_text(&dir, way);
            press_choice(&mut screen.runner, "影");
            settle(&mut screen.runner);
            move_by(&mut screen.runner, (20., 30.));
            let moved = frame_areas(&screen.runner)[0];
            let before = input(&screen.runner, name).text;
            replace(&mut screen.runner, name, text);
            assert_eq!(input(&screen.runner, name).text, text, "{way:?} {name}");

            screen.give(EditCommand::Undo);

            assert!(!screen.is_in_a_field(), "{way:?} {name}");
            assert_eq!(input(&screen.runner, name).text, before, "{way:?} {name}");
            assert_frame(&screen.runner, moved);
        }
    }
}

// 描画オプションの数の欄に打った値も、キーの1回の取り消しで全体が戻る。
#[test]
fn value_typed_in_a_drawing_option_is_taken_back_by_one_undo() {
    const POINTS: &str = "POINTS";
    let dir = TempDir::new().unwrap();
    let mut runner = super::drawing_options::with_drawing(&dir);
    super::drawing_options::reveal(&mut runner, POINTS);
    let before = input(&runner, POINTS).text;
    replace(&mut runner, POINTS, "7");
    assert_eq!(input(&runner, POINTS).text, "7");

    undo(&mut runner);

    assert_eq!(input(&runner, POINTS).text, before);
}

// 欄で何も変えていないときの取り消しは、欄からフォーカスを外し、その前の台紙の操作を1つだけ戻す。
#[test]
fn undo_in_an_untouched_field_takes_back_the_step_before() {
    for way in WAYS {
        let dir = TempDir::new().unwrap();
        let mut screen = Screen::with_image(&dir, way);
        move_by(&mut screen.runner, (30., 20.));
        let second = frame_areas(&screen.runner)[0];
        move_by(&mut screen.runner, (30., 20.));
        focus(&mut screen.runner, width_name());

        screen.give(EditCommand::Undo);

        assert!(!screen.is_in_a_field(), "{way:?}");
        assert_frame(&screen.runner, second);
    }
}

// 正しくない値を打った欄では、値は離れたときの決まりで捨てられ、欄は前の値に戻る。取り消しは、その前の台紙の操作を1つだけ戻す。
#[test]
fn undo_in_a_field_with_an_invalid_value_takes_back_one_step() {
    for way in WAYS {
        for name in [width_name(), OPACITY] {
            let dir = TempDir::new().unwrap();
            let mut screen = Screen::with_image(&dir, way);
            let before = input(&screen.runner, name).text;
            move_by(&mut screen.runner, (30., 20.));
            let second = frame_areas(&screen.runner)[0];
            move_by(&mut screen.runner, (30., 20.));
            replace(&mut screen.runner, name, "abc");

            screen.give(EditCommand::Undo);

            assert!(!screen.is_in_a_field(), "{way:?} {name}");
            assert_eq!(input(&screen.runner, name).text, before, "{way:?} {name}");
            assert_frame(&screen.runner, second);
        }
    }
}

fn pressed(letter: &str, modifiers: Modifiers) -> PlatformEvent {
    PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character(letter.to_owned()),
        code: Code::Unidentified,
        modifiers,
    }
}

// 値を打つキーと取り消しのキーが、描き直す前にまとめて届いても、値の確定が先になり、取り消しの1回目は値の全体を、2回目はその前の移動を戻す。
#[test]
fn undo_keys_in_the_same_batch_as_the_typing_come_after_the_value() {
    for name in [OPACITY, width_name()] {
        for undos in 1..=2 {
            let dir = TempDir::new().unwrap();
            let mut runner = image_selected(&dir, &FakeDialog::default());
            let first = frame_areas(&runner)[0];
            let before = input(&runner, name).text;
            move_by(&mut runner, (30., 20.));
            let second = frame_areas(&runner)[0];
            focus(&mut runner, name);

            let mut events = vec![
                pressed("a", SHORTCUT_KEY),
                typed_character("4"),
                typed_character("2"),
            ];
            events.extend((0..undos).map(|_| pressed("z", SHORTCUT_KEY)));
            send_in_one_batch(&mut runner, events);

            assert_eq!(input(&runner, name).text, before, "{name} {undos}");
            assert_frame(&runner, if undos == 1 { second } else { first });
        }
    }
}

// 欄での取り消しのキーと、オブジェクトを押すマウスのボタンが、描き直す前にまとめて届くと、欄はフォーカスを失うが、押している間は取り消さない。
#[test]
fn undo_key_in_a_field_gives_way_to_a_press_that_comes_before_the_field_is_left() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    move_by(&mut runner, (30., 20.));
    let moved = frame_areas(&runner)[0];
    focus(&mut runner, width_name());

    let (x, y) = moved.center();
    send_in_one_batch(
        &mut runner,
        vec![
            pressed("z", SHORTCUT_KEY),
            PlatformEvent::Mouse {
                name: MouseEventName::MouseDown,
                cursor: (f64::from(x), f64::from(y)).into(),
                button: Some(MouseButton::Left),
            },
        ],
    );
    assert_frame(&runner, moved);
    assert_ne!(
        focused_role(&mut runner),
        Some(AccessibilityRole::TextInput)
    );
    runner.release_cursor(point((x, y)));
    settle(&mut runner);

    assert_frame(&runner, moved);
}

// 欄にフォーカスがある間も、ShiftとショートカットのキーとZは、やり直しである。Ctrl+Yも、macOSのほかでは、やり直しである。どちらも、欄からフォーカスを外す。
#[test]
fn redo_keys_in_a_field_redo_the_sheet() {
    let y = (!cfg!(target_os = "macos")).then_some(("y", SHORTCUT_KEY));
    for (letter, modifiers) in [("Z", SHORTCUT_KEY | Modifiers::SHIFT)]
        .into_iter()
        .chain(y)
    {
        let dir = TempDir::new().unwrap();
        let mut runner = image_selected(&dir, &FakeDialog::default());
        let [_, _, third] = moved_twice_and_undone(&mut runner);
        focus(&mut runner, width_name());

        key(&mut runner, letter, modifiers);

        assert_frame(&runner, third);
        assert_ne!(
            focused_role(&mut runner),
            Some(AccessibilityRole::TextInput)
        );
    }
}

// Caps Lockを入れていて字が大文字で届いても、欄の中のショートカットのキーとZは、取り消しである。
#[test]
fn undo_key_in_a_field_takes_an_uppercase_letter() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    let [first, _, _] = moved_twice_and_undone(&mut runner);
    focus(&mut runner, width_name());

    key(&mut runner, "Z", SHORTCUT_KEY);

    assert_frame(&runner, first);
}

// 欄での日本語入力の変換中は、キーでもメニューバーの項目でも、何も起きない。欄はフォーカスを失わず、台紙は変わらない。
#[test]
fn nothing_happens_during_a_composition_in_a_field() {
    for way in [Way::Key, Way::KeyBesideMenuBar, Way::MenuBar] {
        let dir = TempDir::new().unwrap();
        let mut screen = Screen::with_image(&dir, way);
        let [_, second, _] = moved_twice_and_undone(&mut screen.runner);
        focus(&mut screen.runner, width_name());
        compose(&mut screen.runner, "に");
        settle(&mut screen.runner);

        for command in [EditCommand::Undo, EditCommand::Redo] {
            screen.give(command);
            assert!(screen.is_in_a_field(), "{way:?}");
            assert_frame(&screen.runner, second);
        }
    }
}

// 欄での日本語入力の変換を終えずに、ほかの欄へ移ってから同じ欄に戻ると、変換は終わったものとして、取り消せる。
#[test]
fn undo_works_after_coming_back_to_a_field_left_during_a_composition() {
    for way in [Way::Key, Way::KeyBesideMenuBar, Way::MenuBar] {
        let dir = TempDir::new().unwrap();
        let mut screen = Screen::with_image(&dir, way);
        let [first, _, _] = moved_twice_and_undone(&mut screen.runner);
        focus(&mut screen.runner, width_name());
        compose(&mut screen.runner, "に");
        settle(&mut screen.runner);
        focus(&mut screen.runner, super::size_fields::height_name());
        focus(&mut screen.runner, width_name());

        screen.give(EditCommand::Undo);

        assert!(!screen.is_in_a_field(), "{way:?}");
        assert_frame(&screen.runner, first);
    }
}

// 欄での取り消しのキーと、その欄のクリックが、描き直す前にまとめて届いても、取り消しは、すぐに1回だけ行われる。後で欄を離れたときに、遅れて行われることはない。
#[test]
fn undo_key_followed_by_a_click_on_the_field_undoes_once_and_at_once() {
    let dir = TempDir::new().unwrap();
    let mut runner = image_selected(&dir, &FakeDialog::default());
    move_by(&mut runner, (30., 20.));
    let second = frame_areas(&runner)[0];
    move_by(&mut runner, (30., 20.));
    focus(&mut runner, width_name());
    let (x, y) = input(&runner, width_name()).area.center();
    let mouse = |name| PlatformEvent::Mouse {
        name,
        cursor: (f64::from(x), f64::from(y)).into(),
        button: Some(MouseButton::Left),
    };

    send_in_one_batch(
        &mut runner,
        vec![
            pressed("z", SHORTCUT_KEY),
            mouse(MouseEventName::MouseDown),
            mouse(MouseEventName::MouseUp),
        ],
    );
    assert_frame(&runner, second);
    runner.press_key(Key::Named(NamedKey::Escape));
    settle(&mut runner);

    assert_frame(&runner, second);
}

// モーダルのダイアログの欄では、キーでもメニューバーの項目でも、何も起きない。欄は、打った文字とフォーカスを保ち、台紙は変わらない。
#[test]
fn nothing_happens_in_a_field_of_a_modal_dialog() {
    for way in [Way::KeyBesideMenuBar, Way::MenuBar] {
        let dir = TempDir::new().unwrap();
        let mut screen = Screen::with_image(&dir, way);
        let [_, second, _] = moved_twice_and_undone(&mut screen.runner);
        press_menu(&mut screen.runner, &screen.menu_bar, MenuCommand::New);
        press_discard(&mut screen.runner);
        focus_width(&mut screen.runner);
        settle(&mut screen.runner);
        screen.runner.write_text("7");
        settle(&mut screen.runner);
        let typed = fields(&screen.runner)[0].text.clone();

        for command in [EditCommand::Undo, EditCommand::Redo] {
            screen.give(command);
            assert!(screen.is_in_a_field(), "{way:?}");
            assert_eq!(fields(&screen.runner)[0].text, typed, "{way:?}");
            assert_frame(&screen.runner, second);
        }
    }
}

// 台紙を作る前のダイアログの欄でも、取り消しとやり直しのキーは、何もしない。欄は、打った文字とフォーカスを保つ。
#[test]
fn nothing_happens_in_a_field_before_the_sheet_is_made() {
    let dir = TempDir::new().unwrap();
    let mut runner = super::sheet_size_dialog::launch(dir.path());
    focus_width(&mut runner);
    settle(&mut runner);
    runner.write_text("7");
    settle(&mut runner);
    let typed = fields(&runner)[0].text.clone();

    undo(&mut runner);
    assert_eq!(fields(&runner)[0].text, typed);
    redo(&mut runner);

    assert_eq!(fields(&runner)[0].text, typed);
    assert_eq!(
        focused_role(&mut runner),
        Some(AccessibilityRole::TextInput)
    );
}

// 台紙の設定のダイアログの欄でも、取り消しとやり直しのキーは、何もしない。欄は、打った文字とフォーカスを保つ。
#[test]
fn nothing_happens_in_a_field_of_the_sheet_settings() {
    let dir = TempDir::new().unwrap();
    let mut runner = super::sheet_settings::show_settings(&dir);
    focus_width(&mut runner);
    runner.press_key(Key::Named(NamedKey::Backspace));
    settle(&mut runner);
    let typed = fields(&runner)[0].text.clone();
    assert_ne!(typed, "600");

    undo(&mut runner);
    assert_eq!(fields(&runner)[0].text, typed);
    redo(&mut runner);

    assert_eq!(fields(&runner)[0].text, typed);
    assert_eq!(
        focused_role(&mut runner),
        Some(AccessibilityRole::TextInput)
    );
}

// 色を選ぶパネルの欄では、キーでもメニューバーの項目でも、何も起きない。欄は、打った文字とフォーカスを保つ。
#[test]
fn nothing_happens_in_a_field_of_the_color_panel() {
    for way in [Way::Key, Way::KeyBesideMenuBar, Way::MenuBar] {
        for (name, text) in [("R", "12"), ("HEX", "12345")] {
            let dir = TempDir::new().unwrap();
            let mut screen = Screen::with_text(&dir, way);
            let swatch = button_area(&screen.runner, TEXT_COLOR).center();
            click(&mut screen.runner, swatch);
            type_in_panel(&mut screen.runner, name, text);
            assert_eq!(input(&screen.runner, name).text, text, "{way:?}");

            for command in [EditCommand::Undo, EditCommand::Redo] {
                screen.give(command);
                assert!(screen.is_in_a_field(), "{way:?} {name}");
                assert_eq!(input(&screen.runner, name).text, text, "{way:?}");
                assert_eq!(characters(&screen.runner), "テキスト", "{way:?}");
            }
        }
    }
}

// カーソルが出ているテキストオブジェクトでは、1回の取り消しが、打った文字を1つのまとまりだけ戻す。キーでも、どちらのメニューの項目でも、同じである。
#[test]
fn undo_in_an_edited_text_takes_back_one_run_of_typing() {
    for way in WAYS {
        let dir = TempDir::new().unwrap();
        let mut screen = Screen::with_text(&dir, way);
        type_apart(&mut screen.runner, " b");
        assert_eq!(characters(&screen.runner), "テキスト b", "{way:?}");

        screen.give(EditCommand::Undo);

        assert_eq!(characters(&screen.runner), "テキスト ", "{way:?}");
    }
}
