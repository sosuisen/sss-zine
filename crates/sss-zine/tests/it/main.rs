//! The tests of what sss-zine decides around its window.

mod ime_cursor_area;
mod ime_in_fields;
mod rotate_cursor;
mod window_size;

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

// 相対のパスは、起動したときの作業フォルダーから読む。
#[test]
fn relative_path_is_read_from_the_working_folder() {
    let work = std::env::temp_dir().join("work");

    let opened = file_to_open(command_line(&["sample.zine"]), &work);

    assert_eq!(opened, Some(work.join("sample.zine")));
}

// macOSが渡す`-psn_`の引数は、ファイルとして扱わない。
#[test]
fn process_serial_number_of_macos_is_not_a_file_to_open() {
    let opened = file_to_open(command_line(&["-psn_0_12345"]), Path::new("work"));

    assert_eq!(opened, None);
}

// macOSが渡す`-psn_`の引数の後ろにあるファイルの引数が、開くファイルになる。
#[test]
fn argument_after_the_process_serial_number_is_the_file_to_open() {
    let work = std::env::temp_dir().join("work");

    let opened = file_to_open(command_line(&["-psn_0_12345", "sample.zine"]), &work);

    assert_eq!(opened, Some(work.join("sample.zine")));
}

// 引数が2つ以上あるときは、1つ目だけを開く。
#[test]
fn only_the_first_of_two_arguments_is_opened() {
    let work = std::env::temp_dir().join("work");

    let opened = file_to_open(command_line(&["first.zine", "second.zine"]), &work);

    assert_eq!(opened, Some(work.join("first.zine")));
}

// UTF-8でないファイル名も、そのまま開くファイルになる。
#[test]
fn name_that_is_not_utf8_is_opened_as_it_is() {
    let work = std::env::temp_dir().join("work");
    let name = name_that_is_not_utf8();

    let opened = file_to_open([OsString::from("sss-zine"), name.clone()], &work);

    assert_eq!(opened, Some(work.join(name)));
}

#[cfg(windows)]
fn name_that_is_not_utf8() -> OsString {
    use std::os::windows::ffi::OsStringExt;
    let lone_surrogate = 0xD800;
    let rest = ".zine".encode_utf16();
    OsString::from_wide(
        &std::iter::once(lone_surrogate)
            .chain(rest)
            .collect::<Vec<_>>(),
    )
}

#[cfg(unix)]
fn name_that_is_not_utf8() -> OsString {
    use std::os::unix::ffi::OsStringExt;
    OsString::from_vec(b"\xff.zine".to_vec())
}
