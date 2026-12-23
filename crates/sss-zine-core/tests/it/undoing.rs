use std::path::PathBuf;

use sss_zine_core::{Effect, Event, Model, SelectedEvent, Selection, TextSelectedEvent, Zoom};
use sss_zine_document::{BlendMode, RgbColor, Sheet, SheetSize};

use super::images::model_with_sheet;
use super::saving::{model_with_selected_empty_text, saved, written};
use super::selection::model_with_images;
use super::text::add_text;

pub(super) fn undo(model: &mut Model) -> Vec<Effect> {
    model.handle(Event::UndoPressed { random: 7 })
}

pub(super) fn redo(model: &mut Model) -> Vec<Effect> {
    model.handle(Event::RedoPressed { random: 7 })
}

pub(super) fn state(model: &Model) -> (Sheet, Selection, bool) {
    (
        model.sheet().unwrap().clone(),
        model.selection(),
        model.shows_text_caret(),
    )
}

pub(super) fn count_undos(model: &mut Model) -> usize {
    let mut count = 0;
    while model.can_undo() {
        undo(model);
        count += 1;
    }
    count
}

fn flip(model: &mut Model) {
    model
        .selected_mut()
        .unwrap()
        .handle(SelectedEvent::FlipHorizontallyPressed);
}

fn bold(model: &mut Model, bold: bool) {
    model
        .selected_text_mut()
        .unwrap()
        .handle(TextSelectedEvent::BoldChanged(bold));
}

// 取り消すと、書き込むイベントの前の台紙と選択に戻る。やり直すと、書き込んだ後に戻る。ドロップして選択された画像を消し、取り消すと、画像は台紙に戻り、また選択される。
#[test]
fn undo_returns_to_the_state_before_the_write_and_redo_to_the_state_after_it() {
    let (mut model, ids) = model_with_images(2);
    let before = state(&model);
    model.handle(Event::DeletePressed);
    let after = state(&model);

    assert_eq!(undo(&mut model), []);
    assert_eq!(state(&model), before);
    assert_eq!(model.selection(), Selection::ImageSelected(ids[1]));

    assert_eq!(redo(&mut model), []);
    assert_eq!(state(&model), after);
}

// 取り消しとやり直しは、キャレットが出ているかも戻す。オブジェクトパネルで選んだテキストオブジェクトを消して取り消すと、キャレットは出ないままである。
#[test]
fn undo_and_redo_restore_whether_the_caret_is_hidden() {
    let mut model = model_with_sheet();
    let id = add_text(&mut model);
    model.handle(Event::ObjectClicked(id));
    bold(&mut model, true);
    model
        .selected_text_mut()
        .unwrap()
        .handle(TextSelectedEvent::Pressed);

    undo(&mut model);
    assert!(!model.shows_text_caret());

    redo(&mut model);
    assert!(model.shows_text_caret());
}

// 履歴が空のときの取り消しとやり直しは、何もしない。台紙を作る前も、同じである。保存の失敗も消えない。
#[test]
fn undo_and_redo_with_empty_histories_do_nothing() {
    let mut empty = Model::new(None);
    assert_eq!(undo(&mut empty), []);
    assert_eq!(redo(&mut empty), []);
    assert!(empty.sheet().is_none());

    let mut model = model_with_sheet();
    written(&mut model, false);
    let before = state(&model);

    assert!(!model.can_undo() && !model.can_redo());
    assert_eq!(undo(&mut model), []);
    assert_eq!(redo(&mut model), []);
    assert_eq!(state(&model), before);
    assert!(model.has_save_failed());
}

// 取り消しは描き手の操作なので、保存の失敗が消える。
#[test]
fn undo_clears_the_save_failure() {
    let (mut model, _) = model_with_images(1);
    written(&mut model, false);

    undo(&mut model);

    assert!(!model.has_save_failed());
}

// 取り消せるか、やり直せるかは、それぞれの履歴に段があるかで決まる。
#[test]
fn can_undo_and_can_redo_tell_whether_a_step_is_left() {
    let (mut model, _) = model_with_images(1);
    assert!(model.can_undo() && !model.can_redo());

    undo(&mut model);
    assert!(!model.can_undo() && model.can_redo());

    redo(&mut model);
    assert!(model.can_undo() && !model.can_redo());
}

// 1回の種類のイベントは、同じものが続いても、1つずつ取り消しの1回になる。2回の反転は、2回で戻る。
#[test]
fn every_one_shot_event_is_a_step_of_its_own() {
    let (mut model, _) = model_with_images(1);
    let before = state(&model);
    flip(&mut model);
    let flipped = state(&model);
    flip(&mut model);

    undo(&mut model);
    assert_eq!(state(&model), flipped);
    undo(&mut model);
    assert_eq!(state(&model), before);
}

// 台紙を変えない書き込むイベントは、段を積まず、やり直しの履歴も残す。今と同じ合成方法を選んだときである。
#[test]
fn a_write_that_changes_nothing_adds_no_step_and_keeps_the_redo_history() {
    let (mut model, _) = model_with_images(1);
    flip(&mut model);
    undo(&mut model);
    let steps = count_undos(&mut model.clone());

    model
        .selected_mut()
        .unwrap()
        .handle(SelectedEvent::BlendChanged(BlendMode::Normal));

    assert!(model.can_redo());
    assert_eq!(count_undos(&mut model), steps);
}

