use drawing_function_api::{FrameSize, Value};
use sss_zine_core::{
    DrawFailure, DrawingPanel, DrawingSelectedEvent, Effect, Event, FileEffect, Model,
    ResizeHandle, SelectedEvent, UsageFailure,
};

use super::drawing::{
    STAR, change_value, click_drawing, drawing, drawings_of, model_with_functions,
};
use super::drawing_file::{model_with_a_drawing, open};
use super::image_resizing::fixed_of;
use super::saving::{saved, written};
use super::support::svg;

fn resize(model: &mut Model, handle: ResizeHandle, to: (f32, f32), ratio: (f64, f64)) {
    let fixed = fixed_of(model, handle);
    let effects = model
        .selected_drawing_mut()
        .expect("a drawing is selected")
        .handle(DrawingSelectedEvent::Resized {
            handle,
            x: to.0,
            y: to.1,
            ratio,
            fixed,
        });
    assert_eq!(effects, []);
}

fn frames(model: &Model) -> Vec<(f64, f64, f64, f64)> {
    drawings_of(model)
        .iter()
        .map(|drawing| (drawing.x(), drawing.y(), drawing.width(), drawing.height()))
        .collect()
}

// 比を保つリサイズで、描画オブジェクトの辺のハンドルは、画像と同じく、つかんだ辺をポインターに合わせ、もう一方の向きを比で変えて、枠の中心の線の両側へ同じだけ伸び縮みさせる。向かいの辺は動かない。プラグインは呼ばず、SVGも変わらない。枠は、台紙の中央から外れた、左が100、上が50、右が300、下が150の所へ動かしてから引く。
#[test]
fn side_handle_of_a_drawing_keeps_the_ratio_around_the_center_line() {
    let (mut model, added) = model_with_a_drawing();
    model
        .selected_mut()
        .expect("a drawing is selected")
        .handle(SelectedEvent::Dragged { x: 100., y: 50. });
    assert_eq!(frames(&model), [(100., 50., 200., 100.)]);

    resize(&mut model, ResizeHandle::Right, (340., 999.), (200., 100.));

    assert_eq!(frames(&model), [(100., 40., 240., 120.)]);
    assert_eq!(drawings_of(&model)[0].svg(), added.svg());
}

// 描画オブジェクトの角のハンドルは、画像と同じく、イベントが運ぶ比を保ち、伸びの割合が大きいほうに合わせる。つかんだ角の反対の角は動かない。
#[test]
fn corner_handle_of_a_drawing_keeps_the_ratio_and_follows_the_larger_change() {
    let (mut model, _) = model_with_a_drawing();

    resize(
        &mut model,
        ResizeHandle::TopLeft,
        (300., 340.),
        (200., 100.),
    );

    assert_eq!(frames(&model), [(300., 300., 300., 150.)]);
}

// 比を保つリサイズで、描画オブジェクトも、画像と同じく、辺のハンドルでも角のハンドルでも、短いほうの辺が10pxになった所で止まる。右のハンドルでは左の辺の真ん中が、右下のハンドルでは左上の角が動かない。どちらも、左が400、上が350の200px×100pxの枠から縮める。
#[test]
fn resized_drawing_stops_at_10_pixels() {
    let (mut model, _) = model_with_a_drawing();

    resize(&mut model, ResizeHandle::Right, (0., 0.), (200., 100.));
    assert_eq!(frames(&model), [(400., 395., 20., 10.)]);

    let (mut model, _) = model_with_a_drawing();
    resize(
        &mut model,
        ResizeHandle::BottomRight,
        (0., 0.),
        (200., 100.),
    );
    assert_eq!(frames(&model), [(400., 350., 20., 10.)]);
}

// 比の幅か高さが0のリサイズのイベントは、契約の違反である。画面は、ドラッグを始めたときの枠の大きさを送るので、0は送らない。
#[test]
#[should_panic(expected = "contract")]
fn resize_of_a_drawing_with_a_ratio_of_zero_breaks_the_contract() {
    let (mut model, _) = model_with_a_drawing();

    resize(
        &mut model,
        ResizeHandle::BottomRight,
        (700., 460.),
        (200., 0.),
    );
}

