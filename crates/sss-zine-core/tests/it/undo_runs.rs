use std::path::PathBuf;

use sss_zine_core::{
    Event, ImageSelectedEvent, Model, ResizeHandle, SelectedEvent, TextSelectedEvent,
};
use sss_zine_document::{
    BlendMode, FontSize, LetterSpacing, LineHeight, Opacity, RgbColor, Rotation, ShadowBlur,
    ShadowOffset,
};

use super::images::model_with_sheet;
use super::saving::{model_with_selected_empty_text, written};
use super::selection::model_with_images;
use super::undoing::{count_undos, redo, state, undo};

pub(super) type Repeat = fn(&mut Model, u8);
type End = fn(&mut Model);

fn to_object(model: &mut Model, event: SelectedEvent) {
    model.selected_mut().unwrap().handle(event);
}

fn to_image(model: &mut Model, event: ImageSelectedEvent) {
    model.selected_image_mut().unwrap().handle(event);
}

fn to_text(model: &mut Model, event: TextSelectedEvent) {
    model.selected_text_mut().unwrap().handle(event);
}

fn drag(model: &mut Model, x: f32) {
    to_object(model, SelectedEvent::Dragged { x, y: 100. });
}

fn opacity(model: &mut Model, percent: &str) {
    let opacity = Opacity::parse(percent).unwrap();
    to_object(model, SelectedEvent::OpacityChanged(opacity));
}

fn type_all(model: &mut Model, text: &str) {
    to_text(model, TextSelectedEvent::TextChanged(text.to_owned()));
}

fn color(n: u8) -> RgbColor {
    RgbColor::parse(&format!("#0000{n:02x}")).unwrap()
}

fn offset(n: u8) -> ShadowOffset {
    ShadowOffset::parse(&n.to_string()).unwrap()
}

fn resize_keeping_ratio(model: &mut Model, n: u8) {
    to_image(
        model,
        ImageSelectedEvent::Resized {
            handle: ResizeHandle::Right,
            x: 700. + f32::from(n),
            y: 400.,
            ratio: (20., 10.),
            fixed: (490., 400.),
        },
    );
}

fn resize_freely(model: &mut Model, n: u8) {
    to_image(
        model,
        ImageSelectedEvent::ResizedFreely {
            handle: ResizeHandle::Right,
            x: 700. + f32::from(n),
            y: 400.,
            fixed: (490., 400.),
        },
    );
}

pub(super) fn continuing_events_of_an_image() -> Vec<(&'static str, Repeat)> {
    vec![
        ("move", |model, n| drag(model, f32::from(n))),
        ("turn", |model, n| {
            to_object(
                model,
                SelectedEvent::TurnedToward {
                    x: 900.,
                    y: 400. + 10. * f32::from(n),
                    offset: 0.,
                    by_15: false,
                },
            );
        }),
        ("angle", |model, n| {
            let rotation = Rotation::parse(&n.to_string()).unwrap();
            to_object(model, SelectedEvent::RotationChanged(rotation));
        }),
        ("opacity", |model, n| opacity(model, &n.to_string())),
        ("resize", resize_keeping_ratio),
        ("free resize", resize_freely),
        ("background color", |model, n| {
            model.handle(Event::BackgroundColorChosen(color(n)));
        }),
    ]
}

pub(super) fn continuing_events_of_a_text() -> Vec<(&'static str, Repeat)> {
    vec![
        ("characters", |model, n| {
            type_all(model, &"a".repeat(n.into()));
        }),
        ("text resize", |model, n| {
            to_text(
                model,
                TextSelectedEvent::Resized {
                    handle: ResizeHandle::Right,
                    x: 800. + f32::from(n),
                    y: 400.,
                    fixed: (300., 400.),
                },
            );
        }),
        ("font size", |model, n| {
            let size = FontSize::parse(&n.to_string()).unwrap();
            to_text(model, TextSelectedEvent::FontSizeChanged(size));
        }),
        ("text color", |model, n| {
            to_text(model, TextSelectedEvent::ColorChanged(color(n)));
        }),
        ("shadow x", |model, n| {
            to_text(model, TextSelectedEvent::ShadowXChanged(offset(n)));
        }),
        ("shadow y", |model, n| {
            to_text(model, TextSelectedEvent::ShadowYChanged(offset(n)));
        }),
        ("shadow blur", |model, n| {
            let blur = ShadowBlur::parse(&n.to_string()).unwrap();
            to_text(model, TextSelectedEvent::ShadowBlurChanged(blur));
        }),
        ("shadow color", |model, n| {
            to_text(model, TextSelectedEvent::ShadowColorChanged(color(n)));
        }),
        ("letter spacing", |model, n| {
            let spacing = LetterSpacing::parse(&n.to_string()).unwrap();
            to_text(model, TextSelectedEvent::LetterSpacingChanged(spacing));
        }),
        ("line height", |model, n| {
            let height = LineHeight::parse(&(100 + u32::from(n)).to_string()).unwrap();
            to_text(model, TextSelectedEvent::LineHeightChanged(height));
        }),
    ]
}

