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