// 比の幅か高さが1より小さいリサイズのイベントも、契約の違反である。枠の幅と高さは1px以上なので、画面は1より小さい値を送らない。
#[test]
#[should_panic(expected = "contract")]
fn resize_of_a_drawing_with_a_ratio_below_1_breaks_the_contract() {
    let (mut model, _) = model_with_a_drawing();

    resize(&mut model, ResizeHandle::BottomRight, (0., 0.), (200., 0.5));
}

fn opened_without_the_plugin() -> Model {
    let (mut model, _) = model_with_a_drawing();
    let bytes = saved(&mut model);
    let mut opened = super::images::model_with_sheet();
    open(&mut opened, bytes);
    let id = drawings_of(&opened)[0].id();
    click_drawing(&mut opened, id, 9);
    assert_eq!(opened.drawing_panel(), Some(&DrawingPanel::Missing));
    opened
}

// パネルがプラグインがないことを示している描画オブジェクトも、リサイズできる。パネルの表示は変わらない。
#[test]
fn drawing_of_a_missing_plugin_is_resized() {
    let mut model = opened_without_the_plugin();

    resize_freely(&mut model, ResizeHandle::Bottom, (0., 480.));

    assert_eq!(frames(&model), [(400., 350., 200., 130.)]);
    assert_eq!(model.drawing_panel(), Some(&DrawingPanel::Missing));
}

// 契約の外の順への備えである。入力欄の値の変更の`draw`を待つ間にリサイズしても、届いた答えは、SVGだけを替える。枠は、リサイズした大きさのままである。
#[test]
fn draw_that_returns_after_a_resize_keeps_the_resized_frame() {
    let (mut model, _) = model_with_a_drawing();
    change_value(&mut model, "points", Value::Integer(8));

    resize_freely(&mut model, ResizeHandle::Right, (640., 0.));
    let effects = model.handle(Event::DrawReturned(Ok(drawing(50., 60.))));

    assert_eq!(effects, []);
    assert_eq!(frames(&model), [(400., 350., 240., 100.)]);
    assert_eq!(drawings_of(&model)[0].svg(), Some(svg(50, 60).as_str()));
}

// リサイズした描画オブジェクトを保存して開くと、枠は、リサイズした大きさで戻る。
#[test]
fn resized_frame_of_a_drawing_comes_back_from_the_saved_file() {
    let (mut model, _) = model_with_a_drawing();
    resize_freely(&mut model, ResizeHandle::Bottom, (0., 480.));

    let bytes = saved(&mut model);
    let mut opened = super::images::model_with_sheet();
    open(&mut opened, bytes);

    assert_eq!(frames(&opened), [(400., 350., 200., 130.)]);
}

// 描画オブジェクトのリサイズで、台紙は、開いたファイルから変わったことになる。
#[test]
fn resizing_a_drawing_leaves_unsaved_changes() {
    let mut model = opened_without_the_plugin();
    assert!(!model.has_unsaved_changes());

    resize(&mut model, ResizeHandle::Right, (700., 0.), (200., 100.));

    assert!(model.has_unsaved_changes());
}

// 描画オブジェクトのリサイズは、描き手の操作である。保存の失敗の表示は消える。
#[test]
fn resizing_a_drawing_forgets_a_failed_save() {
    let (mut model, _) = model_with_a_drawing();
    written(&mut model, false);
    assert!(model.has_save_failed());

    resize(&mut model, ResizeHandle::Right, (700., 0.), (200., 100.));

    assert!(!model.has_save_failed());
}

fn resize_freely(model: &mut Model, handle: ResizeHandle, to: (f32, f32)) {
    let fixed = fixed_of(model, handle);
    let effects = model
        .selected_drawing_mut()
        .expect("a drawing is selected")
        .handle(DrawingSelectedEvent::ResizedFreely {
            handle,
            x: to.0,
            y: to.1,
            fixed,
        });
    assert_eq!(effects, []);
}