fn starts_and_continuing_events() -> Vec<(Model, &'static str, Repeat)> {
    let image = model_with_images(1).0;
    let text = model_with_selected_empty_text();
    let of_image = continuing_events_of_an_image()
        .into_iter()
        .map(|(name, event)| (image.clone(), name, event));
    let of_text = continuing_events_of_a_text()
        .into_iter()
        .map(|(name, event)| (text.clone(), name, event));
    of_image.chain(of_text).collect()
}

// 続く種類のイベントは、同じ対象に続く間、全体で取り消しの1回になる。取り消すと最初のイベントの前に、やり直すと最後のイベントの後に戻る。
#[test]
fn a_run_of_a_continuing_event_is_one_step() {
    for (mut model, name, event) in starts_and_continuing_events() {
        let before = state(&model);
        for n in 11..=13 {
            event(&mut model, n);
        }
        let after = state(&model);
        assert_ne!(before.0, after.0, "{name}");

        undo(&mut model);
        assert_eq!(state(&model), before, "{name}");
        redo(&mut model);
        assert_eq!(state(&model), after, "{name}");
    }
}

// 種類の違う続く種類のイベントは、続けて届いても、1つずつ取り消しの1回になる。
#[test]
fn every_continuing_event_is_a_kind_of_its_own() {
    for (mut model, events) in [
        (model_with_images(1).0, continuing_events_of_an_image()),
        (
            model_with_selected_empty_text(),
            continuing_events_of_a_text(),
        ),
    ] {
        for (name, event) in events {
            if name == "free resize" {
                continue;
            }
            let before = state(&model);
            event(&mut model, 11);
            let after = state(&model);
            undo(&mut model);
            assert_eq!(state(&model), before, "{name}");
            redo(&mut model);
            assert_eq!(state(&model), after, "{name}");
        }
    }
}

// `StepEnded`が届くと、続きは切れる。離してからもう一度同じ操作をすると、2回の取り消しになる。`StepEnded`は、台紙も選択も変えず、エフェクトも返さない。
#[test]
fn step_ended_cuts_a_run() {
    for (mut model, name, event) in starts_and_continuing_events() {
        event(&mut model, 11);
        let first = state(&model);
        assert_eq!(model.handle(Event::StepEnded), [], "{name}");
        assert_eq!(state(&model), first, "{name}");
        event(&mut model, 12);

        undo(&mut model);
        assert_eq!(state(&model), first, "{name}");
    }
}

// 台紙を作る前の`StepEnded`は、何もしない。
#[test]
fn step_ended_before_the_sheet_is_made_does_nothing() {
    let mut model = Model::new(None);

    assert_eq!(model.handle(Event::StepEnded), []);

    assert!(model.sheet().is_none() && !model.can_undo());
}

// 別の種類の書き込むイベントで、続きは切れる。移動、不透明度、移動の順に届くと、3回の取り消しになる。
#[test]
fn a_write_of_another_kind_cuts_a_run() {
    let (mut model, _) = model_with_images(1);
    drag(&mut model, 10.);
    let moved = state(&model);
    opacity(&mut model, "50");
    let faded = state(&model);
    drag(&mut model, 20.);

    undo(&mut model);
    assert_eq!(state(&model), faded);
    undo(&mut model);
    assert_eq!(state(&model), moved);
}

// 1回の種類のイベントでも、続きは切れる。書式の前の入力、書式の変更、書式の後の入力は、3回の取り消しになる。
#[test]
fn a_one_shot_write_cuts_a_run() {
    let mut model = model_with_selected_empty_text();
    let steps = count_undos(&mut model.clone());
    type_all(&mut model, "a");
    type_all(&mut model, "ab");
    to_text(&mut model, TextSelectedEvent::BoldChanged(true));
    type_all(&mut model, "abc");
    type_all(&mut model, "abcd");

    assert_eq!(count_undos(&mut model), steps + 3);
}

