use std::path::{Path, PathBuf};

use sss_zine_core::{Effect, Event, Model, ScreenEffect};

use super::overwriting::{saved_as, saved_model};
use super::saving::{model_with_image_and_selected_text, model_with_selected_empty_text, written};

pub(super) fn asked_name(effects: &[Effect]) -> Option<String> {
    let [Effect::Screen(ScreenEffect::AskSavePath { default_name })] = effects else {
        panic!("{effects:?}");
    };
    default_name.clone()
}

// 開いているファイルも、ドロップした画像もないときに「別名で保存...」を押すと、名前を決めずに保存先を尋ねる。既定の名前は、画面が言語に合わせて作る。
#[test]
fn save_as_without_a_file_or_a_dropped_image_asks_without_a_name() {
    let mut model = model_with_selected_empty_text();

    let effects = model.handle(Event::SaveAsPressed);

    assert_eq!(asked_name(&effects), None);
}

// 開いているファイルがあるときに「別名で保存...」を押すと、上書きせず、そのファイルの名前で保存先を尋ねる。
#[test]
fn save_as_with_an_open_file_asks_with_its_name() {
    let mut model = model_with_image_and_selected_text();
    saved_as(&mut model, "folder/sample.zine");
    model.handle(Event::AddTextPressed);

    let effects = model.handle(Event::SaveAsPressed);

    assert_eq!(asked_name(&effects).as_deref(), Some("sample.zine"));
}

// 保存していない変更がなくても、「別名で保存...」は保存先を尋ねる。
#[test]
fn save_as_without_unsaved_changes_asks_where_to_save() {
    let mut model = saved_model();

    let effects = model.handle(Event::SaveAsPressed);

    assert_eq!(asked_name(&effects).as_deref(), Some("sample.zine"));
}

// 「別名で保存...」で書けたファイルが、開いているファイルになり、次の「保存」はそのファイルに上書きする。
#[test]
fn file_saved_as_becomes_the_open_file() {
    let mut model = saved_model();
    model.handle(Event::SaveAsPressed);
    let effects = model.handle(Event::SavePathChosen(PathBuf::from("other")));
    let [Effect::Screen(ScreenEffect::DrawThumbnail { path, .. })] = &effects[..] else {
        panic!("{effects:?}");
    };
    model.handle(Event::SaveFileWritten {
        path: path.clone(),
        succeeded: true,
    });
    model.handle(Event::AddTextPressed);

    let effects = model.handle(Event::SavePressed);

    assert_eq!(model.file_path(), Some(Path::new("other.zine")));
    assert!(
        matches!(&effects[..], [Effect::Screen(ScreenEffect::DrawThumbnail { path, .. })] if path.as_path() == Path::new("other.zine")),
        "{effects:?}"
    );
}

// 「別名で保存...」を押すと、保存の失敗は消える。描き手の操作だからである。
#[test]
fn save_as_clears_the_save_failure() {
    let mut model = model_with_image_and_selected_text();
    written(&mut model, false);

    model.handle(Event::SaveAsPressed);

    assert!(!model.has_save_failed());
}

// 台紙が作られる前に「別名で保存...」が届くと、panicする。
#[test]
#[should_panic(expected = "contract: SaveAsPressed must not arrive before the sheet is made")]
fn save_as_event_panics_before_the_sheet_is_made() {
    Model::new(None).handle(Event::SaveAsPressed);
}
