//! The tests of the file access.

use std::{fs, path::PathBuf};

use sss_zine_core::{Event, FileEffect};
use sss_zine_infra::Infra;
use tempfile::TempDir;

// 設定のファイルがまだないとき、設定の中身はない。
#[test]
fn settings_are_missing_before_they_are_written() {
    let dir = TempDir::new().unwrap();

    assert_eq!(Infra::new(dir.path()).read_settings(), None);
}

// 設定を書くエフェクトを実行すると、中身が設定のフォルダーのsettings.jsonに書かれ、次に読める。答えのイベントはない。
#[test]
fn written_settings_are_read_back() {
    let dir = TempDir::new().unwrap();
    let infra = Infra::new(dir.path());

    let answer = infra.run(FileEffect::WriteSettings("sample".to_owned()));

    assert_eq!(answer, None);
    assert_eq!(
        fs::read_to_string(dir.path().join("settings.json")).unwrap(),
        "sample"
    );
    assert_eq!(infra.read_settings().as_deref(), Some("sample"));
}

// 設定のフォルダーがまだないときは、設定を書くときに作られる。
#[test]
fn settings_folder_is_made_when_it_does_not_exist() {
    let dir = TempDir::new().unwrap();
    let infra = Infra::new(dir.path().join("deep").join(".sss-zine"));

    infra.run(FileEffect::WriteSettings("sample".to_owned()));

    assert_eq!(infra.read_settings().as_deref(), Some("sample"));
}

// 設定を書けなくても、エフェクトの実行は終わり、答えのイベントはない。設定のフォルダーの場所にファイルがあるときに起きる。
#[test]
fn settings_that_cannot_be_written_are_given_up() {
    let dir = TempDir::new().unwrap();
    let blocked = dir.path().join("blocked");
    fs::write(&blocked, "").unwrap();
    let infra = Infra::new(&blocked);

    let answer = infra.run(FileEffect::WriteSettings("sample".to_owned()));

    assert_eq!(answer, None);
    assert_eq!(infra.read_settings(), None);
}

// ファイルを読むエフェクトを実行すると、ファイルの中身が、同じパスと同じ位置と一緒に、イベントで返る。
#[test]
fn file_is_read_and_answered_with_its_content() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.dat");
    fs::write(&path, [1, 2, 3]).unwrap();

    let answer = Infra::new(dir.path()).run(FileEffect::ReadFile {
        path: path.clone(),
        at: Some((10., 20.)),
    });

    assert_eq!(
        answer,
        Some(Event::FileRead {
            path,
            at: Some((10., 20.)),
            bytes: Some(vec![1, 2, 3]),
        })
    );
}

// 読めないファイルには、中身のないイベントが返る。
#[test]
fn file_that_cannot_be_read_is_answered_without_content() {
    let dir = TempDir::new().unwrap();
    let path: PathBuf = dir.path().join("missing.dat");

    let answer = Infra::new(dir.path()).run(FileEffect::ReadFile {
        path: path.clone(),
        at: None,
    });

    assert_eq!(
        answer,
        Some(Event::FileRead {
            path,
            at: None,
            bytes: None,
        })
    );
}

// 保存のファイルを書くエフェクトを実行すると、中身がその場所に書かれ、書けたことが、同じパスと一緒に、イベントで返る。
#[test]
fn save_file_is_written_and_answered_as_written() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");

    let answer = Infra::new(dir.path()).run(FileEffect::WriteSaveFile {
        path: path.clone(),
        bytes: vec![1, 2, 3],
    });

    assert_eq!(fs::read(&path).unwrap(), [1, 2, 3]);
    assert_eq!(
        answer,
        Some(Event::SaveFileWritten {
            path,
            succeeded: true,
        })
    );
}

// すでにあるファイルは、新しい中身に置き換わる。
#[test]
fn save_file_replaces_the_file_that_is_already_there() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    fs::write(&path, [9, 9, 9, 9, 9]).unwrap();

    Infra::new(dir.path()).run(FileEffect::WriteSaveFile {
        path: path.clone(),
        bytes: vec![1, 2, 3],
    });

    assert_eq!(fs::read(&path).unwrap(), [1, 2, 3]);
}

// 保存のファイルを書けなかったときは、書けなかったことが、同じパスと一緒に、イベントで返る。フォルダーのない場所で確かめる。フォルダーは作られない。
#[test]
fn save_file_that_cannot_be_written_is_answered_as_failed() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("missing").join("sample.zine");

    let answer = Infra::new(dir.path()).run(FileEffect::WriteSaveFile {
        path: path.clone(),
        bytes: vec![1, 2, 3],
    });

    assert!(!dir.path().join("missing").exists());
    assert_eq!(
        answer,
        Some(Event::SaveFileWritten {
            path,
            succeeded: false,
        })
    );
}
