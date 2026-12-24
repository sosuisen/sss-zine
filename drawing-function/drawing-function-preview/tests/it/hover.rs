use freya::prelude::*;
use freya_testing::prelude::*;

use crate::screen::{Area, label_area, painted_color, show};

const AWAY: (f64, f64) = (3., 3.);

fn looks(runner: &mut TestingRunner, area: Area) -> [([u8; 3], CursorIcon); 2] {
    let beside_the_text = (area.left - 3., area.center().1);
    let over = (f64::from(beside_the_text.0), f64::from(beside_the_text.1));
    [AWAY, over].map(|at| {
        runner.move_cursor(at);
        runner.sync_and_update();
        runner.sync_and_update();
        (painted_color(runner, beside_the_text), runner.cursor_icon())
    })
}

// 選択肢の行は、ポインターを重ねると背景の色が変わる。選ばれている行の色は、ほかの行の色と違うままである。カーソルは元の形である。
#[test]
fn rows_of_a_choice_change_their_background_under_the_pointer_without_the_hand() {
    let mut runner = show();
    let [current, other] = ["Keep the ratio", "Free size"].map(|row| label_area(&runner, row));

    let [current, hovered_current] = looks(&mut runner, current);
    let [other, hovered_other] = looks(&mut runner, other);

    let mut colors = [current.0, hovered_current.0, other.0, hovered_other.0];
    colors.sort_unstable();
    assert!(
        colors.windows(2).all(|pair| pair[0] != pair[1]),
        "{colors:?}"
    );
    for (_, cursor) in [hovered_current, hovered_other] {
        assert_eq!(cursor, CursorIcon::Default);
    }
}

// 「Random」のボタンの上では、背景の色が変わり、カーソルは指先の形になる。
#[test]
fn random_button_changes_and_shows_the_hand_under_the_pointer() {
    let mut runner = show();
    let button = label_area(&runner, "Random");

    let [normal, hovered] = looks(&mut runner, button);

    assert_ne!(normal.0, hovered.0);
    assert_eq!(
        (normal.1, hovered.1),
        (CursorIcon::Default, CursorIcon::Pointer)
    );
}
