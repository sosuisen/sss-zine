use std::path::PathBuf;

use sss_zine_core::{Effect, Event, FileEffect};

use super::images::model_with_sheet;

// 台紙の行にファイルを1つドロップすると、モデルは、そのファイルを背景画像として読むファイルのエフェクトを返し、中身が届くのを待つ。
#[test]
fn dropping_one_file_returns_the_effect_that_reads_the_background_image() {
    let mut model = model_with_sheet();

    let effects = model.handle(Event::BackgroundImageDropped(vec![PathBuf::from(
        "sample.png",
    )]));

    assert_eq!(
        effects,
        [Effect::File(FileEffect::ReadBackgroundImage {
            path: PathBuf::from("sample.png")
        })]
    );
    assert!(model.is_asking_background_image());
}
