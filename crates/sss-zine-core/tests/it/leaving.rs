use sss_zine_core::{Effect, Event, Leave, Model, ScreenEffect};

use super::images::model_with_sheet;
use super::overwriting::saved_model;

const LEAVES: [Leave; 3] = [Leave::Open, Leave::New, Leave::Quit];

fn effect_of(leave: Leave) -> Vec<Effect> {
    let effect = match leave {
        Leave::Open => ScreenEffect::AskOpenPath,
        Leave::New => ScreenEffect::AskNewSheetSize,
        Leave::Quit => ScreenEffect::Exit,
    };
    vec![Effect::Screen(effect)]
}

fn model_with_unsaved_changes() -> Model {
    let mut model = saved_model();
    model.handle(Event::AddTextPressed);
    assert!(model.has_unsaved_changes());
    model
}

fn asking(leave: Leave) -> Model {
    let mut model = model_with_unsaved_changes();
    model.handle(Event::LeaveRequested(leave));
    model
}

// 保存していない変更がないときは、元の操作に、確かめずに進む。
#[test]
fn leaving_without_unsaved_changes_goes_ahead_at_once() {
    for leave in LEAVES {
        let mut model = saved_model();

        let effects = model.handle(Event::LeaveRequested(leave));

        assert_eq!(effects, effect_of(leave), "{leave:?}");
        assert_eq!(model.confirming_leave(), None, "{leave:?}");
    }
}

// 台紙が作られる前は、保存していない変更がないので、元の操作に、確かめずに進む。
#[test]
fn leaving_before_the_sheet_is_made_goes_ahead_at_once() {
    for leave in LEAVES {
        let mut model = Model::new(None);

        let effects = model.handle(Event::LeaveRequested(leave));

        assert_eq!(effects, effect_of(leave), "{leave:?}");
        assert_eq!(model.confirming_leave(), None, "{leave:?}");
    }
}

// 保存していない変更があるときは、元の操作を覚え、確かめる。エフェクトは返さず、台紙も変えない。
#[test]
fn leaving_with_unsaved_changes_asks_and_returns_no_effect() {
    for leave in LEAVES {
        let mut model = model_with_unsaved_changes();
        let sheet = model.sheet().cloned();

        let effects = model.handle(Event::LeaveRequested(leave));

        assert_eq!(effects, [], "{leave:?}");
        assert_eq!(model.confirming_leave(), Some(leave));
        assert_eq!(model.sheet().cloned(), sheet);
    }
}

// 新しい台紙は、保存していない変更があるので、確かめる。
#[test]
fn leaving_from_a_new_sheet_asks() {
    let mut model = model_with_sheet();

    let effects = model.handle(Event::LeaveRequested(Leave::New));

    assert_eq!(effects, []);
    assert_eq!(model.confirming_leave(), Some(Leave::New));
}

// 「保存しない」が押されると、確かめるのをやめ、元の操作に進む。台紙は変わらず、保存していない変更が残る。
#[test]
fn discarding_goes_ahead_with_the_remembered_action() {
    for leave in LEAVES {
        let mut model = asking(leave);
        let sheet = model.sheet().cloned();

        let effects = model.handle(Event::LeaveDiscardPressed);

        assert_eq!(effects, effect_of(leave), "{leave:?}");
        assert_eq!(model.confirming_leave(), None, "{leave:?}");
        assert_eq!(model.sheet().cloned(), sheet);
        assert!(model.has_unsaved_changes());
    }
}

// 「キャンセル」が押されると、確かめるのをやめ、何もしない。台紙は変わらず、保存していない変更が残る。
#[test]
fn cancelling_drops_the_remembered_action() {
    for leave in LEAVES {
        let mut model = asking(leave);
        let sheet = model.sheet().cloned();

        let effects = model.handle(Event::LeaveCancelPressed);

        assert_eq!(effects, [], "{leave:?}");
        assert_eq!(model.confirming_leave(), None, "{leave:?}");
        assert_eq!(model.sheet().cloned(), sheet);
        assert!(model.has_unsaved_changes());
    }
}

// キャンセルした後の、次の操作は、また確かめる。
#[test]
fn leaving_again_after_cancelling_asks_again() {
    let mut model = asking(Leave::Open);
    model.handle(Event::LeaveCancelPressed);

    let effects = model.handle(Event::LeaveRequested(Leave::Quit));

    assert_eq!(effects, []);
    assert_eq!(model.confirming_leave(), Some(Leave::Quit));
}

// 確かめている間に、別の操作が押されても、何もしない。確かめている操作は、変わらない。
#[test]
fn leaving_while_asking_is_ignored() {
    for first in LEAVES {
        for second in LEAVES {
            let mut model = asking(first);

            let effects = model.handle(Event::LeaveRequested(second));

            assert_eq!(effects, [], "{first:?} {second:?}");
            assert_eq!(
                model.confirming_leave(),
                Some(first),
                "{first:?} {second:?}"
            );
        }
    }
}

// 確かめていないときに、「保存」「保存しない」「キャンセル」が届いても、何もしない。台紙が作られる前でも同じである。
#[test]
fn answers_without_a_question_are_ignored() {
    let answers = [
        Event::LeaveSavePressed,
        Event::LeaveDiscardPressed,
        Event::LeaveCancelPressed,
    ];
    for answer in answers {
        for mut model in [
            Model::new(None),
            model_with_sheet(),
            model_with_unsaved_changes(),
        ] {
            let sheet = model.sheet().cloned();

            let effects = model.handle(answer.clone());

            assert_eq!(effects, [], "{answer:?}");
            assert_eq!(model.confirming_leave(), None, "{answer:?}");
            assert_eq!(model.sheet().cloned(), sheet);
        }
    }
}

// 「保存しない」を2回続けて押しても、元の操作は1回だけ進む。
#[test]
fn discarding_twice_goes_ahead_once() {
    for leave in LEAVES {
        let mut model = asking(leave);
        model.handle(Event::LeaveDiscardPressed);

        let effects = model.handle(Event::LeaveDiscardPressed);

        assert_eq!(effects, [], "{leave:?}");
    }
}

// 「保存しない」の後に「キャンセル」が届いても、何もしない。
#[test]
fn cancelling_after_discarding_is_ignored() {
    let mut model = asking(Leave::Quit);
    model.handle(Event::LeaveDiscardPressed);

    let effects = model.handle(Event::LeaveCancelPressed);

    assert_eq!(effects, []);
}

// 「キャンセル」の後に「保存しない」が届いても、元の操作には進まない。
#[test]
fn discarding_after_cancelling_is_ignored() {
    for leave in LEAVES {
        let mut model = asking(leave);
        model.handle(Event::LeaveCancelPressed);

        let effects = model.handle(Event::LeaveDiscardPressed);

        assert_eq!(effects, [], "{leave:?}");
    }
}
