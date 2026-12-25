use sss_zine_core::{Arrow, Event, Model, SelectedEvent};
use sss_zine_document::Object;

use super::drawing::{add_drawing, drawing, model_with_functions};
use super::images::model_with_sheet;
use super::saving::written;
use super::selection::model_with_images;
use super::text::add_text;
use super::undoing::{redo, undo};

fn press(model: &mut Model, arrow: Arrow) {
    let effects = model.handle(Event::ArrowPressed {
        arrow,
        with_shift: false,
    });
    assert_eq!(effects, []);
}

fn press_with_shift(model: &mut Model, arrow: Arrow) {
    let effects = model.handle(Event::ArrowPressed {
        arrow,
        with_shift: true,
    });
    assert_eq!(effects, []);
}

fn places(model: &Model) -> Vec<(f64, f64)> {
    let objects = model.sheet().unwrap().objects();
    objects
        .iter()
        .map(|object| (object.x(), object.y()))
        .collect()
}

fn selected_place(model: &Model) -> (f64, f64) {
    let object = model.selected_object().expect("an object is selected");
    (object.x(), object.y())
}

// 画像が選択されているときに矢印キーが押されると、画像は、その向きに台紙の1pxだけ動く。左、右、上、下の順に確かめる。
#[test]
fn arrow_key_moves_the_selected_image_by_one_pixel() {
    let (mut model, _) = model_with_images(1);
    let (x, y) = selected_place(&model);

    for (arrow, moved) in [
        (Arrow::Left, (x - 1., y)),
        (Arrow::Right, (x, y)),
        (Arrow::Up, (x, y - 1.)),
        (Arrow::Down, (x, y)),
    ] {
        press(&mut model, arrow);

        assert_eq!(selected_place(&model), moved, "{arrow:?}");
    }
}

// Shiftを押しながらの矢印キーでは、画像は、その向きに5px動く。
#[test]
fn arrow_key_with_shift_moves_the_selected_image_by_five_pixels() {
    let (mut model, _) = model_with_images(1);
    let (x, y) = selected_place(&model);

    for (arrow, moved) in [
        (Arrow::Right, (x + 5., y)),
        (Arrow::Down, (x + 5., y + 5.)),
        (Arrow::Left, (x, y + 5.)),
        (Arrow::Up, (x, y)),
    ] {
        press_with_shift(&mut model, arrow);

        assert_eq!(selected_place(&model), moved, "{arrow:?}");
    }
}

// 画像は、矢印キーで台紙の外へも動く。左上が負の座標でもよい。
#[test]
fn arrow_key_moves_the_image_outside_the_sheet() {
    let (mut model, _) = model_with_images(1);
    let (x, y) = selected_place(&model);
    let presses = (x / 5.).ceil() as usize + 1;

    for _ in 0..presses {
        press_with_shift(&mut model, Arrow::Left);
    }

    assert_eq!(selected_place(&model), (x - 5. * presses as f64, y));
    assert!(selected_place(&model).0 < 0.);
}

// 動くのは、選択されているオブジェクトだけである。ほかのオブジェクトの位置も、選択も変わらない。動かすと、保存していない変更になる。
#[test]
fn arrow_key_moves_only_the_selected_object_and_leaves_an_unsaved_change() {
    let (mut model, ids) = model_with_images(3);
    model.handle(Event::ObjectClicked(ids[0]));
    written(&mut model, true);
    let before = places(&model);

    press(&mut model, Arrow::Right);

    let moved = (before[0].0 + 1., before[0].1);
    assert_eq!(places(&model), [moved, before[1], before[2]]);
    assert_eq!(model.selected_object().map(Object::id), Some(ids[0]));
    assert!(model.has_unsaved_changes());
}

// 描画オブジェクトも、矢印キーで動く。
#[test]
fn arrow_key_moves_the_selected_drawing() {
    let mut model = model_with_functions();
    add_drawing(&mut model, drawing(20., 10.));
    let (x, y) = selected_place(&model);

    press(&mut model, Arrow::Down);

    assert_eq!(selected_place(&model), (x, y + 1.));
}

// キャレットの出ていないテキストは、矢印キーで動く。オブジェクトパネルの項目をクリックして、キャレットを隠して確かめる。
#[test]
fn arrow_key_moves_the_selected_text_without_the_caret() {
    let mut model = model_with_sheet();
    let text = add_text(&mut model);
    model.handle(Event::ObjectClicked(text));
    assert!(!model.shows_text_caret());
    let (x, y) = selected_place(&model);

    press(&mut model, Arrow::Up);

    assert_eq!(selected_place(&model), (x, y - 1.));
}

