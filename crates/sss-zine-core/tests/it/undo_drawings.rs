use drawing_function_api::Value;
use sss_zine_core::{
    DrawFailure, DrawingPanel, DrawingSelectedEvent, Effect, Event, FileEffect, Model,
    ResizeHandle, SelectedEvent, Selection,
};
use sss_zine_document::DrawingObject;

use super::drawing::{
    STAR, add_drawing, change_value, choose_star, click_drawing, drawing, drawings_of,
    model_with_functions, star_usage,
};
use super::undoing::{count_undos, redo, state, undo};

fn model_with_a_drawing() -> (Model, DrawingObject) {
    let mut model = model_with_functions();
    let added = add_drawing(&mut model, drawing(200., 100.));
    (model, added)
}

fn call_usage() -> Effect {
    Effect::File(FileEffect::CallUsage {
        plugin: STAR.to_owned(),
        plugin_version: Some(2),
    })
}

fn points(model: &mut Model, points: i32) {
    change_value(model, "points", Value::Integer(points));
}

fn seed(model: &mut Model, seed: u32) {
    change_value(model, "seed", Value::Seed(seed));
}

fn drawn(model: &mut Model, width: f64) {
    model.handle(Event::DrawReturned(Ok(drawing(width, 100.))));
}

fn usage_returned(model: &mut Model) {
    model.handle(Event::UsageReturned(Ok(star_usage())));
}

fn to_drawing(model: &mut Model, event: DrawingSelectedEvent) -> Vec<Effect> {
    model.selected_drawing_mut().unwrap().handle(event)
}

fn resize_freely(model: &mut Model, x: f32) {
    to_drawing(
        model,
        DrawingSelectedEvent::ResizedFreely {
            handle: ResizeHandle::Right,
            x,
            y: 400.,
            fixed: (400., 400.),
        },
    );
}

fn resize_keeping_ratio(model: &mut Model, x: f32) {
    to_drawing(
        model,
        DrawingSelectedEvent::Resized {
            handle: ResizeHandle::Right,
            x,
            y: 400.,
            ratio: (200., 100.),
            fixed: (400., 400.),
        },
    );
}

fn end_resize(model: &mut Model) {
    let effects = to_drawing(
        model,
        DrawingSelectedEvent::ResizeEnded { from: (200., 100.) },
    );
    assert_eq!(effects.len(), 1);
}

fn flip(model: &mut Model) {
    model
        .selected_mut()
        .unwrap()
        .handle(SelectedEvent::FlipHorizontallyPressed);
}

// 戻した選択が描画オブジェクトなら、取り消しもやり直しも、台紙の上で選んだときと同じく、そのプラグインバージョンの`usage`を呼ぶエフェクトを返す。`usage`が返ると、パネルは戻した引数の値を示す。
#[test]
fn undo_and_redo_that_select_a_drawing_make_its_panel_again() {
    let (mut model, _) = model_with_a_drawing();
    points(&mut model, 8);
    drawn(&mut model, 200.);

    for (go, value) in [(undo as fn(&mut Model) -> Vec<Effect>, 5), (redo, 8)] {
        assert_eq!(go(&mut model), [call_usage()]);
        assert_eq!(model.drawing_panel(), None);

        usage_returned(&mut model);
        let Some(DrawingPanel::Fields(fields)) = model.drawing_panel() else {
            panic!("the panel shows the inputs");
        };
        assert_eq!(fields.values, [Value::Integer(value), Value::Seed(7)]);
    }
}

// 戻した描画オブジェクトのプラグインが一覧にないときは、パネルは「ファイルがない」になり、エフェクトは返らない。
#[test]
fn undo_that_selects_a_drawing_of_a_missing_plugin_calls_nothing() {
    let (mut model, _) = model_with_a_drawing();
    flip(&mut model);
    model.handle(Event::DrawingFunctionsRead(Vec::new()));

    assert_eq!(undo(&mut model), []);

    assert_eq!(model.drawing_panel(), Some(&DrawingPanel::Missing));
}

