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
