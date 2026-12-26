use std::thread;

use sss_zine_document::{
    Frame, Object, ReadZineError, RgbColor, ShadowBlur, ShadowOffset, Sheet, TextShadow,
    WritingMode, write_zine,
};
use sss_zine_render::{RenderError, RenderedPdf, render_pdf, render_sheet_pdf};

use super::support::{
    RED, drawing_object, image_object, plain, plain_image, sheet_of, text_object,
};

fn text_of(rendered: &RenderedPdf) -> String {
    String::from_utf8_lossy(rendered.pdf()).into_owned()
}

fn count(rendered: &RenderedPdf, part: &str) -> usize {
    text_of(rendered).matches(part).count()
}

fn position(bytes: &[u8], part: &[u8]) -> usize {
    bytes
        .windows(part.len())
        .position(|window| window == part)
        .expect("the PDF has the part")
}

fn plain_page_content(rendered: &RenderedPdf) -> String {
    let pdf = rendered.pdf();
    let start = position(pdf, b">> stream\n");
    assert!(
        !String::from_utf8_lossy(&pdf[..start]).contains("/Filter"),
        "the content of the page must be short enough to be written as plain text"
    );
    let stream = &pdf[start + b">> stream\n".len()..];
    String::from_utf8_lossy(&stream[..position(stream, b"\nendstream")]).into_owned()
}

fn heavy_svg() -> String {
    let mut svg = String::from(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="300" height="300" viewBox="0 0 300 300">"#,
    );
    for index in 0..900 {
        let (x, y) = ((index % 30) * 10, (index / 30) * 10);
        svg.push_str(&format!(
            r#"<rect x="{x}" y="{y}" width="8" height="8" fill="green"/>"#
        ));
    }
    svg.push_str("</svg>");
    svg
}

fn text_with_font(id: u64, family: Option<&str>) -> Object {
    let mut text = text_object(
        id,
        Frame::whole(10, 10, 80, 30),
        20,
        WritingMode::HorizontalTb,
        "あ",
    );
    text.set_font_family(family.map(str::to_owned));
    Object::Text(text)
}

// 台紙は、1ページのPDFになる。
#[test]
fn sheet_becomes_a_pdf_of_one_page() {
    let rendered = render_sheet_pdf(&sheet_of(480, 420, Vec::new()));

    assert!(rendered.pdf().starts_with(b"%PDF-"));
    assert_eq!(count(&rendered, "/Type /Page\n"), 1);
    assert_eq!(count(&rendered, "/Count 1\n"), 1);
}

// ページの大きさは、台紙のピクセルの寸法を、台紙のdpiでptにした値である。規定値でない台紙は144dpiなので、1pxが0.5ptになる。A4の規定値はA4の大きさに、はがきの規定値は、288dpiで、はがきの大きさになる。横置きでも同じである。
#[test]
fn page_has_the_size_of_the_sheet_at_its_dpi() {
    for (width, height, page) in [
        (480, 420, "[0 0 240 210]"),
        (1192, 1684, "[0 0 596 842]"),
        (1684, 1192, "[0 0 842 596]"),
        (1134, 1678, "[0 0 283.5 419.5]"),
        (1678, 1134, "[0 0 419.5 283.5]"),
        (1200, 1600, "[0 0 600 800]"),
    ] {
        let rendered = render_sheet_pdf(&sheet_of(width, height, Vec::new()));

        assert_eq!(
            count(&rendered, &format!("/MediaBox {page}\n")),
            1,
            "{width}x{height}: {}",
            text_of(&rendered)
        );
    }
}

// 同じ台紙からは、同じバイト列ができる。PDFには、日時も、題も、作者も入らない。
#[test]
fn same_sheet_gives_the_same_bytes_without_a_date() {
    let sheet = || {
        sheet_of(
            480,
            420,
            vec![
                plain_image(1, Frame::whole(10, 10, 50, 50), RED),
                drawing_object(2, Frame::whole(80, 80, 300, 300), &heavy_svg()),
            ],
        )
    };

    let first = render_sheet_pdf(&sheet());
    let second = render_sheet_pdf(&sheet());

    assert_eq!(first.pdf(), second.pdf());
    for key in ["/CreationDate", "/ModDate", "/Title", "/Author"] {
        assert_eq!(count(&first, key), 0, "{key}");
    }
}

