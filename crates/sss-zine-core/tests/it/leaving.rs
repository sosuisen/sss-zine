use std::path::{Path, PathBuf};

use sss_zine_core::{Effect, Event, Leave, Model, ScreenEffect};
use sss_zine_document::SheetSize;

use super::creating::replace_sheet;
use super::images::model_with_sheet;
use super::overwriting::saved_model;
use super::saving::{model_with_image_and_selected_text, save_to, saved};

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

fn written_path(effects: &[Effect]) -> PathBuf {
    match effects {
        [Effect::Screen(ScreenEffect::DrawThumbnail { path, .. })] => path.clone(),
        _ => panic!("missing the effect that draws the thumbnail: {effects:?}"),
    }
}

fn file_written(model: &mut Model, path: &Path, succeeded: bool) -> Vec<Effect> {
    model.handle(Event::SaveFileWritten {
        path: path.to_owned(),
        succeeded,
    })
}

fn asking_for_the_destination(leave: Leave) -> Model {
    let mut model = model_with_sheet();
    model.handle(Event::LeaveRequested(leave));
    let effects = model.handle(Event::LeaveSavePressed);
    assert_eq!(
        effects,
        [Effect::Screen(ScreenEffect::AskSavePath {
            default_name: None
        })]
    );
    model
}

// 「保存」が押されると、開いているファイルがあれば、確かめるのをやめ、そのファイルを書くエフェクトを返す。書けたら、元の操作に進み、保存していない変更はなくなる。
#[test]
fn saving_writes_the_open_file_and_then_goes_ahead() {
    for leave in LEAVES {
        let mut model = asking(leave);

        let effects = model.handle(Event::LeaveSavePressed);

        let path = written_path(&effects);
        assert_eq!(path, PathBuf::from("sample.zine"), "{leave:?}");
        assert_eq!(model.confirming_leave(), None, "{leave:?}");
        assert!(model.has_unsaved_changes());
        assert_eq!(
            file_written(&mut model, &path, true),
            effect_of(leave),
            "{leave:?}"
        );
        assert!(!model.has_unsaved_changes());
    }
}

// 書けなかったときは、元の操作に進まず、台紙は今のまま残る。保存の失敗を持ち、次の操作は、また確かめる。
#[test]
fn failed_save_drops_the_action_and_keeps_the_sheet() {
    for leave in LEAVES {
        let mut model = asking(leave);
        let sheet = model.sheet().cloned();
        let path = written_path(&model.handle(Event::LeaveSavePressed));

        let effects = file_written(&mut model, &path, false);

        assert_eq!(effects, [], "{leave:?}");
        assert!(model.has_save_failed());
        assert_eq!(model.confirming_leave(), None);
        assert_eq!(model.sheet().cloned(), sheet);
        assert!(model.has_unsaved_changes());
        model.handle(Event::LeaveRequested(leave));
        assert_eq!(model.confirming_leave(), Some(leave));
    }
}

// 開いているファイルがないときは、「保存」で、保存先を尋ねるエフェクトを返す。保存先が選ばれ、書けたら、元の操作に進む。
#[test]
fn saving_a_new_sheet_asks_the_destination_and_then_goes_ahead() {
    for leave in LEAVES {
        let mut model = asking_for_the_destination(leave);
        assert_eq!(model.confirming_leave(), None, "{leave:?}");

        let (path, _) = save_to(&mut model, "chosen.zine");

        assert_eq!(
            file_written(&mut model, &path, true),
            effect_of(leave),
            "{leave:?}"
        );
        assert_eq!(model.file_path(), Some(Path::new("chosen.zine")));
    }
}

// 保存先を尋ねるダイアログを取り消すと、元の操作に進まず、台紙は今のまま残る。次の操作は、また確かめる。
#[test]
fn cancelling_the_destination_drops_the_action() {
    for leave in LEAVES {
        let mut model = asking_for_the_destination(leave);
        let sheet = model.sheet().cloned();

        let effects = model.handle(Event::SaveCancelled);

        assert_eq!(effects, [], "{leave:?}");
        assert_eq!(model.sheet().cloned(), sheet);
        assert!(model.has_unsaved_changes());
        model.handle(Event::LeaveRequested(leave));
        assert_eq!(model.confirming_leave(), Some(leave));
    }
}

// 保存先の書き込みに失敗したときも、元の操作に進まない。
#[test]
fn failed_save_to_the_chosen_destination_drops_the_action() {
    for leave in LEAVES {
        let mut model = asking_for_the_destination(leave);
        let (path, _) = save_to(&mut model, "chosen.zine");

        let effects = file_written(&mut model, &path, false);

        assert_eq!(effects, [], "{leave:?}");
        assert!(model.has_save_failed());
        assert!(model.has_unsaved_changes());
    }
}

// 「保存」を2回続けて押しても、ファイルを書くのは1回で、元の操作も1回だけ進む。
#[test]
fn saving_twice_writes_once_and_goes_ahead_once() {
    for leave in LEAVES {
        let mut model = asking(leave);
        let path = written_path(&model.handle(Event::LeaveSavePressed));

        let second = model.handle(Event::LeaveSavePressed);

        assert_eq!(second, [], "{leave:?}");
        assert_eq!(
            file_written(&mut model, &path, true),
            effect_of(leave),
            "{leave:?}"
        );
        assert_eq!(model.handle(Event::LeaveSavePressed), [], "{leave:?}");
    }
}