// 描画オブジェクトの追加は、取り消しの1回である。取り消すと、台紙から消えて、選択もなくなる。
#[test]
fn adding_a_drawing_is_one_step() {
    let (mut model, added) = model_with_a_drawing();
    let after = state(&model);

    assert_eq!(undo(&mut model), []);
    assert_eq!(drawings_of(&model), []);
    assert_eq!(model.selection(), Selection::NoSelection);
    assert!(!model.can_undo());

    redo(&mut model);
    assert_eq!(state(&model), after);
    assert_eq!(model.selection(), Selection::DrawingSelected(added.id()));
}

// 描画関数のオプションを続けて変えると、`draw`の結果も含めて、全体が取り消しの1回になる。
#[test]
fn a_run_of_values_and_their_drawings_is_one_step() {
    let (mut model, _) = model_with_a_drawing();
    let before = state(&model);
    for (value, width) in [(6, 210.), (7, 220.)] {
        points(&mut model, value);
        drawn(&mut model, width);
    }
    let after = state(&model);

    undo(&mut model);
    assert_eq!(state(&model), before);
    usage_returned(&mut model);
    redo(&mut model);
    assert_eq!(state(&model), after);
}

// `seed`の乱数のボタンを押すたびに`StepEnded`が届くと、1回押すごとに、取り消しの1回になる。
#[test]
fn seeds_with_step_ended_after_each_are_steps_of_their_own() {
    let (mut model, _) = model_with_a_drawing();
    let before = state(&model);
    seed(&mut model, 8);
    drawn(&mut model, 210.);
    model.handle(Event::StepEnded);
    let first = state(&model);
    seed(&mut model, 9);
    drawn(&mut model, 220.);
    model.handle(Event::StepEnded);

    undo(&mut model);
    assert_eq!(state(&model), first);
    usage_returned(&mut model);
    undo(&mut model);
    assert_eq!(state(&model), before);
}

// 契約の外の順への備えである。値を変えて元に戻し、`StepEnded`のあとに元の絵が届いて、台紙が段と同じになると、その段は捨てられる。何も戻さない取り消しは残らない。
#[test]
fn a_drawing_that_returns_after_step_ended_leaves_no_step_that_changes_nothing() {
    let (mut model, _) = model_with_a_drawing();
    let before = state(&model);
    let steps = count_undos(&mut model.clone());
    points(&mut model, 6);
    drawn(&mut model, 210.);
    points(&mut model, 5);
    model.handle(Event::StepEnded);
    drawn(&mut model, 200.);

    assert_eq!(state(&model), before);
    assert_eq!(count_undos(&mut model), steps);
}

// 欄の違うオプションも、同じ種類である。2つの欄を続けて変えると、全体が取り消しの1回になる。
#[test]
fn a_run_of_two_fields_is_one_step() {
    let (mut model, _) = model_with_a_drawing();
    let before = state(&model);
    points(&mut model, 6);
    drawn(&mut model, 210.);
    seed(&mut model, 8);
    drawn(&mut model, 220.);

    undo(&mut model);

    assert_eq!(state(&model), before);
}

// `draw`が失敗すると、台紙は変わらないので、段は積まれない。
#[test]
fn a_value_whose_drawing_fails_adds_no_step() {
    let (mut model, _) = model_with_a_drawing();
    points(&mut model, 6);
    model.handle(Event::DrawReturned(Err(DrawFailure::Failed)));

    assert_eq!(count_undos(&mut model), 1);
}

// 描画オブジェクトのリサイズは、終えたあとの描き直しも含めて、取り消しの1回である。`StepEnded`が、描き直しのあとに届いても、リサイズを終えるイベントの前に届いても、同じである。
#[test]
fn a_resize_and_its_new_drawing_are_one_step() {
    let orders: [fn(&mut Model); 2] = [
        |model| {
            end_resize(model);
            drawn(model, 300.);
            model.handle(Event::StepEnded);
        },
        |model| {
            model.handle(Event::StepEnded);
            end_resize(model);
            drawn(model, 300.);
        },
    ];
    for end in orders {
        let (mut model, _) = model_with_a_drawing();
        let before = state(&model);
        resize_freely(&mut model, 650.);
        resize_keeping_ratio(&mut model, 700.);
        resize_freely(&mut model, 720.);
        end(&mut model);

        undo(&mut model);

        assert_eq!(state(&model), before);
    }
}

