use serde_json::{Value, json};
use sss_zine_document::{MAX_SAVE_FILE_SIZE, ReadZineError, Rotation, read_zine};

use super::opacity::file_with_looks;

// 角度は、10分の1度を1とする整数から作られる。-179.9度から180度までが、角度になる。
#[test]
fn rotation_is_made_from_tenths_of_a_degree() {
    for tenths in [0, 1, -1, 125, -900, 1800, -1799] {
        let rotation = Rotation::new(tenths).unwrap();

        assert_eq!(rotation.tenths(), tenths, "{tenths}");
        assert_eq!(rotation.degrees(), f64::from(tenths) / 10., "{tenths}");
    }
}

// -180度は、180度の角度になる。2つは、同じ向きだからである。
#[test]
fn minus_180_degrees_is_180_degrees() {
    assert_eq!(Rotation::new(-1800), Rotation::new(1800));
    assert_eq!(Rotation::new(-1800).unwrap().tenths(), 1800);
}

// -180度より小さい数と、180度より大きい数は、角度にならない。
#[test]
fn tenths_outside_the_range_are_not_a_rotation() {
    for tenths in [1801, -1801, 3600, i32::MAX, i32::MIN] {
        assert!(Rotation::new(tenths).is_err(), "{tenths}");
    }
}

// 角度は、入力欄の文字列から作られる。小数は1桁まで読む。負の数と、全角の数字、負号、小数点も読む。
#[test]
fn rotation_is_parsed_from_the_text_of_the_field() {
    for (text, tenths) in [
        ("0", 0),
        ("45", 450),
        ("12.5", 125),
        ("-90", -900),
        ("-0.5", -5),
        ("0.0", 0),
        ("-0", 0),
        ("180", 1800),
        ("180.0", 1800),
        ("-179.9", -1799),
        ("007", 70),
        ("１２．５", 125),
        ("－９０", -900),
    ] {
        assert_eq!(Rotation::parse(text).unwrap().tenths(), tenths, "{text:?}");
    }
}

// 欄の-180は、180度の角度になる。
#[test]
fn text_of_minus_180_is_parsed_as_180_degrees() {
    for text in ["-180", "-180.0"] {
        assert_eq!(Rotation::parse(text).unwrap().tenths(), 1800, "{text:?}");
    }
}

// 範囲の外の数、小数が2桁以上ある数、数でない文字列は、角度にならない。
#[test]
fn text_that_is_not_a_number_of_the_range_with_one_decimal_is_not_a_rotation() {
    for text in [
        "",
        " ",
        "-",
        ".",
        "5.",
        ".5",
        "-.5",
        "180.1",
        "-180.1",
        "181",
        "-181",
        "360",
        "1.25",
        "1.00",
        "1.2.3",
        "+5",
        "--5",
        "5-",
        " 5",
        "5 ",
        "1e2",
        "abc",
        "12a",
        "1.a",
        "65536",
        "4294967296",
        "99999999999999999999",
    ] {
        assert!(Rotation::parse(text).is_err(), "{text:?}");
    }
}

// どの角度も、度を表す文字列にして読み直すと、同じ角度になる。
#[test]
fn every_rotation_is_parsed_back_from_its_degrees() {
    for tenths in Rotation::MIN + 1..=Rotation::MAX {
        let rotation = Rotation::new(tenths).unwrap();

        let text = rotation.degrees().to_string();

        assert_eq!(Rotation::parse(&text), Ok(rotation), "{text:?}");
    }
}

// 角度の既定の値は、0度である。
#[test]
fn zero_rotation_is_0_degrees() {
    assert_eq!(Rotation::ZERO.tenths(), 0);
}

fn rotations_read(file: &[u8]) -> Vec<i32> {
    read_zine(file, MAX_SAVE_FILE_SIZE)
        .unwrap()
        .objects()
        .iter()
        .map(|object| object.rotation().tenths())
        .collect()
}

// 角度の項目がない古いファイルと、角度がnullの項目は、0度として読み解ける。
#[test]
fn file_without_rotation_or_with_null_is_read_as_not_rotated() {
    let without = file_with_looks("rotation", [None, None, None]);
    let null = file_with_looks(
        "rotation",
        [Some(Value::Null), Some(json!(30.5)), Some(Value::Null)],
    );

    assert_eq!(rotations_read(&without), [0, 0, 0]);
    assert_eq!(rotations_read(&null), [0, 305, 0]);
}

// 角度が-180のファイルは、180度として読み解ける。180と、-179.9も読み解ける。
#[test]
fn rotation_of_minus_180_is_read_as_180() {
    let file = file_with_looks(
        "rotation",
        [Some(json!(-180)), Some(json!(180)), Some(json!(-179.9))],
    );

    assert_eq!(rotations_read(&file), [1800, 1800, -1799]);
}

// 角度が、-180から180までの、小数1桁までの数でないファイルは、読み解けない。範囲の外の数、小数2桁の数、文字列、真偽値で確かめる。画像、テキスト、描画のどのオブジェクトの項目でも同じである。
#[test]
fn file_with_a_rotation_out_of_its_range_or_step_is_refused() {
    for rotation in [
        json!(180.1),
        json!(-180.1),
        json!(360),
        json!(12.55),
        json!(0.01),
        json!("12"),
        json!(true),
    ] {
        for kind in 0..3 {
            let mut rotations = [None, None, None];
            rotations[kind] = Some(rotation.clone());
            let file = file_with_looks("rotation", rotations);

            assert_eq!(
                read_zine(&file, MAX_SAVE_FILE_SIZE).unwrap_err(),
                ReadZineError::Invalid,
                "{rotation} at {kind}"
            );
        }
    }
}
