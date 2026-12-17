//! The tests of the command line of sss-zine.

use std::{ffi::OsString, path::Path};

use sss_zine::file_to_open;

fn command_line(args: &[&str]) -> Vec<OsString> {
    ["sss-zine"]
        .iter()
        .chain(args)
        .map(OsString::from)
        .collect()
}

// 起動のときに引数がなければ、開くファイルはない。
#[test]
fn no_file_is_opened_without_an_argument() {
    assert_eq!(file_to_open(command_line(&[]), Path::new("/work")), None);
}

// 1つ目の引数の絶対パスが、開くファイルになる。
#[test]
fn absolute_path_of_the_first_argument_is_the_file_to_open() {
    let file = std::env::temp_dir().join("sample.zine");

    let opened = file_to_open(command_line(&[file.to_str().unwrap()]), Path::new("work"));

    assert_eq!(opened, Some(file));
}
