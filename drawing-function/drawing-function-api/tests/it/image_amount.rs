use drawing_function_api::check_svg_limits;

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(bytes: &[u8]) -> String {
    let mut text = String::new();
    for chunk in bytes.chunks(3) {
        let group = chunk.iter().enumerate().fold(0_u32, |group, (at, byte)| {
            group | u32::from(*byte) << (16 - 8 * at)
        });
        for at in 0..4 {
            if at <= chunk.len() {
                text.push(char::from(BASE64[(group >> (18 - 6 * at) & 63) as usize]));
            } else {
                text.push('=');
            }
        }
    }
    text
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    bytes.extend(width.to_be_bytes());
    bytes.extend(height.to_be_bytes());
    bytes.extend([8, 6, 0, 0, 0, 0, 0, 0, 0]);
    bytes
}

fn data_url(image: &[u8]) -> String {
    format!("data:image/png;base64,{}", base64(image))
}

fn svg(body: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="10" height="10">{body}</svg>"#
    )
}

fn image_element(image: &[u8]) -> String {
    format!(
        r#"<image width="10" height="10" href="{}"/>"#,
        data_url(image)
    )
}

// 埋め込まれたPNGの`<image>`は、自分の1に、画素の数を400で割って切り上げた数を足す。
#[test]
fn an_embedded_png_adds_its_pixels_divided_by_400_rounded_up() {
    assert_eq!(
        check_svg_limits(&svg(&image_element(&png(20, 20)))),
        Ok(1 + 1 + 1)
    );
    assert_eq!(
        check_svg_limits(&svg(&image_element(&png(37, 23)))),
        Ok(1 + 1 + 3)
    );
    assert_eq!(
        check_svg_limits(&svg(&image_element(&png(256, 256)))),
        Ok(1 + 1 + 164)
    );
}

fn amount_of(image: &[u8]) -> Result<u32, drawing_function_api::SvgProblem> {
    check_svg_limits(&svg(&image_element(image))).map(|amount| amount - 2)
}

fn jpeg(width: u16, height: u16, start_of_frame: u8, before: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0xff, 0xd8];
    bytes.extend(before);
    bytes.extend([0xff, start_of_frame, 0, 17, 8]);
    bytes.extend(height.to_be_bytes());
    bytes.extend(width.to_be_bytes());
    bytes.extend([3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1]);
    bytes
}

fn app_segment(length: u16) -> Vec<u8> {
    let mut bytes = vec![0xff, 0xe1];
    bytes.extend(length.to_be_bytes());
    bytes.extend(vec![0xc0; usize::from(length) - 2]);
    bytes
}

// JPEGは、区切りを順にたどり、幅と高さを持つ区切り（SOF0、SOF2など）から読む。前に写真の情報の区切りがあっても読む。
#[test]
fn a_jpeg_gives_the_size_in_its_start_of_frame_after_other_segments() {
    assert_eq!(amount_of(&jpeg(37, 23, 0xc0, &[])), Ok(3));
    assert_eq!(amount_of(&jpeg(256, 256, 0xc2, &[])), Ok(164));
    let exif = [app_segment(40_000), vec![0xff, 0xff], app_segment(3)].concat();
    assert_eq!(amount_of(&jpeg(256, 256, 0xc1, &exif)), Ok(164));
}

fn riff(chunk: &[u8]) -> Vec<u8> {
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((u32::try_from(chunk.len()).unwrap() + 4).to_le_bytes());
    bytes.extend(b"WEBP");
    bytes.extend(chunk);
    bytes
}

fn vp8(width: u16, height: u16) -> Vec<u8> {
    let mut bytes = b"VP8 \x12\0\0\0\x10\x02\0\x9d\x01\x2a".to_vec();
    bytes.extend((width | 0x4000).to_le_bytes());
    bytes.extend((height | 0xc000).to_le_bytes());
    bytes
}