// 文字は、画像ではなく、フォントを埋め込んだ文字として入る。
#[test]
fn text_is_in_the_pdf_as_text_with_its_font() {
    let rendered = render_sheet_pdf(&sheet_of(100, 80, vec![text_with_font(1, None)]));

    assert!(count(&rendered, "/Type /Font\n") >= 1);
    assert!(count(&rendered, "/FontDescriptor") >= 1);
    assert_eq!(count(&rendered, "/Subtype /Image"), 0);
}

// 軽い描画オブジェクトも、重い描画オブジェクトも、PDFには画像ではなくベクターで入る。
#[test]
fn light_and_heavy_drawing_objects_are_vectors_in_the_pdf() {
    let light = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20"><rect width="20" height="20" fill="green"/></svg>"#;
    for svg in [light.to_owned(), heavy_svg()] {
        let sheet = sheet_of(
            400,
            400,
            vec![drawing_object(1, Frame::whole(20, 20, 300, 300), &svg)],
        );
        let empty = render_sheet_pdf(&sheet_of(400, 400, Vec::new()));

        let rendered = render_sheet_pdf(&sheet);

        assert_eq!(count(&rendered, "/Subtype /Image"), 0);
        assert!(rendered.pdf().len() > empty.pdf().len());
    }
}

// 画像のオブジェクトは、枠が小さくても、元のピクセルの数のまま入る。
#[test]
fn image_object_keeps_its_own_pixels_in_a_smaller_frame() {
    let image = image_object(1, Frame::whole(10, 10, 20, 15), &plain(200, 150, RED));

    let rendered = render_sheet_pdf(&sheet_of(100, 80, vec![image]));

    assert_eq!(count(&rendered, "/Subtype /Image"), 1);
    assert_eq!(count(&rendered, "/Width 200\n"), 1);
    assert_eq!(count(&rendered, "/Height 150\n"), 1);
}

// 非表示のオブジェクトは、PDFに入らない。
#[test]
fn hidden_object_is_not_in_the_pdf() {
    let mut hidden = plain_image(1, Frame::whole(10, 10, 50, 50), RED);
    hidden.set_visible(false);

    let rendered = render_sheet_pdf(&sheet_of(100, 80, vec![hidden]));

    assert_eq!(count(&rendered, "/Subtype /Image"), 0);
}

// 機械にないフォントの名前は、PNGの書き出しと同じに、名前の順に、1つずつ知らされる。そのフォントの文字は、既定のフォントで入るので、PDFの中のフォントの数は、既定のフォントだけの台紙と同じである。
#[test]
fn fonts_that_the_machine_does_not_have_are_reported_as_the_png_export_does() {
    let sheet: Sheet = sheet_of(
        100,
        80,
        vec![
            text_with_font(1, Some("No Such Font 4d1f B")),
            text_with_font(2, Some("No Such Font 4d1f A")),
            text_with_font(3, None),
        ],
    );

    let rendered = render_sheet_pdf(&sheet);

    assert_eq!(
        rendered.missing_fonts(),
        ["No Such Font 4d1f A", "No Such Font 4d1f B"]
    );
    let with_default_font = render_sheet_pdf(&sheet_of(
        100,
        80,
        (1..=3).map(|id| text_with_font(id, None)).collect(),
    ));
    assert_eq!(
        count(&rendered, "/Type /Font\n"),
        count(&with_default_font, "/Type /Font\n")
    );
    assert_eq!(
        count(&rendered, "/BaseFont /"),
        count(&with_default_font, "/BaseFont /")
    );
    assert_eq!(
        render_sheet_pdf(&sheet_of(100, 80, Vec::new())).missing_fonts(),
        [""; 0]
    );
}

// いくつものスレッドが同時にPDFを作っても、同じ台紙からは同じバイト列ができる。
#[test]
fn pdfs_made_on_many_threads_at_once_have_the_same_bytes() {
    let make = || render_sheet_pdf(&sheet_of(100, 80, vec![text_with_font(1, None)]));
    let alone = make();

    let threads: Vec<_> = (0..8)
        .map(|_| thread::spawn(move || (0..20).map(|_| make()).collect::<Vec<_>>()))
        .collect();

    let different = threads
        .into_iter()
        .flat_map(|thread| thread.join().unwrap())
        .filter(|together| together.pdf() != alone.pdf())
        .count();
    assert_eq!(different, 0);
}

