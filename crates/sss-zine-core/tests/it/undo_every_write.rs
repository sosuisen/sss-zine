use drawing_function_api::Value;
use sss_zine_core::{
    BackgroundImageChoice, DrawingPanel, Effect, Event, FileEffect, ImageSelectedEvent, Model,
    SelectedEvent, TextSelectedEvent,
};
use sss_zine_document::{BlendMode, ObjectId, Rotation, SheetSize, TextAlign};

use super::background_image::place;
use super::drawing::{
    add_drawing, change_value, choose_star, drawing, model_with_functions, star_usage,
};
use super::images::{drop_at, png};
use super::undo_runs::{Repeat, continuing_events_of_a_text, continuing_events_of_an_image};
use super::undoing::{redo, state, undo};

fn to_object(model: &mut Model, event: SelectedEvent) {
    model.selected_mut().unwrap().handle(event);
}

fn to_text(model: &mut Model, event: TextSelectedEvent) {
    model.selected_text_mut().unwrap().handle(event);
}

fn id_at(model: &Model, index: usize) -> ObjectId {
    model.sheet().unwrap().objects()[index].id()
}

fn one_shot_events_of_the_sheet() -> Vec<(&'static str, Repeat)> {
    vec![
        ("sheet size", |model, n| {
            let size = SheetSize::new(300 + u32::from(n), 200).unwrap();
            model.handle(Event::SheetSizeChanged(size));
        }),
        ("background image", |model, n| {
            let choice = if n % 2 == 0 {
                BackgroundImageChoice::Fit
            } else {
                BackgroundImageChoice::SheetToImage
            };
            place(model, &png("sample.png", 50, 40), choice);
        }),
        ("remove background image", |model, _| {
            if model.sheet().unwrap().background_image().is_some() {
                model.handle(Event::BackgroundImageRemoved);
            }
        }),
        ("drop", |model, n| {
            drop_at(model, &png("sample.png", 20, 10), f32::from(n), 50.);
        }),
        ("add text", |model, _| {
            model.handle(Event::AddTextPressed);
        }),
        ("add vertical text", |model, _| {
            model.handle(Event::AddVerticalTextPressed);
        }),
    ]
}

fn one_shot_events_of_objects() -> Vec<(&'static str, Repeat)> {
    vec![
        ("reorder", |model, _| {
            let (id, to) = (id_at(model, 0), id_at(model, 1));
            model.handle(Event::ObjectReordered { id, to });
        }),
        ("hide", |model, n| {
            let id = id_at(model, 0);
            model.handle(Event::VisibilityChanged {
                id,
                visible: n % 2 == 0,
            });
        }),
        ("angle", |model, n| {
            let rotation = Rotation::parse(&n.to_string()).unwrap();
            to_object(model, SelectedEvent::RotationChanged(rotation));
        }),
        ("size", |model, n| {
            to_object(
                model,
                SelectedEvent::SizeChanged {
                    width: 30. + f64::from(n),
                    height: 20.,
                },
            );
        }),
        ("blend mode", |model, n| {
            let blend = BlendMode::ALL[usize::from(n % 3)];
            to_object(model, SelectedEvent::BlendChanged(blend));
        }),
        ("flip from left to right", |model, _| {
            to_object(model, SelectedEvent::FlipHorizontallyPressed);
        }),
        ("flip from top to bottom", |model, _| {
            to_object(model, SelectedEvent::FlipVerticallyPressed);
        }),
        ("duplicate", |model, _| {
            model.handle(Event::DuplicatePressed { random: 7 });
        }),
        ("delete in the panel", |model, _| {
            let id = id_at(model, 0);
            model.handle(Event::ObjectDeleted(id));
        }),
    ]
}

fn one_shot_events_of_a_text() -> Vec<(&'static str, Repeat)> {
    vec![
        ("bold", |model, n| {
            to_text(model, TextSelectedEvent::BoldChanged(n % 2 == 1));
        }),
        ("italic", |model, n| {
            to_text(model, TextSelectedEvent::ItalicChanged(n % 2 == 1));
        }),
        ("align", |model, n| {
            let align = [TextAlign::Left, TextAlign::Center, TextAlign::Right];
            to_text(
                model,
                TextSelectedEvent::AlignChanged(align[usize::from(n % 3)]),
            );
        }),
        ("shadow", |model, n| {
            to_text(model, TextSelectedEvent::ShadowChanged(n % 2 == 1));
        }),
        ("font", |model, n| {
            let family = Some(format!("Font {n}"));
            to_text(model, TextSelectedEvent::FontFamilyChanged(family));
        }),
    ]
}

fn model_with_three_objects_and_a_selected_text() -> Model {
    let mut model = model_with_functions();
    add_drawing(&mut model, drawing(200., 100.));
    drop_at(&mut model, &png("sample.png", 20, 10), 500., 400.);
    model.handle(Event::AddTextPressed);
    model
}

// 1回の種類のイベントは、同じものが2回届いても、2回の取り消しになる。1回ずつ取り消すと、それぞれの前に戻り、やり直すと、それぞれの後に戻る。
#[test]
fn every_one_shot_event_is_undone_and_redone_on_its_own() {
    let events = one_shot_events_of_the_sheet()
        .into_iter()
        .filter(|(name, _)| *name != "remove background image")
        .chain(one_shot_events_of_objects())
        .chain(one_shot_events_of_a_text());
    for (name, event) in events {
        let mut model = model_with_three_objects_and_a_selected_text();
        let start = state(&model);
        event(&mut model, 1);
        let first = state(&model);
        event(&mut model, 2);
        let second = state(&model);
        assert!(start.0 != first.0 && first.0 != second.0, "{name}");

        undo(&mut model);
        assert_eq!(state(&model), first, "{name}");
        undo(&mut model);
        assert_eq!(state(&model), start, "{name}");
        redo(&mut model);
        assert_eq!(state(&model), first, "{name}");
        redo(&mut model);
        assert_eq!(state(&model), second, "{name}");
    }
}

