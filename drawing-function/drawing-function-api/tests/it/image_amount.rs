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

// WebPは、VP8、VP8L、VP8Xのどの形でも、幅と高さを読む。VP8Xは、画面全体の幅と高さである。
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

// GIFは、画面全体の幅と高さを読む。
#[test]
fn a_gif_gives_the_size_of_its_screen() {
    assert_eq!(amount_of(&gif(37, 23)), Ok(3));
    assert_eq!(
        amount_of(&[b"GIF87a".as_slice(), &gif(256, 256)[6..]].concat()),
        Ok(164)
    );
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
