//! The tests of the file access.

mod drawing_functions;
mod drawing_functions_folder;

use std::{
    fs,
    path::{Path, PathBuf},
};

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

fn file_names(dir: &TempDir) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn forbid_writing(file: &Path, forbidden: bool) {
    let target = if cfg!(windows) {
        file
    } else {
        file.parent().unwrap()
    };
    let mut permissions = fs::metadata(target).unwrap().permissions();
    permissions.set_readonly(forbidden);
    fs::set_permissions(target, permissions).unwrap();
}

// 保存のファイルを書けなかったときは、すでにあるファイルは、元の中身のままである。Windowsでは書き込みを禁じたファイルで、ほかのOSでは書き込みを禁じたフォルダーで確かめる。ほかのOSでは、書き込みを禁じたファイルも置き換えられるためである。フォルダーに、ほかのファイルは残らない。
#[test]
fn file_that_is_already_there_keeps_its_content_when_the_write_fails() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    fs::write(&path, [9, 9, 9, 9, 9]).unwrap();
    forbid_writing(&path, true);

    let answer = Infra::new(dir.path()).run(FileEffect::WriteSaveFile {
        path: path.clone(),
        bytes: vec![1, 2, 3],
    });

    forbid_writing(&path, false);
    assert_eq!(fs::read(&path).unwrap(), [9, 9, 9, 9, 9]);
    assert_eq!(file_names(&dir), ["sample.zine"]);
    assert_eq!(
        answer,
        Some(Event::SaveFileWritten {
            path,
            succeeded: false,
        })
    );
}

// 保存する場所がフォルダーのときは、書けなかったことが返る。フォルダーは、元のままで、ほかのファイルは残らない。
#[test]
fn save_file_is_not_written_over_a_folder() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    fs::create_dir(&path).unwrap();

    let answer = Infra::new(dir.path()).run(FileEffect::WriteSaveFile {
        path: path.clone(),
        bytes: vec![1, 2, 3],
    });

    assert!(path.is_dir());
    assert_eq!(file_names(&dir), ["sample.zine"]);
    assert_eq!(
        answer,
        Some(Event::SaveFileWritten {
            path,
            succeeded: false,
        })
    );
}

// 保存のファイルを書けたときは、フォルダーに、保存のファイルのほかのファイルは残らない。すでにあるファイルを置き換えたときも、同じである。
#[test]
fn written_save_file_leaves_no_other_file() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");

    for bytes in [vec![1, 2, 3], vec![4, 5]] {
        Infra::new(dir.path()).run(FileEffect::WriteSaveFile {
            path: path.clone(),
            bytes: bytes.clone(),
        });

        assert_eq!(fs::read(&path).unwrap(), bytes);
        assert_eq!(file_names(&dir), ["sample.zine"]);
    }
}

fn write_png_file(dir: &TempDir, path: &Path, bytes: &[u8]) -> Option<Event> {
    Infra::new(dir.path()).run(FileEffect::WriteExportFile {
        path: path.to_path_buf(),
        bytes: bytes.to_vec(),
    })
}

fn export_file_written(path: &Path, succeeded: bool) -> Option<Event> {
    Some(Event::ExportFileWritten {
        path: path.to_path_buf(),
        succeeded,
    })
}

// PNGのファイルを書くエフェクトを実行すると、中身がその場所に書かれ、書けたことが、同じパスと一緒に、イベントで返る。フォルダーに、ほかのファイルは残らない。
#[test]
fn png_file_is_written_and_answered_as_written() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.png");

    let answer = write_png_file(&dir, &path, &[1, 2, 3]);

    assert_eq!(fs::read(&path).unwrap(), [1, 2, 3]);
    assert_eq!(file_names(&dir), ["sample.png"]);
    assert_eq!(answer, export_file_written(&path, true));
}

