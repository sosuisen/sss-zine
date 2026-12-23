use std::path::PathBuf;

use sss_zine_core::{
    BackgroundImageChoice, Effect, Event, FileEffect, Model, ScreenEffect, Selection,
};
use sss_zine_document::{RgbColor, SheetSize};

use super::creating::replace_sheet;
use super::images::{model_with_sheet, png};
use super::overwriting::saved_model;
use super::saving::{model_with_image_and_selected_text, save_to, written};

fn size(width: u32, height: u32) -> SheetSize {
    SheetSize::new(width, height).unwrap()
}

fn new_sheet(model: &mut Model) -> Vec<Effect> {
    replace_sheet(model, size(640, 480))
}

// 新しい台紙は、今の台紙を、選んだサイズの、オブジェクトのない台紙に置き換える。
#[test]
fn new_sheet_replaces_the_sheet_with_an_empty_sheet_of_the_size() {
    let mut model = model_with_image_and_selected_text();
    model.handle(Event::BackgroundColorChosen(RgbColor::new(0, 0, 128)));

    new_sheet(&mut model);

    let sheet = model.sheet().unwrap();
    assert_eq!(sheet.size(), size(640, 480));
    assert!(sheet.objects().is_empty());
    assert!(sheet.background_image().is_none());
    assert_eq!(sheet.background(), RgbColor::new(0, 0, 128));
}

// 新しい台紙では、開いているファイルがなくなり、保存していない変更がある。
#[test]
fn new_sheet_has_unsaved_changes_and_no_file() {
    let mut model = saved_model();

    new_sheet(&mut model);

    assert_eq!(model.file_path(), None);
    assert!(model.has_unsaved_changes());
}

// 新しい台紙で「保存」を押すと、前のファイルに上書きせず、保存先を尋ねる。
#[test]
fn pressing_save_on_a_new_sheet_asks_where_to_save() {
    let mut model = saved_model();
    new_sheet(&mut model);

    let effects = model.handle(Event::SavePressed);

    assert!(
        matches!(
            &effects[..],
            [Effect::Screen(ScreenEffect::AskSavePath { .. })]
        ),
        "{effects:?}"
    );
}

// 新しい台紙では、選択が外れる。
#[test]
fn new_sheet_clears_the_selection() {
    let mut model = model_with_image_and_selected_text();

    new_sheet(&mut model);

    assert_eq!(model.selection(), Selection::NoSelection);
    assert!(model.selected_text_mut().is_none());
}

// 新しい台紙では、置き方の選択を待っていた背景画像は、捨てられる。
#[test]
fn new_sheet_drops_the_image_that_waits_for_its_placement() {
    let mut model = model_with_sheet();
    let image = png("sample.png", 20, 10);
    model.handle(Event::BackgroundImagePressed);
    model.handle(Event::BackgroundImagePathChosen(image.path.clone()));
    model.handle(Event::BackgroundImageRead {
        path: image.path,
        bytes: Some(image.bytes),
    });

    new_sheet(&mut model);

    assert!(model.pending_background_image().is_none());
}

// 背景画像のファイルを尋ねている間に新しい台紙にしても、尋ねたままである。選ばれた画像は、新しい台紙の置き方の選択を待つ。
#[test]
fn image_chosen_after_a_new_sheet_waits_for_its_placement_on_the_new_sheet() {
    let mut model = model_with_sheet();
    let image = png("sample.png", 20, 10);
    model.handle(Event::BackgroundImagePressed);

    new_sheet(&mut model);

    assert!(model.is_asking_background_image());
    model.handle(Event::BackgroundImagePathChosen(image.path.clone()));
    model.handle(Event::BackgroundImageRead {
        path: image.path,
        bytes: Some(image.bytes),
    });
    model.handle(Event::BackgroundImagePlaced(BackgroundImageChoice::Actual));
    let sheet = model.sheet().unwrap();
    assert_eq!(sheet.size(), size(640, 480));
    assert!(sheet.background_image().is_some());
}

// 保存の結果が届く前に新しい台紙にすると、届いた結果は捨てられる。新しい台紙は、そのファイルを開いているファイルにしない。
#[test]
fn save_result_after_a_new_sheet_is_dropped() {
    let mut model = model_with_image_and_selected_text();
    let (path, _) = save_to(&mut model, "sample.zine");
    new_sheet(&mut model);

    model.handle(Event::SaveFileWritten {
        path,
        succeeded: true,
    });

    assert_eq!(model.file_path(), None);
    assert!(model.has_unsaved_changes());
}

// 保存先を尋ねている間に新しい台紙にすると、選ばれた保存先には、新しい台紙が書かれる。台紙が変わった後の保存先の選択と、同じである。
#[test]
fn save_path_chosen_after_a_new_sheet_writes_the_new_sheet() {
    let mut model = model_with_image_and_selected_text();
    model.handle(Event::SavePressed);
    new_sheet(&mut model);

    let effects = model.handle(Event::SavePathChosen(PathBuf::from("other.zine")));

    let [Effect::Screen(ScreenEffect::DrawThumbnail { path, .. })] = &effects[..] else {
        panic!("{effects:?}");
    };
    model.handle(Event::SaveFileWritten {
        path: path.clone(),
        succeeded: true,
    });
    assert!(!model.has_unsaved_changes());
    assert!(model.sheet().unwrap().objects().is_empty());
}

// 新しい台紙のサイズは、次の新しい台紙のために覚えられ、設定を書くエフェクトが返る。
#[test]
fn new_sheet_remembers_the_size_and_writes_the_settings() {
    let mut model = model_with_sheet();

    let effects = new_sheet(&mut model);

    let [Effect::File(FileEffect::WriteSettings(content))] = &effects[..] else {
        panic!("{effects:?}");
    };
    assert_eq!(Model::new(Some(content)).last_sheet_size(), size(640, 480));
    assert_eq!(model.last_sheet_size(), size(640, 480));
}

// 新しい台紙にすると、保存の失敗は消える。描き手の操作だからである。
#[test]
fn new_sheet_clears_the_save_failure() {
    let mut model = model_with_image_and_selected_text();
    written(&mut model, false);

    new_sheet(&mut model);

    assert!(!model.has_save_failed());
}

// 台紙が作られる前に新しい台紙のサイズが届くと、panicする。最初の台紙は、起動のダイアログから作るためである。
#[test]
#[should_panic(expected = "contract: NewSheetSizeChosen must not arrive before the sheet is made")]
fn new_sheet_event_panics_before_the_sheet_is_made() {
    Model::new(None).handle(Event::NewSheetSizeChosen {
        size: size(640, 480),
        background: RgbColor::WHITE,
    });
}