// 別の種類の書き込むイベントは、台紙を変えなくても、続きを切る。移動、今と同じ合成方法、移動の順に届くと、2つの移動は2回の取り消しになる。
#[test]
fn a_write_of_another_kind_that_changes_nothing_cuts_a_run() {
    let (mut model, _) = model_with_images(1);
    let steps = count_undos(&mut model.clone());
    drag(&mut model, 10.);
    let moved = state(&model);
    to_object(&mut model, SelectedEvent::BlendChanged(BlendMode::Normal));
    drag(&mut model, 20.);

    assert_eq!(count_undos(&mut model.clone()), steps + 2);
    undo(&mut model);
    assert_eq!(state(&model), moved);
}

// 別のオブジェクトへの書き込みは、別の取り消しになる。2枚の画像を順に動かして、また1枚目を動かすと、3回である。
#[test]
fn a_write_to_another_object_is_another_step() {
    let (mut model, ids) = model_with_images(2);
    let steps = count_undos(&mut model.clone());
    drag(&mut model, 10.);
    model.handle(Event::ObjectClicked(ids[0]));
    drag(&mut model, 20.);
    model.handle(Event::ObjectClicked(ids[1]));
    drag(&mut model, 30.);

    assert_eq!(count_undos(&mut model), steps + 3);
}

// 選択が変わると、続きは切れる。選択を外して、同じ画像をまた選んで動かしたときも、選択を外して背景色を続けて選んだときも、別の取り消しになる。
#[test]
fn a_selection_change_cuts_a_run() {
    let (mut model, ids) = model_with_images(1);
    drag(&mut model, 10.);
    let first = state(&model);
    to_object(&mut model, SelectedEvent::DeselectPressed);
    model.handle(Event::ObjectClicked(ids[0]));
    drag(&mut model, 20.);
    undo(&mut model);
    assert_eq!(state(&model), first);

    model.handle(Event::BackgroundColorChosen(color(1)));
    to_object(&mut model, SelectedEvent::DeselectPressed);
    let first = state(&model);
    model.handle(Event::BackgroundColorChosen(color(2)));
    undo(&mut model);
    assert_eq!(state(&model), first);
}

// 取り消しとやり直しで、続きは切れる。そのあとの同じ種類のイベントは、新しい段を積む。
#[test]
fn undo_and_redo_cut_a_run() {
    let (mut model, _) = model_with_images(1);
    let start = state(&model);
    drag(&mut model, 10.);
    let first = state(&model);
    undo(&mut model);
    redo(&mut model);
    drag(&mut model, 20.);

    undo(&mut model);
    assert_eq!(state(&model), first);
    undo(&mut model);
    assert_eq!(state(&model), start);
    drag(&mut model, 30.);
    undo(&mut model);
    assert_eq!(state(&model), start);
}

// 保存で、続きは切れる。保存のあとも打ち続けてから取り消すと、保存したときの台紙に戻り、保存していない変更はなくなる。
#[test]
fn a_save_cuts_a_run() {
    let mut model = model_with_selected_empty_text();
    type_all(&mut model, "a");
    written(&mut model, true);
    type_all(&mut model, "ab");
    assert!(model.has_unsaved_changes());

    undo(&mut model);

    assert!(!model.has_unsaved_changes());
}

// 保存のファイルを書いた結果が届く前に打った文字も、取り消すと、保存した台紙に戻る。
#[test]
fn characters_typed_while_the_file_is_written_are_undone_to_the_saved_sheet() {
    let mut model = model_with_selected_empty_text();
    type_all(&mut model, "a");
    model.handle(Event::SavePathChosen(PathBuf::from("sample.zine")));
    type_all(&mut model, "ab");
    model.handle(Event::SaveFileWritten {
        path: PathBuf::from("sample.zine"),
        succeeded: true,
    });

    undo(&mut model);

    assert!(!model.has_unsaved_changes());
}