// すでにあるPNGのファイルは、新しい中身に置き換わる。フォルダーに、ほかのファイルは残らない。
#[test]
fn png_file_replaces_the_file_that_is_already_there() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.png");
    fs::write(&path, [9, 9, 9, 9, 9]).unwrap();

    let answer = write_png_file(&dir, &path, &[1, 2, 3]);

    assert_eq!(fs::read(&path).unwrap(), [1, 2, 3]);
    assert_eq!(file_names(&dir), ["sample.png"]);
    assert_eq!(answer, export_file_written(&path, true));
}

// PNGのファイルを書けなかったときは、書けなかったことが、同じパスと一緒に、イベントで返る。フォルダーのない場所で確かめる。フォルダーは作られない。
#[test]
fn png_file_that_cannot_be_written_is_answered_as_failed() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("missing").join("sample.png");

    let answer = write_png_file(&dir, &path, &[1, 2, 3]);

    assert!(!dir.path().join("missing").exists());
    assert_eq!(answer, export_file_written(&path, false));
}

// PNGのファイルを書けなかったときは、すでにあるファイルは、元の中身のままである。Windowsでは書き込みを禁じたファイルで、ほかのOSでは書き込みを禁じたフォルダーで確かめる。ほかのOSでは、書き込みを禁じたファイルも置き換えられるためである。フォルダーに、ほかのファイルは残らない。
#[test]
fn png_file_that_is_already_there_keeps_its_content_when_the_write_fails() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.png");
    fs::write(&path, [9, 9, 9, 9, 9]).unwrap();
    forbid_writing(&path, true);

    let answer = write_png_file(&dir, &path, &[1, 2, 3]);

    forbid_writing(&path, false);
    assert_eq!(fs::read(&path).unwrap(), [9, 9, 9, 9, 9]);
    assert_eq!(file_names(&dir), ["sample.png"]);
    assert_eq!(answer, export_file_written(&path, false));
}

fn read_save_file(path: &Path, max_size: u64) -> Option<Event> {
    Infra::new(path.parent().unwrap()).run(FileEffect::ReadSaveFile {
        path: path.to_path_buf(),
        max_size,
    })
}

fn save_file_read(path: &Path, bytes: Option<Vec<u8>>) -> Option<Event> {
    Some(Event::SaveFileRead {
        path: path.to_path_buf(),
        bytes,
    })
}

// 保存のファイルを読むエフェクトを実行すると、ファイルの中身が、同じパスと一緒に、イベントで返る。大きさが上限より小さいファイルも、上限とちょうど同じファイルも、読まれる。
#[test]
fn save_file_up_to_the_limit_is_read_and_answered_with_its_content() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    fs::write(&path, [1, 2, 3]).unwrap();

    for max_size in [4, 3] {
        let answer = read_save_file(&path, max_size);

        assert_eq!(
            answer,
            save_file_read(&path, Some(vec![1, 2, 3])),
            "{max_size}"
        );
    }
}

// 大きさが上限を1バイトでも超える保存のファイルには、中身のないイベントが返る。
#[test]
fn save_file_larger_than_the_limit_is_answered_without_content() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    fs::write(&path, [1, 2, 3, 4]).unwrap();

    for max_size in [3, 0] {
        let answer = read_save_file(&path, max_size);

        assert_eq!(answer, save_file_read(&path, None), "{max_size}");
    }
}

// 読めない保存のファイルには、中身のないイベントが返る。ファイルがないときと、その場所がフォルダーのときである。
#[test]
fn save_file_that_cannot_be_read_is_answered_without_content() {
    let dir = TempDir::new().unwrap();
    let missing = dir.path().join("missing.zine");
    let folder = dir.path().join("folder.zine");
    fs::create_dir(&folder).unwrap();

    for path in [missing, folder] {
        let answer = read_save_file(&path, 100);

        assert_eq!(answer, save_file_read(&path, None), "{path:?}");
    }
}