// 保存先を尋ねている間に「保存」が届いても、ダイアログを重ねて出さない。
#[test]
fn saving_while_the_destination_is_asked_does_not_ask_again() {
    let mut model = asking_for_the_destination(Leave::Open);

    let effects = model.handle(Event::LeaveSavePressed);

    assert_eq!(effects, []);
}

// 「保存」の後に「キャンセル」が同じ回に届いても、保存は続き、保存できたら元の操作に進む。
#[test]
fn cancelling_after_saving_in_one_batch_keeps_the_save() {
    for leave in LEAVES {
        let mut model = asking_for_the_destination(leave);

        let effects = model.handle(Event::LeaveCancelPressed);

        assert_eq!(effects, [], "{leave:?}");
        let (path, _) = save_to(&mut model, "chosen.zine");
        assert_eq!(
            file_written(&mut model, &path, true),
            effect_of(leave),
            "{leave:?}"
        );
    }
}

// 「キャンセル」の後に「保存」が同じ回に届いても、何もしない。ファイルは書かない。
#[test]
fn saving_after_cancelling_in_one_batch_does_nothing() {
    for leave in LEAVES {
        let mut model = asking(leave);
        model.handle(Event::LeaveCancelPressed);

        let effects = model.handle(Event::LeaveSavePressed);

        assert_eq!(effects, [], "{leave:?}");
        assert_eq!(model.confirming_leave(), None);
    }
}

// 「保存しない」の後に「保存」が届いても、何もしない。
#[test]
fn saving_after_discarding_does_nothing() {
    let mut model = asking(Leave::Open);
    model.handle(Event::LeaveDiscardPressed);

    let effects = model.handle(Event::LeaveSavePressed);

    assert_eq!(effects, []);
}

// 保存先を尋ねている間に、別の操作が押されても、何もしない。元の操作だけが進む。
#[test]
fn leaving_while_the_destination_is_asked_is_ignored() {
    for second in LEAVES {
        let mut model = asking_for_the_destination(Leave::Open);

        let effects = model.handle(Event::LeaveRequested(second));

        assert_eq!(effects, [], "{second:?}");
        assert_eq!(model.confirming_leave(), None);
        let (path, _) = save_to(&mut model, "chosen.zine");
        assert_eq!(
            file_written(&mut model, &path, true),
            effect_of(Leave::Open)
        );
    }
}

// 書き込みの結果を待っている間に、別の操作が押されても、何もしない。
#[test]
fn leaving_while_the_file_is_written_is_ignored() {
    let mut model = asking(Leave::Open);
    let path = written_path(&model.handle(Event::LeaveSavePressed));

    let effects = model.handle(Event::LeaveRequested(Leave::Quit));

    assert_eq!(effects, []);
    assert_eq!(
        file_written(&mut model, &path, true),
        effect_of(Leave::Open)
    );
}

// キャンセルした後に、前の保存の結果が届いても、元の操作には進まない。結果は、保存した台紙として持つ。
#[test]
fn save_result_after_cancelling_does_not_go_ahead() {
    for leave in LEAVES {
        let mut model = model_with_unsaved_changes();
        let path = written_path(&model.handle(Event::SavePressed));
        model.handle(Event::LeaveRequested(leave));
        model.handle(Event::LeaveCancelPressed);

        let effects = file_written(&mut model, &path, true);

        assert_eq!(effects, [], "{leave:?}");
        assert!(!model.has_unsaved_changes());
    }
}

// 確かめている間に、別の保存が済んで、保存していない変更がなくなったときは、「保存」で、ファイルを書かずに元の操作に進む。
#[test]
fn saving_without_unsaved_changes_goes_ahead_without_writing() {
    let mut model = asking(Leave::Open);
    let path = written_path(&model.handle(Event::SavePressed));
    assert_eq!(file_written(&mut model, &path, true), []);
    assert_eq!(model.confirming_leave(), Some(Leave::Open));

    let effects = model.handle(Event::LeaveSavePressed);

    assert_eq!(effects, effect_of(Leave::Open));
    assert_eq!(model.confirming_leave(), None);
}

// 保存先を尋ねている間に新しい台紙にしたときは、元の操作を捨てる。次の操作は、また確かめる。
#[test]
fn new_sheet_while_the_destination_is_asked_drops_the_action() {
    let mut model = asking_for_the_destination(Leave::Open);
    replace_sheet(&mut model, SheetSize::new(300, 200).unwrap());

    let effects = model.handle(Event::LeaveRequested(Leave::Quit));

    assert_eq!(effects, []);
    assert_eq!(model.confirming_leave(), Some(Leave::Quit));
}

// 保存先を尋ねている間にファイルを開いたときは、元の操作を捨てる。開いた台紙を変えた後の操作は、また確かめる。
#[test]
fn opening_while_the_destination_is_asked_drops_the_action() {
    let mut model = asking_for_the_destination(Leave::Quit);
    let bytes = saved(&mut model_with_image_and_selected_text());
    model.handle(Event::SaveFileRead {
        path: PathBuf::from("opened.zine"),
        bytes: Some(bytes),
    });
    model.handle(Event::AddTextPressed);

    let effects = model.handle(Event::LeaveRequested(Leave::Open));

    assert_eq!(effects, []);
    assert_eq!(model.confirming_leave(), Some(Leave::Open));
}