// 比を保たないリサイズでは、描画オブジェクトの角のハンドルは、画像と同じく、つかんだ角を、届いた点へ動かす。幅と高さは、それぞれ変わり、10pxで止まる。つかんだ角の反対の角は動かない。
#[test]
fn corner_handle_of_a_drawing_follows_the_point_when_the_resize_is_free() {
    let mut model = opened_without_the_plugin();

    resize_freely(&mut model, ResizeHandle::TopRight, (620., 200.));
    assert_eq!(frames(&model), [(400., 200., 220., 250.)]);

    resize_freely(&mut model, ResizeHandle::BottomRight, (700., 0.));
    assert_eq!(frames(&model), [(400., 200., 300., 10.)]);
}

// 比を保たない描画オブジェクトのリサイズも、描き手の操作である。保存の失敗の表示は消える。
#[test]
fn resizing_a_drawing_freely_forgets_a_failed_save() {
    let (mut model, _) = model_with_a_drawing();
    written(&mut model, false);
    assert!(model.has_save_failed());

    resize_freely(&mut model, ResizeHandle::BottomRight, (700., 500.));

    assert!(!model.has_save_failed());
}

// リサイズした枠の大きさで、値の変更の`draw`が呼ばれる。
#[test]
fn draw_of_a_changed_value_after_a_resize_carries_the_resized_frame() {
    let (mut model, _) = model_with_a_drawing();
    resize_freely(&mut model, ResizeHandle::Right, (640., 0.));

    let effects = change_value(&mut model, "points", Value::Integer(8));

    assert_eq!(frames_of_draws(&effects), [FrameSize::new(240., 100.)]);
}

// 枠が16384より大きいときは、比を保ったまま、長い辺が16384になるまで縮めた大きさで、値の変更の`draw`が呼ばれる。
#[test]
fn draw_of_a_frame_larger_than_16384_carries_the_frame_shrunk_to_16384_with_its_ratio() {
    let (mut model, _) = model_with_a_drawing();
    resize_freely(&mut model, ResizeHandle::Right, (40_400., 0.));
    assert_eq!(frames(&model), [(400., 350., 40_000., 100.)]);

    let effects = change_value(&mut model, "points", Value::Integer(8));

    assert_eq!(frames_of_draws(&effects), [FrameSize::new(16384., 40.96)]);
}

// 高さが16384より大きい縦長の枠でも、比を保ったまま、長い辺が16384になるまで縮めた大きさで、値の変更の`draw`が呼ばれる。
#[test]
fn draw_of_a_tall_frame_larger_than_16384_carries_the_frame_shrunk_to_16384_with_its_ratio() {
    let (mut model, _) = model_with_a_drawing();
    resize_freely(&mut model, ResizeHandle::Bottom, (0., 40_350.));
    assert_eq!(frames(&model), [(400., 350., 200., 40_000.)]);

    let effects = change_value(&mut model, "points", Value::Integer(8));

    assert_eq!(frames_of_draws(&effects), [FrameSize::new(81.92, 16384.)]);
}

fn release(model: &mut Model, from: (f64, f64)) -> Vec<Effect> {
    model
        .selected_drawing_mut()
        .expect("a drawing is selected")
        .handle(DrawingSelectedEvent::ResizeEnded { from })
}

// ハンドルを離したとき、枠の大きさがドラッグの前と違えば、描画オブジェクトのプラグインバージョンと引数と今の枠の大きさで`draw`を呼ぶエフェクトが返る。エフェクトのプラグインは、ファイル名で探した、サブフォルダーつきの場所である。
#[test]
fn release_of_a_handle_after_a_size_change_calls_draw_with_the_current_frame_size() {
    let (mut model, added) = model_with_a_drawing();
    resize_freely(&mut model, ResizeHandle::Right, (640., 0.));

    let effects = release(&mut model, (200., 100.));

    assert_eq!(
        effects,
        [Effect::File(FileEffect::CallDraw {
            plugin: STAR.to_owned(),
            plugin_version: added.plugin_version(),
            arguments: added.arguments().to_vec(),
            frame: FrameSize::new(240., 100.),
        })]
    );
}