// 中身のない保存のファイルは、空の中身と一緒に、イベントで返る。上限が0バイトでも同じである。
#[test]
fn empty_save_file_is_read_as_empty_content() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    fs::write(&path, []).unwrap();

    let answer = read_save_file(&path, 0);

    assert_eq!(answer, save_file_read(&path, Some(Vec::new())));
}

// 背景画像のファイルを読むエフェクトを実行すると、中身が、同じパスと一緒に、背景画像の中身のイベントで返る。
#[test]
fn background_image_file_is_read_and_answered_with_its_content() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.png");
    fs::write(&path, [1, 2, 3]).unwrap();

    let answer = Infra::new(dir.path()).run(FileEffect::ReadBackgroundImage { path: path.clone() });

    assert_eq!(
        answer,
        Some(Event::BackgroundImageRead {
            path,
            bytes: Some(vec![1, 2, 3]),
        })
    );
}

// 読めない背景画像のファイルには、中身のないイベントが返る。
#[test]
fn background_image_file_that_cannot_be_read_is_answered_without_content() {
    let dir = TempDir::new().unwrap();
    let path: PathBuf = dir.path().join("missing.png");

    let answer = Infra::new(dir.path()).run(FileEffect::ReadBackgroundImage { path: path.clone() });

    assert_eq!(
        answer,
        Some(Event::BackgroundImageRead { path, bytes: None })
    );
}

fn read_file_head(path: &Path, size: u64) -> Option<Event> {
    Infra::new(path.parent().unwrap()).run(FileEffect::ReadFileHead {
        path: path.to_path_buf(),
        at: Some((10., 20.)),
        size,
    })
}

fn file_head_read(path: &Path, bytes: Option<Vec<u8>>) -> Option<Event> {
    Some(Event::FileHeadRead {
        path: path.to_path_buf(),
        at: Some((10., 20.)),
        bytes,
    })
}

// ファイルの先頭を読むエフェクトを実行すると、先頭から指定の大きさまでの中身が、同じパスと同じ位置と一緒に、イベントで返る。
#[test]
fn head_of_a_file_is_read_up_to_the_size() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.dat");
    fs::write(&path, [1, 2, 3, 4, 5]).unwrap();

    assert_eq!(
        read_file_head(&path, 3),
        file_head_read(&path, Some(vec![1, 2, 3]))
    );
}

// 指定の大きさより短いファイルは、全体が返る。
#[test]
fn file_shorter_than_the_head_is_read_whole() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.dat");
    fs::write(&path, [1, 2]).unwrap();

    assert_eq!(
        read_file_head(&path, 3),
        file_head_read(&path, Some(vec![1, 2]))
    );
}

// 読めないファイルの先頭には、中身のないイベントが返る。
#[test]
fn head_of_a_file_that_cannot_be_read_is_answered_without_content() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("missing.dat");

    assert_eq!(read_file_head(&path, 3), file_head_read(&path, None));
}

// 背景画像のファイルの先頭を読むエフェクトを実行すると、先頭から指定の大きさまでの中身が、同じパスと一緒に、イベントで返る。読めないファイルには、中身のないイベントが返る。
#[test]
fn head_of_a_background_image_is_read_up_to_the_size() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.dat");
    fs::write(&path, [1, 2, 3, 4, 5]).unwrap();
    let missing = dir.path().join("missing.dat");
    let infra = Infra::new(dir.path());

    let read = |path: &Path| {
        infra.run(FileEffect::ReadBackgroundImageHead {
            path: path.to_path_buf(),
            size: 3,
        })
    };

    assert_eq!(
        read(&path),
        Some(Event::BackgroundImageHeadRead {
            path: path.clone(),
            bytes: Some(vec![1, 2, 3]),
        })
    );
    assert_eq!(
        read(&missing),
        Some(Event::BackgroundImageHeadRead {
            path: missing.clone(),
            bytes: None,
        })
    );
}