fn vp8l(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = b"VP8L\x05\0\0\0\x2f".to_vec();
    bytes.extend(((width - 1) | (height - 1) << 14 | 0x8000_0000).to_le_bytes());
    bytes
}

fn vp8x(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = b"VP8X\x0a\0\0\0\x10\0\0\0".to_vec();
    bytes.extend(&(width - 1).to_le_bytes()[..3]);
    bytes.extend(&(height - 1).to_le_bytes()[..3]);
    bytes
}

// WebPは、VP8、VP8L、VP8Xのどの形でも、幅と高さを読む。VP8Xは、キャンバスの幅と高さである。
#[test]
fn a_webp_gives_its_size_in_each_of_its_three_forms() {
    assert_eq!(amount_of(&riff(&vp8(37, 23))), Ok(3));
    assert_eq!(amount_of(&riff(&vp8l(37, 23))), Ok(3));
    assert_eq!(amount_of(&riff(&vp8x(256, 256))), Ok(164));
    assert_eq!(amount_of(&riff(&vp8x(16_384, 1))), Ok(41));
}

fn gif(width: u16, height: u16) -> Vec<u8> {
    let mut bytes = b"GIF89a".to_vec();
    bytes.extend(width.to_le_bytes());
    bytes.extend(height.to_le_bytes());
    bytes.extend([0, 0, 0]);
    bytes
}

fn bmp(header: &[u8]) -> Vec<u8> {
    let mut bytes = b"BM\0\0\0\0\0\0\0\0\0\0\0\0".to_vec();
    bytes.extend((u32::try_from(header.len()).unwrap() + 4).to_le_bytes());
    bytes.extend(header);
    bytes
}

fn info_header(width: i32, height: i32) -> Vec<u8> {
    [
        &width.to_le_bytes()[..],
        &height.to_le_bytes(),
        &[1, 0, 24, 0],
        &[0; 24],
    ]
    .concat()
}

// BMPは、見出しの幅と高さを読む。上から下に並ぶ画像の、負の高さも読む。古い12バイトの見出しも読む。
#[test]
fn a_bmp_gives_its_size_with_a_negative_height_and_with_the_old_header() {
    assert_eq!(amount_of(&bmp(&info_header(37, 23))), Ok(3));
    assert_eq!(amount_of(&bmp(&info_header(37, -23))), Ok(3));
    assert_eq!(amount_of(&bmp(&[37, 0, 23, 0, 1, 0, 24, 0])), Ok(3));
}

const LARGEST: u32 = 41_944;