// 枠の幅がドラッグの前と0.01pxだけ違っても、ハンドルを離すと`draw`を呼ぶ。渡す枠の大きさは、丸めずに、枠の幅と高さのままである。
#[test]
fn release_after_a_change_of_a_hundredth_calls_draw_with_the_unrounded_frame_size() {
    let (mut model, _) = model_with_a_drawing();
    resize_freely(&mut model, ResizeHandle::Right, (600.01, 0.));

    let effects = release(&mut model, (200., 100.));

    assert_eq!(frames_of_draws(&effects), [FrameSize::new(200.01, 100.)]);
}

// ハンドルを離したとき、枠の大きさがドラッグの前と同じなら、`draw`を呼ばない。ドラッグの途中で大きさを変えても、同じ大きさに戻して離せば、呼ばない。
#[test]
fn release_of_a_handle_without_a_size_change_calls_nothing() {
    let (mut model, _) = model_with_a_drawing();
    resize(&mut model, ResizeHandle::Right, (640., 0.), (200., 100.));
    resize(&mut model, ResizeHandle::Right, (600., 0.), (200., 100.));

    let effects = release(&mut model, (200., 100.));

    assert_eq!(effects, []);
}

// プラグインがない、使えない、互換性がない描画オブジェクトでは、枠の大きさを変えてハンドルを離しても、`draw`を呼ばない。
#[test]
fn release_of_a_handle_of_a_drawing_without_a_usable_plugin_calls_nothing() {
    let cases = [
        ("missing", opened_without_the_plugin()),
        (
            "unusable",
            opened_with_a_failed_usage(UsageFailure::Unusable),
        ),
        (
            "incompatible",
            opened_with_a_failed_usage(UsageFailure::Incompatible),
        ),
    ];

    for (name, mut model) in cases {
        resize(&mut model, ResizeHandle::Right, (640., 0.), (200., 100.));

        let effects = release(&mut model, (200., 100.));

        assert_eq!(effects, [], "{name}");
    }
}

fn opened_with_a_failed_usage(failure: UsageFailure) -> Model {
    let (mut model, _) = model_with_a_drawing();
    let bytes = saved(&mut model);
    let mut opened = model_with_functions();
    open(&mut opened, bytes);
    let id = drawings_of(&opened)[0].id();
    click_drawing(&mut opened, id, 9);
    opened.handle(Event::UsageReturned(Err(failure)));
    opened
}

// ハンドルを離したときの`draw`が成功すると、描画オブジェクトのSVGが替わる。SVGの大きさが違っても、枠は離したときの大きさのままである。
#[test]
fn successful_draw_at_the_release_replaces_the_svg_but_not_the_frame() {
    let (mut model, added) = model_with_a_drawing();
    resize_freely(&mut model, ResizeHandle::Right, (640., 0.));
    release(&mut model, (200., 100.));

    let effects = model.handle(Event::DrawReturned(Ok(drawing(50., 60.))));

    assert_eq!(effects, []);
    assert_eq!(frames(&model), [(400., 350., 240., 100.)]);
    let [drawn] = &drawings_of(&model)[..] else {
        panic!("one drawing");
    };
    assert_eq!(drawn.svg(), Some(svg(50, 60).as_str()));
    assert_eq!(drawn.arguments(), added.arguments());
}

