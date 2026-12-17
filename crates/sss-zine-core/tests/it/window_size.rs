use sss_zine_core::{Effect, Event, FileEffect, Model, WindowSize};

fn written_settings(effects: &[Effect]) -> String {
    let [Effect::File(FileEffect::WriteSettings(content))] = effects else {
        panic!("{effects:?}");
    };
    content.clone()
}

fn size(width: f32, height: f32) -> WindowSize {
    WindowSize::new(width, height).unwrap()
}

// 設定のファイルがないとき、覚えた窓の大きさはない。
#[test]
fn no_window_size_is_kept_without_a_settings_file() {
    assert_eq!(Model::new(None).window_size(), None);
}

// 窓の大きさが変わると、その大きさが設定のファイルに書かれる。書かれた設定で起動すると、その大きさが読まれる。端数のある大きさも、そのまま残る。
#[test]
fn resized_window_is_written_to_the_settings_and_read_at_the_next_launch() {
    let mut model = Model::new(None);

    let effects = model.handle(Event::WindowResized(size(800.5, 600.25)));

    assert_eq!(model.window_size(), Some(size(800.5, 600.25)));
    let next = Model::new(Some(&written_settings(&effects)));
    assert_eq!(next.window_size(), Some(size(800.5, 600.25)));
}

// 覚えた大きさと同じ大きさがまた届いても、設定のファイルは書かれない。起動のたびに書かないためである。
#[test]
fn the_same_window_size_again_writes_nothing() {
    let mut model = Model::new(None);
    let effects = model.handle(Event::WindowResized(size(800., 600.)));
    let mut next = Model::new(Some(&written_settings(&effects)));

    let effects = next.handle(Event::WindowResized(size(800., 600.)));

    assert_eq!(effects, []);
}