fn amount_of_url(url: &str) -> Result<u32, drawing_function_api::SvgProblem> {
    check_svg_limits(&svg(&format!(r#"<image href="{url}"/>"#))).map(|amount| amount - 2)
}

// 5つの形式でないデータ、SVG、読めない見出し、幅か高さが0の画像、4096×4096を超える画像は、4096×4096の画像（41944）として数える。
#[test]
fn data_that_is_not_a_readable_image_of_the_five_formats_counts_as_4096_by_4096() {
    let svg_image = base64(br#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>"#);
    for url in [
        format!("data:text/plain;base64,{}", base64(b"hello")),
        format!("data:image/svg+xml;base64,{svg_image}"),
        format!("data:image/png;base64,{}", base64(&png(20, 20)[..20])),
        "data:image/png;base64,".to_owned(),
        "data:image/png;base64".to_owned(),
        data_url(&png(0, 20)),
        data_url(&png(20, 0)),
        data_url(&png(4097, 4096)),
        data_url(&png(u32::MAX, u32::MAX)),
    ] {
        assert_eq!(amount_of_url(&url), Ok(LARGEST), "{url:.60}");
    }
    assert_eq!(amount_of(&png(4096, 4096)), Ok(LARGEST));
    assert_eq!(amount_of(&png(4096, 4095)), Ok(LARGEST - 11));
}

// Base64で書かれていない値は、4096×4096の画像として数える。
#[test]
fn data_that_is_not_base64_counts_as_4096_by_4096() {
    let encoded = base64(&png(20, 20));
    for url in [
        format!("data:image/png,{encoded}"),
        "data:image/png,%89PNG%0D%0A%1A%0A".to_owned(),
        format!("data:image/png;base64,!{encoded}"),
        format!("data:image/png;base64,-{encoded}"),
        format!("data:{};base64,{encoded}", "x".repeat(300)),
    ] {
        assert_eq!(amount_of_url(&url), Ok(LARGEST), "{url:.60}");
    }
}

// 形式は、データの先頭のバイトで見分ける。`data:`のあとに書かれた種類は見ない。`data:`と`;base64`の大文字と小文字は、区別しない。
#[test]
fn the_format_is_told_by_the_first_bytes_and_the_letters_of_data_and_base64_may_be_capitals() {
    let encoded = base64(&png(37, 23));
    assert_eq!(
        amount_of_url(&format!("data:image/jpeg;base64,{encoded}")),
        Ok(3)
    );
    assert_eq!(amount_of_url(&format!("data:;base64,{encoded}")), Ok(3));
    assert_eq!(
        amount_of_url(&format!("DATA:image/png;BASE64,{encoded}")),
        Ok(3)
    );
}

// Skiaと同じく、データの中の空白は除き、`%xx`は戻してから読む。
#[test]
fn spaces_are_removed_and_percent_escapes_are_decoded_before_the_data_is_read() {
    let encoded = base64(&png(37, 23));
    let spaced: String = encoded
        .chars()
        .flat_map(|character| [character, '\n', ' '])
        .collect();
    let escaped: String = encoded
        .chars()
        .map(|character| format!("%{:02X}", u32::from(character)))
        .collect();
    assert_eq!(
        amount_of_url(&format!("data:image/png;base64,{spaced}")),
        Ok(3)
    );
    assert_eq!(
        amount_of_url(&format!("data:image/png;base64,{escaped}")),
        Ok(3)
    );
}

// 埋め込みの値は、どの属性の中でも、`style`の`url(data:...)`でも数える。1つの値に2つあれば、それぞれを数える。
#[test]
fn embedded_values_count_in_any_attribute_in_a_style_url_and_twice_in_one_value() {
    let url = data_url(&png(37, 23));
    assert_eq!(
        check_svg_limits(&svg(&format!(r#"<rect class="{url}"/>"#))),
        Ok(1 + 1 + 3)
    );
    assert_eq!(
        check_svg_limits(&svg(&format!(
            r#"<rect style="fill:url({url});filter:url({url})"/>"#
        ))),
        Ok(1 + 1 + 3 + 3)
    );
    assert_eq!(
        check_svg_limits(&svg(&format!(r#"<image href="{url} {url}"/>"#))),
        Ok(1 + 1 + 3 + 3)
    );
}

// 画像の量は、要素の描く量に入るので、`<use>`で参照するたびに足される。
#[test]
fn the_image_amount_is_added_again_for_each_use() {
    let image = format!(r#"<image id="i" href="{}"/>"#, data_url(&png(256, 256)));
    assert_eq!(
        check_svg_limits(&svg(&format!(
            r##"<defs>{image}</defs><use xlink:href="#i"/><use xlink:href="#i"/><use xlink:href="#i"/>"##
        ))),
        Ok(1 + 3 * (1 + 1 + 164))
    );
}

// 4096×4096の画像を3つ持つ要素は、上限を超える。1つの値に何千もの`data:`があっても、和は頭打ちになる。
#[test]
fn many_large_images_go_over_the_limit_without_overflowing() {
    let url = data_url(&png(4096, 4096));
    assert_eq!(
        check_svg_limits(&svg(&format!(
            r#"<image href="{url}"/><image href="{url}"/>"#
        ))),
        Ok(1 + 2 * (1 + LARGEST))
    );
    assert_eq!(
        check_svg_limits(&svg(&format!(r#"<image href="{url} {url} {url}"/>"#))),
        Err(drawing_function_api::SvgProblem::TooMuchToDraw)
    );
    assert_eq!(
        check_svg_limits(&svg(&format!(
            r#"<image href="{}"/>"#,
            "data:".repeat(100_000)
        ))),
        Err(drawing_function_api::SvgProblem::TooMuchToDraw)
    );
}

fn signatures() -> impl proptest::strategy::Strategy<Value = Vec<u8>> {
    use proptest::prelude::*;
    prop::sample::select(vec![
        b"\x89PNG\r\n\x1a\n".to_vec(),
        vec![0xff, 0xd8, 0xff],
        b"GIF89a".to_vec(),
        b"BM".to_vec(),
        b"RIFF\0\0\0\0WEBPVP8X".to_vec(),
        b"RIFF\0\0\0\0WEBPVP8 ".to_vec(),
        b"RIFF\0\0\0\0WEBPVP8L".to_vec(),
        Vec::new(),
    ])
}

proptest::proptest! {
    // どんなバイトの画像でも、画像1つの量は1から41944で、数える処理はpanicしない。
    #[test]
    fn the_amount_of_one_image_is_from_1_to_41944_for_any_bytes(
        signature in signatures(),
        rest in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..64),
    ) {
        let amount = amount_of(&[signature, rest].concat()).unwrap();
        proptest::prop_assert!((1..=LARGEST).contains(&amount));
    }

    // `data:`のあとがどんな文字でも、数える処理はpanicせず、画像1つの量は1から41944である。
    #[test]
    fn the_amount_of_one_embedded_value_is_from_1_to_41944_for_any_text(text in "[^\"<&:]{0,200}") {
        let amount = check_svg_limits(&svg(&format!(r#"<rect class="data:{text}"/>"#))).unwrap();
        proptest::prop_assert!((1..=LARGEST).contains(&(amount - 2)));
    }
}

// JPEGの区切りの間に、区切りでないバイトか`FF 00`があれば、4096×4096として数える。libjpegは、それを飛ばして先を読むので、たどり方がずれ、偽の幅と高さを読まないためである。
#[test]
fn a_jpeg_with_bytes_between_its_segments_counts_as_4096_by_4096() {
    let hidden_small_frame = [0xff, 0xc0, 0, 11, 8, 0, 1, 0, 1, 1, 1, 0x11, 0];
    let large_frame = jpeg(4096, 4096, 0xc0, &[])[2..].to_vec();
    let mut stuffed = vec![0xff, 0xd8, 0xff, 0x00, 0x00, 0x19];
    stuffed.extend(&large_frame);
    stuffed.extend([0xff, 0xfe, 0, 15]);
    stuffed.extend(hidden_small_frame);
    let mut junk = vec![0xff, 0xd8, 0x12];
    junk.extend(&large_frame);

    assert_eq!(amount_of(&stuffed), Ok(LARGEST));
    assert_eq!(amount_of(&junk), Ok(LARGEST));
}

fn gif_with_a_first_image(
    logical_screen: (u16, u16),
    image: (u16, u16, u16, u16),
    before: &[u8],
) -> Vec<u8> {
    let mut bytes = gif(logical_screen.0, logical_screen.1);
    bytes[10] = 0x81;
    bytes.extend([0; 12]);
    bytes.extend(before);
    bytes.push(0x2c);
    for value in [image.0, image.1, image.2, image.3] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend([0, 2, 2, 0x4c, 0x01, 0, 0x3b]);
    bytes
}

// GIFは、Skiaと同じく、論理画面と1枚目の画像の両方が収まる幅と高さを読む。1枚目の画像の前の拡張のブロックは、飛ばす。1枚目の画像までたどれなければ、4096×4096として数える。
#[test]
fn a_gif_gives_the_size_that_holds_its_logical_screen_and_its_first_image() {
    let extension = [
        0x21, 0xf9, 4, 0, 0, 0, 0, 0, 0x21, 0xfe, 3, b'a', b'b', b'c', 2, b'd', b'e', 0,
    ];
    assert_eq!(
        amount_of(&gif_with_a_first_image((37, 23), (0, 0, 37, 23), &[])),
        Ok(3)
    );
    assert_eq!(
        amount_of(&gif_with_a_first_image(
            (1, 1),
            (0, 0, 256, 256),
            &extension
        )),
        Ok(164)
    );
    assert_eq!(
        amount_of(&gif_with_a_first_image((1, 1), (4095, 4095, 1, 1), &[])),
        Ok(LARGEST)
    );
    assert_eq!(
        amount_of(&gif_with_a_first_image((256, 1), (0, 0, 1, 256), &[])),
        Ok(164)
    );
    assert_eq!(amount_of(&gif(37, 23)), Ok(LARGEST));
}

// 形式の見出しが途中で食い違うもの（PNGの署名、GIFの版、RIFFの種類、WebPの区切り、BMPの負の幅）と、Base64でない`%`は、4096×4096として数える。
#[test]
fn headers_that_go_wrong_halfway_and_bad_percent_escapes_count_as_4096_by_4096() {
    let mut not_png = png(37, 23);
    not_png[3] = b'X';
    let mut not_gif = gif_with_a_first_image((37, 23), (0, 0, 37, 23), &[]);
    not_gif[4] = b'8';
    let mut not_webp = riff(&vp8l(37, 23));
    not_webp[8..12].copy_from_slice(b"WAVE");
    let mut alpha = riff(&vp8l(37, 23));
    alpha[12..16].copy_from_slice(b"ALPH");
    for image in [
        not_png,
        not_gif,
        not_webp,
        alpha,
        bmp(&info_header(-37, 23)),
    ] {
        assert_eq!(amount_of(&image), Ok(LARGEST), "{image:?}");
    }
    let encoded = base64(&png(37, 23));
    for url in [
        format!("data:image/png;base64,%zz{encoded}"),
        "data:image/png;base64,%4".to_owned(),
    ] {
        assert_eq!(amount_of_url(&url), Ok(LARGEST), "{url:.60}");
    }
}

// JPEGの、長さを持たない区切り（RSTやTEM）は、飛ばして先を読む。
#[test]
fn a_jpeg_skips_the_segments_without_a_length() {
    assert_eq!(
        amount_of(&jpeg(37, 23, 0xc0, &[0xff, 0xd0, 0xff, 0x01])),
        Ok(3)
    );
}

// JPEGの、ハフマン表（DHT）などの区切りは、幅と高さを持つ区切りとして読まない。
#[test]
fn a_jpeg_does_not_read_a_huffman_table_as_its_frame() {
    let table = [0xff, 0xc4, 0, 5, 0, 0, 0];
    assert_eq!(amount_of(&jpeg(401, 1, 0xc0, &table)), Ok(2));
}

// 全体の色の表を持たないGIFは、表を飛ばさずに読む。
#[test]
fn a_gif_without_a_global_color_table_is_read_without_skipping_one() {
    let mut bytes = gif(1, 1);
    bytes.extend([0x2c, 0, 0, 0, 0]);
    bytes.extend(401_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    assert_eq!(amount_of(&bytes), Ok(2));
}

// WebPの幅と高さは、1を足して読む。400×1と401×1は、量が違う。
#[test]
fn webp_sizes_add_one_to_the_stored_values() {
    for (width, height, amount) in [(400, 1, 1), (401, 1, 2), (1, 401, 2)] {
        assert_eq!(amount_of(&riff(&vp8l(width, height))), Ok(amount));
        assert_eq!(amount_of(&riff(&vp8x(width, height))), Ok(amount));
    }
}

// Base64の`+`と`/`も、データとして読む。
#[test]
fn plus_and_slash_of_base64_are_read_as_data() {
    for character in ['+', '/'] {
        let width = (1..10_000)
            .find(|width| base64(&png(*width, 1)[..24]).contains(character))
            .unwrap();
        assert_eq!(
            amount_of(&png(width, 1)),
            Ok(width.div_ceil(400)),
            "{character}"
        );
    }
}