// ハンドルを離したときの`draw`が失敗すると、パネルにエラーが出る。描画オブジェクトの引数とSVGは変わらず、枠は離したときの大きさのままである。
#[test]
fn failed_draw_at_the_release_shows_the_failure_and_keeps_the_svg_and_the_frame() {
    let (mut model, added) = model_with_a_drawing();
    resize_freely(&mut model, ResizeHandle::Right, (640., 0.));
    release(&mut model, (200., 100.));

    model.handle(Event::DrawReturned(Err(DrawFailure::Failed)));

    assert_eq!(frames(&model), [(400., 350., 240., 100.)]);
    let [kept] = &drawings_of(&model)[..] else {
        panic!("one drawing");
    };
    assert_eq!(kept.svg(), added.svg());
    assert_eq!(kept.arguments(), added.arguments());
    let Some(DrawingPanel::Fields(inputs)) = model.drawing_panel() else {
        panic!("the panel shows the inputs");
    };
    assert_eq!(inputs.failure, Some(DrawFailure::Failed));
}

// 16384を超える枠でハンドルを離すと、値を変えたときと同じく、比を保って長い辺を16384に縮め、短い辺を0.01pxに丸めた大きさで`draw`を呼ぶ。
#[test]
fn release_of_a_frame_larger_than_16384_carries_the_frame_shrunk_to_16384() {
    let (mut model, _) = model_with_a_drawing();
    resize_freely(&mut model, ResizeHandle::Right, (40_400., 0.));

    let effects = release(&mut model, (200., 100.));

    assert_eq!(frames_of_draws(&effects), [FrameSize::new(16384., 40.96)]);
}

// 入力欄の値の変更の`draw`が失敗したあとで、ハンドルを離したときの`draw`が成功しても、パネルのエラーは残る。失敗した値は、描画オブジェクトの引数になっていないためである。絵は、離したときの`draw`のSVGに替わる。
#[test]
fn successful_draw_at_the_release_keeps_the_failure_of_a_changed_value() {
    let (mut model, _) = model_with_a_drawing();
    change_value(&mut model, "points", Value::Integer(8));
    model.handle(Event::DrawReturned(Err(DrawFailure::Failed)));
    resize(&mut model, ResizeHandle::Right, (640., 0.), (200., 100.));
    release(&mut model, (200., 100.));

    model.handle(Event::DrawReturned(Ok(drawing(50., 60.))));

    assert_eq!(drawings_of(&model)[0].svg(), Some(svg(50, 60).as_str()));
    let Some(DrawingPanel::Fields(inputs)) = model.drawing_panel() else {
        panic!("the panel shows the inputs");
    };
    assert_eq!(inputs.failure, Some(DrawFailure::Failed));
}

pub(super) fn frames_of_draws(effects: &[Effect]) -> Vec<Option<FrameSize>> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::File(FileEffect::CallDraw { frame, .. }) => Some(*frame),
            _ => None,
        })
        .collect()
}

// 16384まで縮めた短い辺は、0.01ピクセルに丸める。30000 x 100の枠では、短い辺は54.6133…で、54.61になる。
#[test]
fn shrunk_side_of_a_frame_larger_than_16384_is_rounded_to_a_hundredth_of_a_pixel() {
    let (mut model, _) = model_with_a_drawing();
    resize_freely(&mut model, ResizeHandle::Right, (30_400., 0.));
    assert_eq!(frames(&model), [(400., 350., 30_000., 100.)]);

    let effects = change_value(&mut model, "points", Value::Integer(8));

    assert_eq!(frames_of_draws(&effects), [FrameSize::new(16384., 54.61)]);
}

// 16384まで縮めた短い辺が1より小さくなるときは、短い辺を1にした大きさで、値の変更の`draw`が呼ばれる。
#[test]
fn draw_of_a_very_long_frame_carries_a_short_side_of_1() {
    let (mut model, _) = model_with_a_drawing();
    resize_freely(&mut model, ResizeHandle::Right, (400_400., 0.));
    resize_freely(&mut model, ResizeHandle::Bottom, (0., 0.));
    assert_eq!(frames(&model), [(400., 350., 400_000., 10.)]);

    let effects = change_value(&mut model, "points", Value::Integer(8));

    assert_eq!(frames_of_draws(&effects), [FrameSize::new(16384., 1.)]);
}
