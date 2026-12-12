use sss_zine_core::{Effect, Event, Model, ScreenEffect};

use super::images::{drop_at, model_with_sheet, png};

fn models_in_every_selection_state() -> [Model; 3] {
    let nothing = model_with_sheet();
    let mut image = model_with_sheet();
    drop_at(&mut image, &png("sample.png", 20, 10), 500., 400.);
    let mut text = model_with_sheet();
    text.handle(Event::AddTextPressed);
    [nothing, image, text]
}

// 「保存」が押されると、モデルは、保存する場所を尋ねるエフェクトを返す。既定のファイル名は「無題.zine」である。選択なし、画像を選択中、テキストを選択中のどの状態でも同じで、台紙も選択も変わらない。
#[test]
fn pressing_save_returns_the_effect_that_asks_where_to_save() {
    for mut model in models_in_every_selection_state() {
        let sheet = model.sheet().cloned();
        let selection = model.selection();

        let effects = model.handle(Event::SavePressed);

        assert_eq!(
            effects,
            [Effect::Screen(ScreenEffect::AskSavePath {
                default_name: "無題.zine".to_owned()
            })],
            "{selection:?}"
        );
        assert_eq!(model.sheet().cloned(), sheet);
        assert_eq!(model.selection(), selection);
    }
}