// 幅と高さの欄での変更も、そのあとの描き直しを含めて、取り消しの1回である。
#[test]
fn a_typed_size_and_its_new_drawing_are_one_step() {
    let (mut model, _) = model_with_a_drawing();
    let before = state(&model);
    model
        .selected_mut()
        .unwrap()
        .handle(SelectedEvent::SizeChanged {
            width: 300.,
            height: 100.,
        });
    end_resize(&mut model);
    drawn(&mut model, 300.);

    undo(&mut model);

    assert_eq!(state(&model), before);
}

// 契約の外の順への備えである。`draw`の結果を待つ間に取り消すと、待つのをやめる。あとから届いた結果は捨てられ、台紙もやり直しの履歴も変えない。そのあとの`usage`と`draw`の結果は、ふつうに扱われる。
#[test]
fn undo_drops_the_awaited_drawing_and_ignores_it_when_it_returns() {
    let (mut model, _) = model_with_a_drawing();
    flip(&mut model);
    points(&mut model, 6);
    undo(&mut model);
    let undone = state(&model);

    drawn(&mut model, 210.);
    assert_eq!(state(&model), undone);
    assert!(model.can_redo());

    usage_returned(&mut model);
    points(&mut model, 9);
    drawn(&mut model, 220.);
    assert_eq!(
        drawings_of(&model)[0].arguments()[0].value,
        Value::Integer(9)
    );
}

// 契約の外の順への備えである。やり直しも、待っている`draw`の結果を捨てる。
#[test]
fn redo_drops_the_awaited_drawing_and_ignores_it_when_it_returns() {
    let (mut model, _) = model_with_a_drawing();
    flip(&mut model);
    let flipped = state(&model);
    undo(&mut model);
    usage_returned(&mut model);
    points(&mut model, 6);
    assert!(model.can_redo());

    redo(&mut model);
    drawn(&mut model, 210.);

    assert_eq!(state(&model), flipped);
}

// 契約の外の順への備えである。`usage`の結果を待つ間に取り消すと、その結果は捨てられ、取り消しが頼んだ`usage`の結果で、パネルができる。
#[test]
fn undo_drops_the_awaited_usage_and_ignores_it_when_it_returns() {
    let (mut model, added) = model_with_a_drawing();
    model.handle(Event::AddTextPressed);
    click_drawing(&mut model, added.id(), 9);

    assert_eq!(undo(&mut model), [call_usage()]);
    usage_returned(&mut model);
    assert_eq!(model.drawing_panel(), None);

    usage_returned(&mut model);
    assert!(matches!(
        model.drawing_panel(),
        Some(DrawingPanel::Fields(_))
    ));
}

// 契約の外の順への備えである。描画オブジェクトの追加の途中で取り消すと、追加はやめになる。`usage`を待つ間も、1回目の`draw`を待つ間も、2回目の`draw`を待つ間も、同じである。
#[test]
fn undo_drops_the_drawing_that_is_being_added() {
    for answers in 0..=2 {
        let mut model = model_with_functions();
        model.handle(Event::AddTextPressed);
        choose_star(&mut model);
        if answers >= 1 {
            usage_returned(&mut model);
        }
        if answers == 2 {
            drawn(&mut model, 200.);
        }

        undo(&mut model);
        let late = if answers == 0 {
            Event::UsageReturned(Ok(star_usage()))
        } else {
            Event::DrawReturned(Ok(drawing(200., 100.)))
        };

        assert_eq!(model.handle(late), [], "{answers}");
        assert_eq!(drawings_of(&model), [], "{answers}");
        assert!(model.can_redo(), "{answers}");
    }
}

// 契約の外の順への備えである。履歴が空のときの取り消しは、待っている結果を捨てない。追加は続き、描画オブジェクトが台紙に入る。
#[test]
fn undo_with_an_empty_history_keeps_waiting_for_the_drawing() {
    let mut model = model_with_functions();
    choose_star(&mut model);

    undo(&mut model);
    usage_returned(&mut model);
    drawn(&mut model, 200.);
    drawn(&mut model, 200.);

    assert_eq!(drawings_of(&model).len(), 1);
}
