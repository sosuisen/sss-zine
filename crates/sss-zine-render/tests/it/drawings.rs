use sss_zine_document::{DrawingObject, Frame, Object};
use sss_zine_render::{Resources, bitmap_pixels, render_sheet_png, svg_reads};

use super::support::{BLUE, GREEN, Picture, RED, WHITE, assert_color, drawing_object, sheet_of};

fn svg(width: u32, height: u32, body: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">{body}</svg>"#
    )
}

fn drawing(frame: Frame, svg: &str) -> DrawingObject {
    let Object::Drawing(drawing) = drawing_object(1, frame, svg) else {
        unreachable!()
    };
    drawing
}

fn two_colors() -> String {
    svg(
        20,
        20,
        r#"<rect width="10" height="20" fill="red"/><rect x="10" width="10" height="20" fill="blue"/>"#,
    )
}

// 描画オブジェクトのSVGは、枠の位置と大きさに描かれる。枠の外には、描かれない。
#[test]
fn svg_of_a_drawing_object_is_drawn_in_its_frame() {
    let drawing = drawing_object(
        1,
        Frame::whole(20, 10, 40, 30),
        &svg(20, 20, r#"<rect width="20" height="20" fill="green"/>"#),
    );

    let mut picture = Picture::of_object(&drawing, 1.);

    assert_color(&mut picture, (40, 25), GREEN);
    assert_color(&mut picture, (22, 12), GREEN);
    assert_color(&mut picture, (57, 37), GREEN);
    assert_color(&mut picture, (17, 25), WHITE);
    assert_color(&mut picture, (63, 25), WHITE);
    assert_color(&mut picture, (40, 43), WHITE);
}

// SVGは、枠の幅と高さに合わせて、縦横比を保たずに引き伸ばされる。
#[test]
fn svg_is_stretched_to_the_frame() {
    let drawing = drawing_object(1, Frame::whole(10, 10, 160, 20), &two_colors());

    let mut picture = Picture::of_object(&drawing, 1.);

    assert_color(&mut picture, (50, 20), RED);
    assert_color(&mut picture, (130, 20), BLUE);
    assert_color(&mut picture, (50, 33), WHITE);
}

// SVGからはみ出した図形は、枠の外には描かれない。
#[test]
fn shape_that_leaves_the_svg_is_not_drawn_outside_the_frame() {
    let drawing = drawing_object(
        1,
        Frame::whole(40, 40, 40, 40),
        &svg(
            20,
            20,
            r#"<rect x="-20" y="-20" width="60" height="60" fill="red"/>"#,
        ),
    );

    let mut picture = Picture::of_object(&drawing, 1.);

    assert_color(&mut picture, (60, 60), RED);
    assert_color(&mut picture, (35, 60), WHITE);
    assert_color(&mut picture, (85, 60), WHITE);
    assert_color(&mut picture, (60, 85), WHITE);
}

// 読めないSVGの描画オブジェクトは、何も描かれない。
#[test]
fn drawing_object_with_an_unreadable_svg_draws_nothing() {
    let drawing = drawing_object(1, Frame::whole(20, 10, 40, 30), "<svg");

    let mut picture = Picture::of_object(&drawing, 1.);

    assert!(picture.ink(|color| color != WHITE).is_none());
}

fn many_rects() -> String {
    let rects: String = (0..600)
        .map(|index| {
            format!(
                r#"<rect x="{}" width="1" height="20" fill="red"/>"#,
                index % 10
            )
        })
        .collect();
    svg(
        20,
        20,
        &format!(r#"{rects}<rect x="10" width="10" height="20" fill="blue"/>"#),
    )
}

// 図形の多い重い描画オブジェクトも、軽いものと同じ位置と大きさに描かれる。
#[test]
fn heavy_drawing_object_is_drawn_in_its_frame_too() {
    let drawing = drawing_object(1, Frame::whole(10, 10, 160, 20), &many_rects());
    let sheet = sheet_of(200, 40, vec![drawing]);

    let mut picture = Picture::of_sheet(&sheet, 1.);

    assert_color(&mut picture, (50, 20), RED);
    assert_color(&mut picture, (130, 20), BLUE);
    assert_color(&mut picture, (50, 33), WHITE);
    assert_color(&mut picture, (5, 20), WHITE);
}

// 同じリソースで台紙を2回描いても、描画オブジェクトは同じ絵になる。SVGを変えると、新しい絵になる。
#[test]
fn drawing_object_follows_its_svg_when_the_sheet_is_drawn_again() {
    let resources = Resources::with_system_fonts();
    let mut picture = Picture::new(200, 40);
    let frame = Frame::whole(10, 10, 160, 20);
    for body in [many_rects(), two_colors()] {
        let sheet = sheet_of(200, 40, vec![drawing_object(1, frame, &body)]);
        picture.draw_sheet(&sheet, 1., &resources);
        picture.draw_sheet(&sheet, 1., &resources);
        assert_color(&mut picture, (50, 20), RED);
        assert_color(&mut picture, (130, 20), BLUE);
    }
    let green = svg(20, 20, r#"<rect width="20" height="20" fill="green"/>"#);
    let sheet = sheet_of(200, 40, vec![drawing_object(1, frame, &green)]);

    picture.draw_sheet(&sheet, 1., &resources);

    assert_color(&mut picture, (50, 20), GREEN);
    assert_color(&mut picture, (130, 20), GREEN);
}

// 描画オブジェクトのサムネイルは、渡した大きさの中に、枠の縦横比を保って、左上から描かれる。
#[test]
fn thumbnail_of_a_drawing_object_keeps_the_ratio_of_the_frame() {
    let drawing = drawing(Frame::whole(0, 0, 200, 100), &two_colors());
    let resources = Resources::with_system_fonts();
    let mut picture = Picture::new(60, 60);

    resources.draw_drawing_thumbnail(picture.canvas(), &drawing, (40., 40.), 1.);

    assert_color(&mut picture, (10, 10), RED);
    assert_color(&mut picture, (30, 10), BLUE);
    assert_color(&mut picture, (10, 18), RED);
    assert_color(&mut picture, (10, 23), WHITE);
    assert_color(&mut picture, (43, 10), WHITE);
}

// サムネイルは、1単位あたりの画素の数に合わせた細かさで描かれる。1単位が4画素のキャンバスでは、色の境目が、1画素の幅でくっきり分かれる。
#[test]
fn thumbnail_is_as_fine_as_the_pixels_of_the_canvas() {
    let corner = svg(
        20,
        20,
        r#"<rect width="20" height="20" fill="blue"/><rect width="10" height="5" fill="red"/>"#,
    );
    let drawing = drawing(Frame::whole(0, 0, 200, 100), &corner);
    let resources = Resources::with_system_fonts();
    let mut picture = Picture::new(200, 200);
    picture.canvas().scale((4., 4.));

    resources.draw_drawing_thumbnail(picture.canvas(), &drawing, (40., 40.), 4.);

    assert_color(&mut picture, (79, 10), RED);
    assert_color(&mut picture, (80, 10), BLUE);
    assert_color(&mut picture, (40, 19), RED);
    assert_color(&mut picture, (40, 20), BLUE);
}

// リソースは、描画オブジェクトのSVGが読めて描けるかどうかを答える。
#[test]
fn resources_tell_whether_the_svg_of_a_drawing_object_can_be_drawn() {
    let resources = Resources::with_system_fonts();
    let frame = Frame::whole(0, 0, 40, 40);

    assert!(resources.has_picture(&drawing(frame, &two_colors())));
    assert!(!resources.has_picture(&drawing(frame, "<svg")));
}

// 台紙を通さずに描くときも、同じリソースで、SVGを変えた描画オブジェクトは新しい絵になる。
#[test]
fn drawing_object_drawn_alone_follows_its_svg() {
    let resources = Resources::with_system_fonts();
    let mut picture = Picture::new(200, 40);
    let frame = Frame::whole(10, 10, 160, 20);
    picture.draw_object(&drawing_object(1, frame, &two_colors()), 1., &resources);
    assert_color(&mut picture, (50, 20), RED);
    let green = svg(20, 20, r#"<rect width="20" height="20" fill="green"/>"#);

    picture.draw_object(&drawing_object(1, frame, &green), 1., &resources);

    assert_color(&mut picture, (50, 20), GREEN);
    assert_color(&mut picture, (130, 20), GREEN);
}

// 幅か高さがちょうど1画素の描画オブジェクトは、描かれる。1画素に満たないものは、描かれない。
#[test]
fn drawing_object_is_drawn_when_its_frame_is_at_least_one_pixel() {
    let red = svg(20, 20, r#"<rect width="20" height="20" fill="red"/>"#);
    let narrow = drawing_object(1, Frame::whole(20, 10, 1, 20), &red);
    let low = drawing_object(1, Frame::whole(20, 10, 20, 1), &red);

    assert_color(&mut Picture::of_object(&narrow, 1.), (20, 20), RED);
    assert_color(&mut Picture::of_object(&low, 1.), (30, 10), RED);
    for thin in [narrow, low] {
        let mut picture = Picture::of_object(&thin, 0.4);
        assert!(picture.ink(|color| color != WHITE).is_none());
    }
}

// PNGの書き出しでは、台紙の外にはみ出した描画オブジェクトの、台紙の外の部分は、ビットマップに描かない。左に半分はみ出した100px四方の重い絵は、台紙の上の50pxに、端をなめらかにつなぐための1pxを足した、51px×100pxのビットマップに描かれ、台紙の上の右半分の絵は、そのまま書き出される。
#[test]
fn png_export_draws_only_the_part_of_a_drawing_on_the_sheet() {
    let drawing = drawing_object(1, Frame::whole(-50, 0, 100, 100), &many_rects());
    let sheet = sheet_of(100, 100, vec![drawing]);
    let before = bitmap_pixels();

    let rendered = render_sheet_png(&sheet, 1.).unwrap();

    assert_eq!(bitmap_pixels() - before, 51 * 100);
    let png = image::load_from_memory(rendered.png()).unwrap().to_rgb8();
    assert_eq!(png.get_pixel(25, 50).0, BLUE);
    assert_eq!(png.get_pixel(75, 50).0, WHITE);
}

fn heavy_checks() -> String {
    let rects: String = (0..400)
        .map(|index| {
            let (x, y) = (index % 20, index / 20);
            let color = if (x + y) % 2 == 0 { "red" } else { "blue" };
            format!(r#"<rect x="{x}" y="{y}" width="1" height="1" fill="{color}"/>"#)
        })
        .collect();
    svg(20, 20, &format!("{rects}{}", "<g/>".repeat(500)))
}

// 台紙よりずっと大きな描画オブジェクトのPNGの絵は、台紙の上の部分だけを描いても、絵全体を描いて重ねたときと同じになる。台紙の端の画素も同じである。台紙の4倍の幅の枠では、ビットマップは4分の1に縮めて描かれ、台紙の上の25px四方の部分に、端をなめらかにつなぐための1pxずつを足した大きさになる。
#[test]
fn png_of_a_drawing_much_larger_than_the_sheet_is_the_same_as_the_whole_picture() {
    for (frame, part) in [
        (Frame::whole(-200, -200, 400, 400), 27 * 27),
        (Frame::whole(-130, -170, 400, 400), 28 * 28),
    ] {
        let sheet = sheet_of(100, 100, vec![drawing_object(1, frame, &heavy_checks())]);
        let mut whole = Picture::of_sheet(&sheet, 1.);
        let before = bitmap_pixels();

        let rendered = render_sheet_png(&sheet, 1.).unwrap();

        assert_eq!(bitmap_pixels() - before, part, "{frame:?}");

        let png = image::load_from_memory(rendered.png()).unwrap().to_rgb8();
        let differing: Vec<(u32, u32)> = png
            .enumerate_pixels()
            .filter(|(x, y, pixel)| pixel.0 != whole.color_at(*x as i32, *y as i32))
            .map(|(x, y, _)| (x, y))
            .collect();
        assert_eq!(differing, [], "{frame:?}");
    }
}

// 同じSVGの文字列から作り直した描画オブジェクトは、SVGを読み直さない。保存したファイルを開き直したときのように、SVGの文字列を共有していなくても、中身が同じなら、前に読んだ絵を使う。
#[test]
fn drawing_made_again_from_the_same_svg_is_not_read_again() {
    let resources = Resources::with_system_fonts();
    let frame = Frame::whole(0, 0, 40, 40);
    resources.prepare(&sheet_of(
        40,
        40,
        vec![drawing_object(1, frame, &two_colors())],
    ));
    let reads = svg_reads();

    resources.prepare(&sheet_of(
        40,
        40,
        vec![drawing_object(1, frame, &two_colors())],
    ));

    assert_eq!(svg_reads(), reads);
}
