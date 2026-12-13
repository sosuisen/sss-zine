use sss_zine_core::{
    BackgroundColor, Effect, Event, FileEffect, Model, Object, SheetSize, TextSelectedEvent,
};

use super::images::model_with_sheet;
use super::saving::{model_with_image_and_selected_text, model_with_image_text_image, written};

fn size(width: u32, height: u32) -> SheetSize {
    SheetSize::new(width, height).unwrap()
}

fn change(model: &mut Model, size: SheetSize) -> Vec<Effect> {
    model.handle(Event::SheetSizeChanged(size))
}

fn written_settings(effects: &[Effect]) -> String {
    let [Effect::File(FileEffect::WriteSettings(content))] = effects else {
        panic!("{effects:?}");
    };
    content.clone()
}

fn objects(model: &Model) -> Vec<Object> {
    model.sheet().unwrap().objects().to_vec()
}

// 台紙のサイズを変えると、台紙はそのサイズになる。オブジェクトの位置と大きさと重ね順は変わらない。
#[test]
fn changed_size_becomes_the_size_of_the_sheet_and_keeps_the_objects() {
    let mut model = model_with_image_text_image();
    let before = objects(&model);

    change(&mut model, size(300, 200));

    assert_eq!(model.sheet().unwrap().size(), size(300, 200));
    assert_eq!(objects(&model), before);
}

// 狭めた台紙からはみ出したオブジェクトも、台紙に残る。
#[test]
fn objects_outside_the_smaller_sheet_are_kept() {
    let mut model = model_with_image_text_image();

    change(&mut model, size(1, 1));

    assert_eq!(objects(&model).len(), 3);
}

// 台紙のサイズを変えても、背景色は変わらない。
#[test]
fn changed_size_keeps_the_background() {
    let mut model = model_with_sheet();
    let navy = BackgroundColor::new(0, 0, 128);
    model.handle(Event::BackgroundColorChosen(navy));

    change(&mut model, size(300, 200));

    assert_eq!(model.sheet().unwrap().background(), navy);
}

// 台紙のサイズを変えると、モデルは、そのサイズを前回のサイズとして設定のファイルに書くエフェクトを返す。次の起動では、そのサイズが前回のサイズである。
#[test]
fn changed_size_is_the_last_size_of_the_next_launch() {
    let mut model = model_with_sheet();

    let effects = change(&mut model, size(300, 200));

    assert_eq!(model.last_sheet_size(), size(300, 200));
    let next = Model::new(Some(&written_settings(&effects)));
    assert_eq!(next.last_sheet_size(), size(300, 200));
}

// 台紙のサイズを変えても、選択と変換中の文字は残る。
#[test]
fn changed_size_keeps_the_selection_and_the_composition() {
    let mut model = model_with_image_and_selected_text();
    model
        .selected_text_mut()
        .unwrap()
        .handle(TextSelectedEvent::CompositionChanged("にほん".to_owned()));
    let selection = model.selection();

    change(&mut model, size(300, 200));

    assert_eq!(model.selection(), selection);
    assert_eq!(model.composition(), "にほん");
}

// 今と同じサイズに変えると、台紙は変わらず、保存の失敗も消えない。前回のサイズは書く。
#[test]
fn changing_to_the_current_size_keeps_the_save_failure() {
    let mut model = model_with_sheet();
    written(&mut model, false);

    let effects = change(&mut model, size(1000, 800));

    written_settings(&effects);
    assert!(model.has_save_failed());
    change(&mut model, size(300, 200));
    assert!(!model.has_save_failed());
}

// 台紙が作られる前に台紙のサイズを変えるイベントが届くと、panicする。
#[test]
#[should_panic(expected = "contract")]
fn sheet_size_changed_panics_before_the_sheet_is_made() {
    let mut model = Model::new(None);

    change(&mut model, size(300, 200));
}
