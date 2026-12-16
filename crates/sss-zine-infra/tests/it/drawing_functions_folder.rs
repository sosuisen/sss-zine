use std::{
    cell::RefCell,
    io,
    path::{Path, PathBuf},
    rc::Rc,
};

use sss_zine_core::{Event, FileEffect};
use sss_zine_infra::Infra;
use tempfile::TempDir;

#[derive(Debug, PartialEq)]
struct Opened {
    folder: PathBuf,
    existed: bool,
}

fn infra_with_opener(
    settings_dir: &Path,
    answer: fn() -> io::Result<()>,
) -> (Infra, Rc<RefCell<Vec<Opened>>>) {
    let opened = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&opened);
    let infra = Infra::with_folder_opener(settings_dir, move |folder: &Path| {
        log.borrow_mut().push(Opened {
            folder: folder.to_owned(),
            existed: folder.is_dir(),
        });
        answer()
    });
    (infra, opened)
}

fn open(infra: &Infra) -> Option<Event> {
    infra.run(FileEffect::OpenDrawingFunctionsFolder)
}

// 描画関数のフォルダーを開くエフェクトで、設定のフォルダーの下のdrawing-functionsのフォルダーを開く関数が、1度呼ばれる。開けたと答える。
#[test]
fn opening_the_drawing_functions_folder_calls_the_opener_once() {
    let dir = TempDir::new().unwrap();
    let folder = dir.path().join("drawing-functions");
    std::fs::create_dir(&folder).unwrap();
    let (infra, opened) = infra_with_opener(dir.path(), || Ok(()));

    let answer = open(&infra);

    assert_eq!(
        answer,
        Some(Event::DrawingFunctionsFolderOpened { succeeded: true })
    );
    assert_eq!(
        *opened.borrow(),
        [Opened {
            folder,
            existed: true
        }]
    );
}

// 描画関数のフォルダーがまだないときは、作ってから、開く関数を呼ぶ。
#[test]
fn missing_drawing_functions_folder_is_made_before_it_is_opened() {
    let dir = TempDir::new().unwrap();
    let (infra, opened) = infra_with_opener(dir.path(), || Ok(()));

    let answer = open(&infra);

    assert_eq!(
        answer,
        Some(Event::DrawingFunctionsFolderOpened { succeeded: true })
    );
    assert_eq!(
        *opened.borrow(),
        [Opened {
            folder: dir.path().join("drawing-functions"),
            existed: true
        }]
    );
}

// フォルダーを開く関数が失敗すると、開けなかったと答える。
#[test]
fn failed_opener_is_answered_as_not_opened() {
    let dir = TempDir::new().unwrap();
    let (infra, opened) = infra_with_opener(dir.path(), || Err(io::Error::other("sample")));

    let answer = open(&infra);

    assert_eq!(
        answer,
        Some(Event::DrawingFunctionsFolderOpened { succeeded: false })
    );
    assert_eq!(opened.borrow().len(), 1);
}

// 描画関数のフォルダーを作れないときは、開く関数を呼ばず、開けなかったと答える。設定のフォルダーの場所にファイルがあるときに起きる。
#[test]
fn folder_that_cannot_be_made_is_not_opened() {
    let dir = TempDir::new().unwrap();
    let blocked = dir.path().join("blocked");
    std::fs::write(&blocked, "").unwrap();
    let (infra, opened) = infra_with_opener(&blocked, || Ok(()));

    let answer = open(&infra);

    assert_eq!(
        answer,
        Some(Event::DrawingFunctionsFolderOpened { succeeded: false })
    );
    assert_eq!(*opened.borrow(), []);
}
