use sss_zine_core::{Effect, Event, Model};
use sss_zine_document::{RgbColor, SheetSize};

use super::text_format::written_settings;

const PINK: RgbColor = RgbColor::new(255, 128, 128);

pub(super) fn create_sheet(model: &mut Model, size: SheetSize) -> Vec<Effect> {
    let background = model.last_background();
    model.handle(Event::SheetSizeChosen { size, background })
}

pub(super) fn replace_sheet(model: &mut Model, size: SheetSize) -> Vec<Effect> {
    let background = model.last_background();
    model.handle(Event::NewSheetSizeChosen { size, background })
}

// 台紙を作るイベントが、サイズと背景色を運ぶ。作った台紙は、その色である。設定のファイルを書くエフェクトは1つで、色は次の起動でも前回の背景色になる。
#[test]
fn sheet_is_made_with_the_chosen_background_that_is_kept_for_the_next_launch() {
    let size = SheetSize::new(640, 480).unwrap();
    for has_sheet in [false, true] {
        let mut model = Model::new(None);
        let event = if has_sheet {
            create_sheet(&mut model, size);
            Event::NewSheetSizeChosen {
                size,
                background: PINK,
            }
        } else {
            Event::SheetSizeChosen {
                size,
                background: PINK,
            }
        };

        let effects = model.handle(event);

        assert_eq!(model.sheet().unwrap().background(), PINK, "{has_sheet}");
        assert_eq!(effects.len(), 1, "{has_sheet}");
        let next = Model::new(Some(&written_settings(&effects)));
        assert_eq!(next.last_background(), PINK, "{has_sheet}");
    }
}

// 選んだ背景色で台紙を作っても、取り消すものはない。作った後に背景色を選ぶと、取り消せて、作ったときの色に戻る。
#[test]
fn making_a_sheet_with_a_background_is_outside_undo() {
    let mut model = Model::new(None);
    model.handle(Event::SheetSizeChosen {
        size: SheetSize::new(640, 480).unwrap(),
        background: PINK,
    });
    assert!(!model.can_undo());

    model.handle(Event::BackgroundColorChosen(RgbColor::WHITE));
    model.handle(Event::UndoPressed { random: 0 });

    assert_eq!(model.sheet().unwrap().background(), PINK);
    assert!(!model.can_undo());
}
