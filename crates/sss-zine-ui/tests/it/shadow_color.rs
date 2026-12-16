use freya_testing::prelude::*;
use tempfile::TempDir;

use super::format_shadow::{input, show_one, type_into};
use super::sheet_view::{Area, area_of, painted_color};

const SHADOW_COLOR: &str = "影の色";
const COLOR_CODE: &str = "影の色のコード";
const GREY: [u8; 3] = [0x99, 0x99, 0x99];
const RED: [u8; 3] = [200, 30, 40];

fn swatch(runner: &TestingRunner) -> Area {
    runner
        .find(|node, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::Button
                && accessibility.builder.label() == Some(SHADOW_COLOR))
            .then(|| area_of(&node))
        })
        .expect("missing the shadow color swatch")
}

// 影の色の見本のボタンは、影の色のコードの欄の左に、同じ行にある。見本は影の色で塗られ、色のコードの欄に打つと、その色になる。
#[test]
fn swatch_is_left_of_the_code_field_in_the_shadow_color() {
    let dir = TempDir::new().unwrap();
    let (mut runner, _) = show_one(&dir);

    let swatch = swatch(&runner);
    let code = input(&runner, COLOR_CODE).area;
    assert!(swatch.right() <= code.left, "{swatch:?} {code:?}");
    assert!(
        (code.top..=code.bottom()).contains(&swatch.center().1),
        "{swatch:?} {code:?}"
    );
    assert_eq!(painted_color(&mut runner, swatch.center()), GREY);

    type_into(&mut runner, COLOR_CODE, "c81e28");

    assert_eq!(painted_color(&mut runner, swatch.center()), RED);
}