// 背景画像を外すことも、画像を元の大きさに戻すことも、取り消しの1回である。どちらも、続けて2回は効かない。
#[test]
fn events_that_work_only_once_are_undone_and_redone() {
    let events: [(&str, Repeat); 2] = [
        ("remove background image", |model, _| {
            model.handle(Event::BackgroundImageRemoved);
        }),
        ("original size", |model, _| {
            model
                .selected_image_mut()
                .unwrap()
                .handle(ImageSelectedEvent::OriginalSizePressed);
        }),
    ];
    for (name, event) in events {
        let mut model = model_with_functions();
        place(
            &mut model,
            &png("sample.png", 50, 40),
            BackgroundImageChoice::Fit,
        );
        drop_at(&mut model, &png("sample.png", 20, 10), 500., 400.);
        to_object(
            &mut model,
            SelectedEvent::SizeChanged {
                width: 60.,
                height: 30.,
            },
        );
        let before = state(&model);
        event(&mut model, 1);
        let after = state(&model);
        assert_ne!(before.0, after.0, "{name}");

        undo(&mut model);
        assert_eq!(state(&model), before, "{name}");
        redo(&mut model);
        assert_eq!(state(&model), after, "{name}");
    }
}

fn answer(model: &mut Model, effects: &[Effect], n: u8) {
    for effect in effects {
        let answer = match effect {
            Effect::File(FileEffect::CallUsage { .. }) => Event::UsageReturned(Ok(star_usage())),
            Effect::File(FileEffect::CallDraw { .. }) => {
                Event::DrawReturned(Ok(drawing(100. + f64::from(n), 100.)))
            }
            _ => continue,
        };
        let effects = model.handle(answer);
        self::answer(model, &effects, n);
    }
}

fn operate(model: &mut Model, choice: usize, n: u8) {
    let count = model.sheet().unwrap().objects().len();
    let on_sheet = one_shot_events_of_the_sheet();
    if let Some((_, event)) = on_sheet.get(choice) {
        return event(model, n);
    }
    match choice - on_sheet.len() {
        0 => {
            model.handle(Event::StepEnded);
        }
        1 => {
            choose_star(model);
            answer(
                model,
                &[Effect::File(FileEffect::CallUsage {
                    plugin: String::new(),
                    plugin_version: None,
                })],
                n,
            );
        }
        2 | 3 if count > 0 => {
            let index = usize::from(n) % count;
            let id = id_at(model, index);
            let is_drawing = model.sheet().unwrap().objects()[index]
                .as_drawing()
                .is_some();
            let effects = model.handle(if is_drawing {
                Event::DrawingClicked { id, random: 7 }
            } else {
                Event::ObjectClicked(id)
            });
            answer(model, &effects, n);
        }
        _ => operate_on_objects(model, choice, n),
    }
}

fn operate_on_objects(model: &mut Model, choice: usize, n: u8) {
    if matches!(model.drawing_panel(), Some(DrawingPanel::Fields(_))) && choice.is_multiple_of(3) {
        let effects = change_value(model, "points", Value::Integer(3 + i32::from(n % 4)));
        return answer(model, &effects, n);
    }
    let mut events = Vec::new();
    if model.selected_image_mut().is_some() {
        events.extend(continuing_events_of_an_image());
    }
    if model.selected_text_mut().is_some() {
        events.extend(continuing_events_of_a_text());
        events.extend(one_shot_events_of_a_text());
    }
    if model.selected_object().is_some() && model.sheet().unwrap().objects().len() > 1 {
        events.extend(
            one_shot_events_of_objects()
                .into_iter()
                .filter(|(name, _)| *name != "duplicate"),
        );
    }
    if !events.is_empty() {
        events[choice % events.len()].1(model, n);
    }
}

fn next(seed: &mut u64) -> usize {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    (*seed >> 33) as usize
}

// どんな順に操作しても、すべて取り消すと最初の台紙に、すべてやり直すと最後の台紙に戻る。1回の取り消しは、必ず台紙を変える。
#[test]
fn undoing_every_step_returns_the_first_sheet_and_redoing_returns_the_last() {
    for start in 0..60 {
        let mut seed = start;
        let mut model = model_with_functions();
        let first = model.sheet().unwrap().clone();
        for _ in 0..60 {
            let (choice, n) = (next(&mut seed) % 40, next(&mut seed) % 4 + 1);
            for _ in 0..=next(&mut seed) % 3 {
                operate(&mut model, choice, n as u8);
            }
        }
        let last = model.sheet().unwrap().clone();

        while model.can_undo() {
            let before = model.sheet().unwrap().clone();
            let effects = undo(&mut model);
            answer(&mut model, &effects, 1);
            assert_ne!(model.sheet().unwrap(), &before, "{start}");
        }
        assert_eq!(model.sheet().unwrap(), &first, "{start}");

        while model.can_redo() {
            let effects = redo(&mut model);
            answer(&mut model, &effects, 1);
        }
        assert_eq!(model.sheet().unwrap(), &last, "{start}");
    }
}