// 続きが切れたときに、台紙が続きの始めと同じなら、その段は捨てられる。ドラッグして元の位置に戻したときと、文字を打って全部消したときである。
#[test]
fn a_run_that_comes_back_to_its_start_leaves_no_step() {
    let (mut image, _) = model_with_images(1);
    drag(&mut image, 10.);
    image.handle(Event::StepEnded);
    let steps = count_undos(&mut image.clone());
    drag(&mut image, 20.);
    drag(&mut image, 10.);
    image.handle(Event::StepEnded);
    assert_eq!(count_undos(&mut image), steps);

    let mut text = model_with_selected_empty_text();
    let steps = count_undos(&mut text.clone());
    type_all(&mut text, "a");
    type_all(&mut text, "");
    to_text(&mut text, TextSelectedEvent::BoldChanged(true));
    assert_eq!(count_undos(&mut text), steps + 1);
}

// 続きの途中で、台紙が続きの始めと同じときの取り消しは、その前の段に戻る。前の段がなければ、取り消せず、やり直しの履歴もできない。
#[test]
fn undo_in_a_run_that_came_back_to_its_start_goes_to_the_step_before() {
    let mut model = model_with_sheet();
    let sheet = state(&model);
    model.handle(Event::BackgroundColorChosen(color(1)));
    model.handle(Event::BackgroundColorChosen(RgbColor::WHITE));
    assert!(!model.can_undo());
    undo(&mut model);
    assert_eq!(state(&model), sheet);
    assert!(!model.can_redo());

    let (mut model, _) = model_with_images(1);
    model.handle(Event::BackgroundColorChosen(color(1)));
    model.handle(Event::BackgroundColorChosen(RgbColor::WHITE));
    assert!(model.can_undo());
    undo(&mut model);
    assert_eq!(state(&model), sheet);
}

// 今と同じ値の続く種類のイベントは、段を積まない。続けて値が変わると、変わる前に戻る段を1つだけ積む。
#[test]
fn a_run_adds_its_step_at_the_first_change() {
    let (mut model, _) = model_with_images(1);
    let steps = count_undos(&mut model.clone());
    let before = state(&model);
    opacity(&mut model, "100");
    assert_eq!(count_undos(&mut model.clone()), steps);
    opacity(&mut model, "50");
    opacity(&mut model, "5");

    assert_eq!(count_undos(&mut model.clone()), steps + 1);
    undo(&mut model);
    assert_eq!(state(&model), before);
}

// キャレットが出ている間のDeleteキーは、文字を消すキーなので、文字の入力の続きを切らない。
#[test]
fn delete_key_for_the_characters_keeps_a_run() {
    let mut model = model_with_selected_empty_text();
    let before = state(&model);
    type_all(&mut model, "ab");
    model.handle(Event::DeletePressed);
    type_all(&mut model, "a");

    undo(&mut model);

    assert_eq!(state(&model), before);
}

// ドラッグの途中で、比を保つかが替わっても、1回の取り消しのままである。
#[test]
fn a_resize_that_switches_keeping_the_ratio_is_one_step() {
    let (mut model, _) = model_with_images(1);
    let before = state(&model);
    resize_keeping_ratio(&mut model, 11);
    resize_freely(&mut model, 12);
    resize_keeping_ratio(&mut model, 13);

    undo(&mut model);

    assert_eq!(state(&model), before);
}

// 選択されているテキストオブジェクトに文字を打つと、いちばん新しい段は、続きの切れていない文字の入力になる。続きが切れるか、ほかの段が積まれるか、取り消すと、そうではなくなる。文字を打つ前も、同じ文字が届いただけのときも、そうではない。
#[test]
fn typing_step_is_open_until_the_run_ends() {
    let typed = || {
        let mut model = model_with_selected_empty_text();
        type_all(&mut model, "a");
        assert!(model.is_typing_step_open());
        model
    };
    let mut untyped = model_with_selected_empty_text();
    assert!(!untyped.is_typing_step_open());
    type_all(&mut untyped, "");
    assert!(!untyped.is_typing_step_open());

    let ends: [(&str, End); 5] = [
        ("step ended", |model| {
            model.handle(Event::StepEnded);
        }),
        ("move", |model| drag(model, 100.)),
        ("undo", |model| {
            undo(model);
        }),
        ("deselect", |model| {
            to_object(model, SelectedEvent::DeselectPressed);
        }),
        ("another text", |model| {
            model.handle(Event::AddTextPressed);
        }),
    ];
    for (name, end) in ends {
        let mut model = typed();
        end(&mut model);
        assert!(!model.is_typing_step_open(), "{name}");
    }

    let mut again = typed();
    again.handle(Event::StepEnded);
    type_all(&mut again, "ab");
    assert!(again.is_typing_step_open());
}