// 台紙の中身は、台紙の1pxがページの上で1dpi分の1インチになるように、縮めて描かれる。144dpiの台紙は0.5倍に、288dpiの台紙は0.25倍になる。台紙の左上は、ページの左上である。
#[test]
fn sheet_is_drawn_smaller_to_fill_the_page() {
    for (width, height, transform) in [
        (480, 420, ".5 0 0 -.5 0 210 cm\n"),
        (1134, 1678, ".25 0 0 -.25 0 419.5 cm\n"),
    ] {
        let rendered = render_sheet_pdf(&sheet_of(width, height, Vec::new()));

        let content = plain_page_content(&rendered);
        assert!(content.starts_with(transform), "{content}");
        assert!(
            content.contains(&format!("0 0 {width} {height} re\n")),
            "{content}"
        );
    }
}

// PDFのバイト列は、写さずに取り出せる。デバッグの文字には、バイト列ではなく、バイトの数と、ないフォントの名前が出る。
#[test]
fn rendered_pdf_gives_its_bytes_and_a_short_debug_text() {
    let rendered = render_sheet_pdf(&sheet_of(
        100,
        80,
        vec![text_with_font(1, Some("No Such Font 4d1f A"))],
    ));
    let bytes = rendered.pdf().to_vec();

    let debug = format!("{rendered:?}");

    assert_eq!(
        debug,
        format!(
            "RenderedPdf {{ pdf_bytes: {}, missing_fonts: [\"No Such Font 4d1f A\"] }}",
            bytes.len()
        )
    );
    assert_eq!(rendered.into_pdf(), bytes);
}

// 文字の影のぼかしは、画像として入る。その画像は、台紙の1pxが1画素の細かさである。288dpiの台紙でも、72dpiの粗さにはならない。
#[test]
fn blur_of_a_text_shadow_is_a_picture_as_fine_as_the_sheet() {
    let mut text = text_object(
        1,
        Frame::whole(100, 100, 900, 400),
        200,
        WritingMode::HorizontalTb,
        "ああ",
    );
    text.set_shadow(TextShadow::new(
        true,
        ShadowOffset::new(8).unwrap(),
        ShadowOffset::new(8).unwrap(),
        ShadowBlur::new(10).unwrap(),
        RgbColor::new(255, 0, 0),
    ));

    let rendered = render_sheet_pdf(&sheet_of(1134, 1678, vec![Object::Text(text)]));

    let pdf = text_of(&rendered);
    let widths: Vec<u32> = pdf
        .split("/Width ")
        .skip(1)
        .filter_map(|rest| rest.split_whitespace().next()?.parse().ok())
        .collect();
    assert!(!widths.is_empty(), "{pdf}");
    assert!(widths.iter().all(|width| *width >= 300), "{widths:?}");
}

// 保存のファイルからは、その台紙から作るPDFと同じバイト列ができる。
#[test]
fn save_file_gives_the_same_pdf_as_its_sheet() {
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20"><rect width="20" height="20" fill="green"/></svg>"#;
    let sheet = sheet_of(
        400,
        300,
        vec![drawing_object(1, Frame::whole(20, 20, 200, 200), svg)],
    );
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("sample.zine");
    std::fs::write(&file, write_zine(&sheet, None)).unwrap();

    let rendered = render_pdf(&file).unwrap();

    assert_eq!(rendered, render_sheet_pdf(&sheet));
    assert_ne!(rendered, render_sheet_pdf(&sheet_of(400, 300, Vec::new())));
}

// ないファイルやフォルダーを渡すと、PNGのときと同じに、読めなかったというエラーになる。
#[test]
fn missing_file_and_folder_are_read_errors_for_a_pdf() {
    let folder = tempfile::tempdir().unwrap();

    for path in [folder.path().join("sample.zine"), folder.path().to_owned()] {
        let error = render_pdf(&path).unwrap_err();

        assert!(matches!(error, RenderError::Read(_)), "{error:?}");
    }
}

// .zineのファイルでないものを渡すと、PNGのときと同じに、ドキュメントのクレートのエラーを持つエラーになる。
#[test]
fn file_that_is_not_a_zine_is_an_invalid_zine_error_for_a_pdf() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("sample.zine");
    std::fs::write(&file, "sample").unwrap();

    let error = render_pdf(&file).unwrap_err();

    assert!(
        matches!(error, RenderError::InvalidZine(ReadZineError::Invalid)),
        "{error:?}"
    );
}