// キャレットの出ているテキストは、矢印キーで動かない。保存していない変更にも、取り消しの段にもならない。取り消すと、矢印キーを押さなかったときと同じ台紙に戻る。
#[test]
fn arrow_key_leaves_the_text_with_the_caret() {
    let mut model = model_with_sheet();
    add_text(&mut model);
    assert!(model.shows_text_caret());
    written(&mut model, true);
    let place = selected_place(&model);

    press(&mut model, Arrow::Left);
    press_with_shift(&mut model, Arrow::Down);

    assert_eq!(selected_place(&model), place);
    assert!(!model.has_unsaved_changes());
    let mut untouched = model_with_sheet();
    add_text(&mut untouched);
    undo(&mut model);
    undo(&mut untouched);
    assert_eq!(model.sheet(), untouched.sheet());
}

// 何も選択されていないときの矢印キーは、何もしない。保存の失敗の表示も消えない。台紙が作られる前でも、何も起きない。
#[test]
fn arrow_key_without_a_selection_does_nothing() {
    let (mut model, ids) = model_with_images(1);
    model.handle(Event::ObjectClicked(ids[0]));
    model.handle(Event::DeletePressed);
    written(&mut model, false);
    let mut empty = Model::new(None);

    press(&mut model, Arrow::Left);
    press(&mut empty, Arrow::Left);

    assert!(model.has_save_failed());
    assert!(empty.sheet().is_none());
}

// 続けて押された矢印キーは、向きやShiftが違っても、全体で取り消しの1回になる。取り消すと最初に押す前の場所に、やり直すと最後の場所に戻る。
#[test]
fn arrow_keys_in_a_row_are_one_undo_step() {
    let (mut model, _) = model_with_images(1);
    let before = selected_place(&model);

    press(&mut model, Arrow::Right);
    press(&mut model, Arrow::Right);
    press_with_shift(&mut model, Arrow::Down);
    let after = selected_place(&model);
    assert_eq!(after, (before.0 + 2., before.1 + 5.));

    undo(&mut model);
    assert_eq!(selected_place(&model), before);
    redo(&mut model);
    assert_eq!(selected_place(&model), after);
}

// `StepEnded`が届くと、続きは切れる。キーを離してからもう一度押すと、2回の取り消しになる。
#[test]
fn step_ended_cuts_a_run_of_arrow_keys() {
    let (mut model, _) = model_with_images(1);
    let before = selected_place(&model);

    press(&mut model, Arrow::Right);
    model.handle(Event::StepEnded);
    press(&mut model, Arrow::Right);

    undo(&mut model);
    assert_eq!(selected_place(&model), (before.0 + 1., before.1));
    undo(&mut model);
    assert_eq!(selected_place(&model), before);
}

// 矢印キーでの移動と、ドラッグでの移動は、続けて届いても、別々の取り消しになる。
#[test]
fn arrow_key_and_drag_are_steps_of_their_own() {
    let (mut model, _) = model_with_images(1);
    let before = selected_place(&model);
    model
        .selected_mut()
        .unwrap()
        .handle(SelectedEvent::Dragged { x: 50., y: 60. });

    press(&mut model, Arrow::Right);

    undo(&mut model);
    assert_eq!(selected_place(&model), (50., 60.));
    undo(&mut model);
    assert_eq!(selected_place(&model), before);
}

// 目のボタンで非表示にしたオブジェクトも、選択されていれば、矢印キーで動く。
#[test]
fn arrow_key_moves_a_hidden_object() {
    let (mut model, ids) = model_with_images(1);
    model.handle(Event::VisibilityChanged {
        id: ids[0],
        visible: false,
    });
    let (x, y) = selected_place(&model);

    press(&mut model, Arrow::Right);

    assert_eq!(selected_place(&model), (x + 1., y));
}

// 矢印キーが離されると、矢印キーでの移動の続きは切れる。離してからもう一度押すと、2回の取り消しになる。
#[test]
fn released_arrow_key_cuts_a_run_of_arrow_keys() {
    let (mut model, _) = model_with_images(1);
    let before = selected_place(&model);

    press(&mut model, Arrow::Right);
    assert_eq!(model.handle(Event::ArrowReleased), []);
    press(&mut model, Arrow::Right);

    undo(&mut model);
    assert_eq!(selected_place(&model), (before.0 + 1., before.1));
    undo(&mut model);
    assert_eq!(selected_place(&model), before);
}

// 矢印キーが離されても、ほかの種類の続きは切れない。ドラッグの途中で矢印キーが離されても、ドラッグの全体が取り消しの1回である。台紙が作られる前でも、何も起きない。
#[test]
fn released_arrow_key_does_not_cut_a_run_of_another_kind() {
    let (mut model, _) = model_with_images(1);
    let before = selected_place(&model);
    let drag = |model: &mut Model, x: f32| {
        model
            .selected_mut()
            .unwrap()
            .handle(SelectedEvent::Dragged { x, y: 60. });
    };

    drag(&mut model, 50.);
    model.handle(Event::ArrowReleased);
    drag(&mut model, 70.);
    undo(&mut model);

    assert_eq!(selected_place(&model), before);
    assert_eq!(Model::new(None).handle(Event::ArrowReleased), []);
}
