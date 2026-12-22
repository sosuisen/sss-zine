use sss_zine_document::{Frame, TextObject, WritingMode};
use sss_zine_render::Caret;

use super::support::{
    boxes_of, carets_at, column_in, lines_of, test_font_resources, text_in, text_object,
};

fn row(text: &str) -> TextObject {
    text_object(
        1,
        Frame::whole(0, 0, 200, 100),
        20,
        WritingMode::HorizontalTb,
        text,
    )
}

fn column(text: &str) -> TextObject {
    text_object(
        1,
        Frame::whole(0, 0, 200, 100),
        20,
        WritingMode::VerticalRl,
        text,
    )
}

fn offsets_of(object: &TextObject, indices: &[usize]) -> Vec<f32> {
    let resources = test_font_resources();
    let layout = resources.text_layout(object, 1.);
    indices
        .iter()
        .map(|index| layout.geometry().caret_offset(Caret::at(*index)))
        .collect()
}

fn assert_near(actual: &[f32], expected: &[f32]) {
    let is_same = actual.len() == expected.len()
        && actual
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() < 0.01);
    assert!(is_same, "{actual:?}, expected {expected:?}");
}

const LIGATURE: f32 = 18.62;

// 合字の「ffi」は1つの字形で描くが、キャレットは1字ずつ止まる。字形の幅を3等分した所が、字の境目になる。字の一部を選ぶと、その分の四角が出る。クリックした点も、3等分した箱で字の番号に直す。
#[test]
fn ligature_is_split_equally_among_its_characters() {
    let text = row("ffi");
    let third = LIGATURE / 3.;

    assert_near(
        &offsets_of(&text, &[0, 1, 2, 3]),
        &[0., third, third * 2., LIGATURE],
    );
    let layout = test_font_resources().text_layout(&text, 1.);
    let chosen = layout.geometry().selection_boxes((1, 2));
    assert_eq!(chosen.len(), 1);
    assert_near(&[chosen[0].0, chosen[0].2], &[third, third * 2.]);
    assert_eq!(
        carets_at(&text, &[(8., 10.), (11., 10.)]),
        [Caret::at(1), Caret::at(2)]
    );
}

// 縦書きで寝かせて描く合字も、列に沿った長さを等分して、1字ずつの箱にする。
#[test]
fn ligature_in_a_column_is_split_equally_among_its_characters() {
    let third = LIGATURE / 3.;

    assert_near(
        &offsets_of(&column("ffi"), &[0, 1, 2, 3]),
        &[0., third, third * 2., LIGATURE],
    );
}

// 1つの字として数える並びは、符号の数がいくつでも、1つの箱になる。濁点の結合文字、サロゲートペアの絵文字、ゼロ幅接合子でつないだ絵文字、異体字セレクタのどれでも同じである。箱の右半分をクリックすると、キャレットは、その字の後ろ（UTF-16で数えた位置）に置かれる。
#[test]
fn one_character_of_several_code_units_is_one_cell() {
    let samples = [
        ("あ\u{3099}い", 2),
        ("か\u{3099}い", 2),
        ("😀い", 2),
        ("👨\u{200d}👩い", 5),
        ("あ\u{fe0f}い", 2),
    ];
    for (text, after_first) in samples {
        for object in [row(text), column(text)] {
            let boxes = boxes_of(&object);
            assert_eq!(boxes.len(), 2, "{text:?} {boxes:?}");
            let (left, top, right, bottom) = boxes[0];
            let inside = if object.writing_mode() == WritingMode::VerticalRl {
                (f32::midpoint(left, right), bottom - 0.5)
            } else {
                (right - 0.5, f32::midpoint(top, bottom))
            };
            assert_eq!(
                carets_at(&object, &[inside]),
                [Caret::at(after_first)],
                "{text:?}"
            );
        }
    }
}

