use drawing_function_api::{FieldType, UsageInfo, Value, limits};
use serde_json::json;
use sss_zine_core::{Event, Model};

use super::drawing::{
    argument, change_value, click_drawing, drawing, drawings_of, field, model_with_functions, svg,
};
use super::drawing_file::open;
use super::reading::zip_of;
use super::saving::{entry, saved};

fn file_with_svg(svg: &str) -> Vec<u8> {
    let manifest = json!({
        "version": 1,
        "sheet": { "width": 1200, "height": 1600 },
        "objects": [{
            "type": "drawing",
            "x": 1, "y": 2, "width": 20, "height": 10,
            "plugin": "shapes/star.wasm",
            "plugin_version": 1,
            "arguments": [{ "name": "fill", "type": "color", "value": "ffd700ff" }],
            "file": "drawings/1.svg"
        }]
    });
    zip_of(&[
        ("manifest.json", manifest.to_string().into_bytes()),
        ("drawings/1.svg", svg.as_bytes().to_vec()),
    ])
}

fn long_svg() -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10">{}</svg>"#,
        " ".repeat(limits::SVG_BYTES)
    )
}

// 保存のファイルのSVGが長さの上限を超えると、開いた描画オブジェクトは絵を持たない。枠、プラグイン、プラグインバージョン、引数は戻る。
#[test]
fn drawing_with_a_too_long_svg_opens_without_a_picture() {
    let mut model = model_with_functions();

    open(&mut model, file_with_svg(&long_svg()));

    let [opened] = &drawings_of(&model)[..] else {
        panic!("one drawing is opened");
    };
    assert_eq!(
        (
            opened.svg(),
            opened.x(),
            opened.y(),
            opened.width(),
            opened.height(),
            opened.plugin(),
            opened.plugin_version(),
            opened.arguments(),
        ),
        (
            None,
            1.,
            2.,
            20.,
            10.,
            "shapes/star.wasm",
            1,
            &[argument("fill", Value::Color("ffd700ff".to_owned()))][..],
        )
    );
}

fn opened_svg(svg: &str) -> Option<String> {
    let mut model = model_with_functions();
    open(&mut model, file_with_svg(svg));
    drawings_of(&model)[0].svg().map(str::to_owned)
}

// 入れ子の深さが上限を超えたSVGの描画オブジェクトも、開くと絵を持たない。
#[test]
fn drawing_with_a_too_deep_svg_opens_without_a_picture() {
    let deep = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10">{}{}</svg>"#,
        "<g>".repeat(limits::SVG_DEPTH),
        "</g>".repeat(limits::SVG_DEPTH)
    );

    assert_eq!(opened_svg(&deep), None);
}

// XMLとして壊れているSVGは、XMLとしては検証せず、開いた描画オブジェクトは、そのSVGを絵として持つ。
#[test]
fn drawing_with_a_broken_svg_keeps_it_as_its_picture() {
    let broken = r#"<svg width="20" height="10"><g></svg>"#;

    assert_eq!(opened_svg(broken), Some(broken.to_owned()));
}

fn opened_with_a_long_svg() -> Model {
    let mut model = model_with_functions();
    open(&mut model, file_with_svg(&long_svg()));
    model
}

// 絵を持たない描画オブジェクトを保存し直すと、開いたSVGが、そのままファイルに入る。
#[test]
fn saving_again_keeps_an_svg_over_the_limits() {
    let mut model = opened_with_a_long_svg();

    let bytes = saved(&mut model);

    assert_eq!(entry(&bytes, "drawings/1.svg"), long_svg().into_bytes());
}

// 絵を持たない描画オブジェクトの引数を変えて`draw`が成功すると、新しいSVGを絵として持つ。
#[test]
fn successful_draw_gives_the_picture_back() {
    let mut model = opened_with_a_long_svg();
    let id = drawings_of(&model)[0].id();
    click_drawing(&mut model, id, 9);
    model.handle(Event::UsageReturned(Ok(UsageInfo {
        plugin_version: 1,
        fields: vec![field(
            "fill",
            FieldType::Color {
                default: "000000FF".to_owned(),
            },
        )],
    })));
    change_value(&mut model, "fill", Value::Color("FF0000FF".to_owned()));

    model.handle(Event::DrawReturned(Ok(drawing(20., 10.))));

    assert_eq!(drawings_of(&model)[0].svg(), Some(svg(20, 10).as_str()));
}

// 描く量が上限を超えたSVGの描画オブジェクトも、開くと絵を持たない。長さの上限を超えたSVGと同じに扱う。
#[test]
fn drawing_with_an_svg_that_has_too_much_to_draw_opens_without_a_picture() {
    let heavy = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10">{}</svg>"#,
        "<g/>".repeat(limits::SVG_DRAWING as usize)
    );

    assert_eq!(opened_svg(&heavy), None);
}