// 取り消したあとに台紙を変えると、やり直しの履歴は空になる。
#[test]
fn a_write_that_changes_the_sheet_clears_the_redo_history() {
    let (mut model, _) = model_with_images(1);
    flip(&mut model);
    undo(&mut model);
    assert!(model.can_redo());

    model.handle(Event::AddTextPressed);

    assert!(!model.can_redo());
}

// 新しい台紙にすると、2つの履歴は空になる。
#[test]
fn a_new_sheet_empties_both_histories() {
    let (mut model, _) = model_with_images(2);
    undo(&mut model);
    assert!(model.can_undo() && model.can_redo());

    model.handle(Event::NewSheetSizeChosen(SheetSize::new(300, 200).unwrap()));

    assert!(!model.can_undo() && !model.can_redo());
}

// 保存したファイルを開くと、2つの履歴は空になる。開けなかったときは、履歴は残る。
#[test]
fn an_opened_file_empties_both_histories() {
    let (mut model, _) = model_with_images(2);
    let bytes = saved(&mut model);
    undo(&mut model);

    model.handle(Event::SaveFileRead {
        path: PathBuf::from("broken.zine"),
        bytes: None,
    });
    assert!(model.can_undo() && model.can_redo());

    model.handle(Event::SaveFileRead {
        path: PathBuf::from("sample.zine"),
        bytes: Some(bytes),
    });
    assert!(!model.can_undo() && !model.can_redo());
}

// 保存しても、履歴は残る。保存したときの台紙に戻ると、保存していない変更はなくなる。
#[test]
fn a_save_keeps_the_histories_and_undoing_back_to_the_saved_sheet_leaves_no_change() {
    let (mut model, _) = model_with_images(2);
    undo(&mut model);
    written(&mut model, true);
    assert!(model.can_undo() && model.can_redo());

    redo(&mut model);
    assert!(model.has_unsaved_changes());
    undo(&mut model);
    assert!(!model.has_unsaved_changes());
    undo(&mut model);
    assert!(model.has_unsaved_changes());
}

// 取り消せるのは、新しいほうから100段までである。101回反転すると、1回目の反転の後まで戻る。
#[test]
fn only_the_newest_100_steps_are_kept() {
    let (mut model, _) = model_with_images(1);
    flip(&mut model);
    let oldest = state(&model);
    for _ in 0..100 {
        flip(&mut model);
    }

    assert_eq!(count_undos(&mut model), 100);
    assert_eq!(state(&model), oldest);
    let mut redos = 0;
    while model.can_redo() {
        redo(&mut model);
        redos += 1;
    }
    assert_eq!(redos, 100);
}

// 取り消しは、最後に使った色、書式、台紙のサイズ、色の履歴、アプリの設定、表示の倍率と位置を変えない。
#[test]
fn undo_keeps_what_is_outside_the_sheet() {
    let mut model = model_with_sheet();
    model.handle(Event::ViewResized {
        width: 500.,
        height: 400.,
    });
    add_text(&mut model);
    bold(&mut model, true);
    model.handle(Event::BackgroundColorChosen(RgbColor::BLACK));
    model.handle(Event::SheetSizeChanged(SheetSize::new(900, 700).unwrap()));
    model.handle(Event::ColorUsed(RgbColor::BLACK));
    model.handle(Event::KeepsRatioChosen(false));
    model.handle(Event::Zoomed {
        zoom: Zoom::Actual,
        anchor: None,
    });
    model.handle(Event::Scrolled { dx: 30., dy: 20. });
    let scale = model.scale();

    while model.can_undo() {
        undo(&mut model);
    }

    assert_eq!(model.sheet().unwrap().background(), RgbColor::WHITE);
    assert_eq!(model.last_background(), RgbColor::BLACK);
    assert_eq!(model.last_sheet_size(), SheetSize::new(900, 700).unwrap());
    assert_eq!(model.color_history(), [RgbColor::BLACK]);
    assert!(!model.keeps_ratio());
    assert_eq!(model.scale(), scale);
    model.handle(Event::AddTextPressed);
    assert!(
        model
            .selected_object()
            .unwrap()
            .as_text()
            .unwrap()
            .is_bold()
    );
}

// 取り消しは、表示の位置を変えない。
#[test]
fn undo_keeps_the_place_of_the_view() {
    let (mut model, _) = model_with_images(1);
    model.handle(Event::ViewResized {
        width: 500.,
        height: 400.,
    });
    model.handle(Event::Zoomed {
        zoom: Zoom::Actual,
        anchor: None,
    });
    model.handle(Event::Scrolled { dx: 30., dy: 20. });
    let position = model.sheet_position();

    undo(&mut model);

    assert_eq!(model.sheet_position(), position);
}

// 取り消したあとに足したオブジェクトは、取り消しで消えたオブジェクトと違うIDを持つ。
#[test]
fn an_object_added_after_an_undo_has_a_new_id() {
    let mut model = model_with_selected_empty_text();
    let undone = model.selected_object().unwrap().id();
    undo(&mut model);

    model.handle(Event::AddTextPressed);

    assert_ne!(model.selected_object().unwrap().id(), undone);
}