// 英字のあとに、濁点の結合文字が付いたかなが来ても、かなと濁点は1つの箱に入る。英字の箱とかなの箱は、すき間なく並ぶ。横書きでも縦書きでも同じである。
#[test]
fn kana_with_a_combining_mark_after_a_latin_letter_is_one_cell() {
    let across = boxes_of(&row("Aか\u{3099}"));
    let down = boxes_of(&column("Aか\u{3099}"));

    assert_eq!(across.len(), 2, "{across:?}");
    assert_near(
        &[across[0].0, across[0].2, across[1].0, across[1].2],
        &[0., 13.86, 13.86, 33.86],
    );
    assert_eq!(down.len(), 2, "{down:?}");
    assert_near(
        &[down[0].1, down[0].3, down[1].1, down[1].3],
        &[0., 13.86, 13.86, 33.86],
    );
}

// 行の中でフォントが変わっても、字の箱の幅は、その字だけの行のときと同じである。英字と日本語を、この機械のフォントで並べて確かめる。
#[test]
fn cell_after_a_change_of_font_is_as_wide_as_the_character_alone() {
    let resources = sss_zine_render::Resources::with_system_fonts();
    let widths = |text: &str| -> Vec<f32> {
        let end = text.encode_utf16().count();
        resources
            .text_layout(&row(text), 1.)
            .geometry()
            .cell_boxes((0, end))
            .iter()
            .map(|edges| edges.2 - edges.0)
            .collect()
    };

    let alone = widths("あ");
    let mixed = widths("Aあ");
    let twice = widths("AあAあ");

    assert!(alone[0] > 5., "{alone:?}");
    assert_near(&[mixed[1]], &alone);
    assert_near(&[twice[1], twice[3]], &[alone[0], alone[0]]);
}

// フォントが1つの字形にまとめない書記素でも、その中では折り返さない。テスト用のフォントには絵文字の字形がないので、肌の色を付けた絵文字（U+1F44DとU+1F3FD）は、2つの字形になる。縦書きの列に2つ目の字形だけが入らないときは、1つ目も一緒に次の列へ送る。
#[test]
fn column_does_not_wrap_inside_a_grapheme_that_the_font_does_not_join() {
    let text = "ああ\u{1F44D}\u{1F3FD}あ";
    let apart = boxes_of(&column_in(200, text));
    let joined_end = apart[2].3;

    let columns = lines_of(&column_in((joined_end - 4.) as i64, text));

    assert!(joined_end - apart[2].1 > 30., "{apart:?}");
    assert_eq!(columns, [(0, 2), (2, 7)]);
}

// 均等配置で広げるときも、フォントが1つの字形にまとめない書記素の中は、開けない。絵文字の箱は、広げない列のときと同じ長さである。
#[test]
fn justified_column_opens_no_gap_inside_a_grapheme_that_the_font_does_not_join() {
    let sample = "あ\u{1F44D}\u{1F3FD}あああああ";
    let plain = boxes_of(&column_in(200, sample));
    let mut text = column_in(110, sample);
    let mut format = text.format();
    format.align = sss_zine_document::TextAlign::Justify;
    text.set_format(format);

    let widened = boxes_of(&text);

    assert!(plain[1].3 - plain[1].1 > 30., "{plain:?}");
    assert_near(&[widened[1].3 - widened[1].1], &[plain[1].3 - plain[1].1]);
    assert!(widened[1].1 > plain[1].1 + 1., "{widened:?}");
}

// フォントが1つの字形にまとめない書記素は、枠より広くても、途中で折り返さない。テスト用のフォントでは、肌の色を付けた絵文字は7.28pxの字形2つになる。幅10pxの枠では、2つは1行にまとまってはみ出す。
#[test]
fn grapheme_that_the_font_does_not_join_stays_whole_on_a_line_narrower_than_itself() {
    let lines = lines_of(&text_in(10, "あ\u{1F44D}\u{1F3FD}あ"));

    assert_eq!(lines, [(0, 1), (1, 5), (5, 6)]);
}

const SEQUENCES: [&str; 6] = [
    "e\u{301}",
    "か\u{3099}",
    "👨\u{200d}👩\u{200d}👧",
    "🇯🇵",
    "\u{1100}\u{1161}\u{11a8}",
    "葛\u{e0100}",
];

fn grapheme_starts(text: &str) -> Vec<usize> {
    use unicode_segmentation::UnicodeSegmentation;
    text.grapheme_indices(true)
        .map(|(start, _)| text[..start].encode_utf16().count())
        .chain([text.encode_utf16().count()])
        .collect()
}

fn every_size_of(text: &str) -> impl Iterator<Item = TextObject> + '_ {
    (1..=160).flat_map(move |size| [text_in(size, text), column_in(size, text)])
}

fn where_wrapped(object: &TextObject) -> String {
    format!("{:?} {:?}", object.text(), object.writing_mode())
}

// 1つの字として数える並び（結合文字、ゼロ幅接合子でつないだ絵文字、国旗、ハングルの字母、異体字セレクタ）は、枠の幅を1pxずつ変えても、行の境目にならない。どの幅でも、並びは1つの箱である。横書きでも縦書きでも同じである。
#[test]
fn no_frame_size_wraps_a_line_inside_one_character() {
    for sequence in SEQUENCES {
        let text = format!("ああ{sequence}あ{sequence}{sequence}あ");
        let starts = grapheme_starts(&text);
        let resources = test_font_resources();
        for object in every_size_of(&text) {
            let layout = resources.text_layout(&object, 1.);
            let geometry = layout.geometry();
            let ends: Vec<_> = (0..geometry.line_count())
                .map(|line| geometry.line_ends(line))
                .collect();
            let boxes = geometry.cell_boxes((0, text.encode_utf16().count()));

            assert!(
                ends.iter()
                    .all(|(first, last)| starts.contains(first) && starts.contains(last)),
                "{} {ends:?}",
                where_wrapped(&object)
            );
            assert_eq!(boxes.len(), starts.len() - 1, "{}", where_wrapped(&object));
        }
    }
}

// 1つの字として数える並びの中には、クリックでカーソルが置かれない。行の上を0.5pxずつクリックしても、カーソルは並びの前かあとに来る。
#[test]
fn click_never_puts_the_caret_inside_one_character() {
    for sequence in SEQUENCES {
        let text = format!("ああ{sequence}あ{sequence}{sequence}あ");
        let starts = grapheme_starts(&text);
        for object in [text_in(60, &text), column_in(60, &text)] {
            let is_vertical = object.writing_mode() == WritingMode::VerticalRl;
            let points: Vec<(f32, f32)> = (0..400)
                .flat_map(|step| {
                    let along = step as f32 * 0.5 - 50.;
                    (0..4).map(move |line| {
                        let across = line as f32 * 20. + 10.;
                        if is_vertical {
                            (200. - across, along)
                        } else {
                            (along, across)
                        }
                    })
                })
                .collect();

            let carets = carets_at(&object, &points);

            assert!(
                carets.iter().all(|caret| starts.contains(&caret.index)),
                "{} {carets:?}",
                where_wrapped(&object)
            );
        }
    }
}

// 1つの字として数える並びだけを選ぶと、どの幅でも、選択の四角は1つである。
#[test]
fn one_character_is_selected_with_one_box_at_every_frame_size() {
    for sequence in SEQUENCES {
        let text = format!("ああ{sequence}あ");
        let starts = grapheme_starts(&text);
        let resources = test_font_resources();
        for object in every_size_of(&text) {
            let layout = resources.text_layout(&object, 1.);

            let chosen = layout.geometry().selection_boxes((starts[2], starts[3]));

            assert_eq!(chosen.len(), 1, "{} {chosen:?}", where_wrapped(&object));
        }
    }
}
