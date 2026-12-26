use std::{
    cell::{Cell, RefCell},
    fs,
    future::poll_fn,
    path::PathBuf,
    rc::Rc,
    task::Poll,
};

use freya_testing::prelude::*;
use sss_zine_core::ExportKind;
use sss_zine_document::{MAX_SAVE_FILE_SIZE, read_zine};
use sss_zine_ui::FileDialogs;
use tempfile::TempDir;

use super::sheet_view::{
    drop_files, label_area, png, sheet_area, show_sheet_with_dialogs, toolbar_area,
};
use super::text::{click, press_add_text};

const SAVE: &str = "保存";
const SAVE_FAILED: &str = "保存できませんでした";

#[derive(Clone, Default)]
pub(super) struct FakeDialog {
    asked: Rc<RefCell<Vec<String>>>,
    answer: Rc<RefCell<Option<PathBuf>>>,
    open_asked: Rc<Cell<usize>>,
    open_answer: Rc<RefCell<Option<PathBuf>>>,
    export_asked: Rc<RefCell<Vec<String>>>,
    export_kinds_asked: Rc<RefCell<Vec<ExportKind>>>,
    export_answer: Rc<RefCell<Option<PathBuf>>>,
    answers_taken: Rc<Cell<usize>>,
    background_asked: Rc<Cell<usize>>,
    background_answer: Rc<RefCell<Option<PathBuf>>>,
    background_held: Rc<Cell<bool>>,
    open_held: Rc<Cell<bool>>,
}

impl FakeDialog {
    pub(super) fn answering(path: PathBuf) -> Self {
        let dialog = Self::default();
        *dialog.answer.borrow_mut() = Some(path);
        dialog
    }

    pub(super) fn answer(&self, path: PathBuf) {
        *self.answer.borrow_mut() = Some(path);
    }

    pub(super) fn opening(path: PathBuf) -> Self {
        let dialog = Self::default();
        dialog.open(Some(path));
        dialog
    }

    pub(super) fn open(&self, path: Option<PathBuf>) {
        *self.open_answer.borrow_mut() = path;
    }

    pub(super) fn exporting(path: PathBuf) -> Self {
        let dialog = Self::default();
        dialog.export(Some(path));
        dialog
    }

    pub(super) fn export(&self, path: Option<PathBuf>) {
        *self.export_answer.borrow_mut() = path;
    }

    pub(super) fn choosing_background(path: PathBuf) -> Self {
        let dialog = Self::default();
        dialog.background(Some(path));
        dialog
    }

    pub(super) fn background(&self, path: Option<PathBuf>) {
        *self.background_answer.borrow_mut() = path;
    }

    pub(super) fn hold_background(&self, is_held: bool) {
        self.background_held.set(is_held);
    }

    pub(super) fn hold_open(&self, is_held: bool) {
        self.open_held.set(is_held);
    }

    pub(super) fn background_asked(&self) -> usize {
        self.background_asked.get()
    }

    pub(super) fn dialogs(&self) -> FileDialogs {
        let save = self.clone();
        let open = self.clone();
        let export = self.clone();
        let background = self.clone();
        FileDialogs::new(
            move |default_name| {
                save.asked.borrow_mut().push(default_name);
                let answer = save.answer.borrow().clone();
                let answers_taken = save.answers_taken.clone();
                async move {
                    answers_taken.set(answers_taken.get() + 1);
                    answer
                }
            },
            move || {
                open.open_asked.set(open.open_asked.get() + 1);
                let answer = open.open_answer.borrow().clone();
                let answers_taken = open.answers_taken.clone();
                let held = open.open_held.clone();
                async move {
                    poll_fn(|context| {
                        if held.get() {
                            context.waker().wake_by_ref();
                            Poll::Pending
                        } else {
                            Poll::Ready(())
                        }
                    })
                    .await;
                    answers_taken.set(answers_taken.get() + 1);
                    answer
                }
            },
            move |kind, default_name| {
                export.export_kinds_asked.borrow_mut().push(kind);
                export.export_asked.borrow_mut().push(default_name);
                let answer = export.export_answer.borrow().clone();
                let answers_taken = export.answers_taken.clone();
                async move {
                    answers_taken.set(answers_taken.get() + 1);
                    answer
                }
            },
            move || {
                background
                    .background_asked
                    .set(background.background_asked.get() + 1);
                let answer = background.background_answer.borrow().clone();
                let held = background.background_held.clone();
                async move {
                    poll_fn(|context| {
                        if held.get() {
                            context.waker().wake_by_ref();
                            Poll::Pending
                        } else {
                            Poll::Ready(())
                        }
                    })
                    .await;
                    answer
                }
            },
        )
    }

    pub(super) fn asked(&self) -> Vec<String> {
        self.asked.borrow().clone()
    }

    pub(super) fn export_asked(&self) -> Vec<String> {
        self.export_asked.borrow().clone()
    }

    pub(super) fn export_kinds_asked(&self) -> Vec<ExportKind> {
        self.export_kinds_asked.borrow().clone()
    }

    pub(super) fn open_asked(&self) -> usize {
        self.open_asked.get()
    }

    pub(super) fn answers_taken(&self) -> usize {
        self.answers_taken.get()
    }
}

pub(super) fn show(dir: &TempDir, dialog: &FakeDialog) -> TestingRunner {
    show_sheet_with_dialogs(dir.path(), (1024., 768.), (600, 400), 1., dialog.dialogs())
}

pub(super) fn press_save(runner: &mut TestingRunner) {
    let button = label_area(runner, |text| text == SAVE).expect("missing the save button");
    click(runner, button.center());
}

pub(super) fn says_that_the_save_failed(runner: &TestingRunner) -> bool {
    label_area(runner, |text| text == SAVE_FAILED).is_some()
}

pub(super) fn file_names(dir: &TempDir) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

// ツールバーの左の端に、「新規作成」のボタンがある。ボタンは、台紙より上にある。
#[test]
fn new_sheet_button_is_at_the_left_end_of_the_toolbar() {
    let dir = TempDir::new().unwrap();
    let runner = show(&dir, &FakeDialog::default());

    let save =
        label_area(&runner, |text| text == "新規作成").expect("missing the new sheet button");
    let sheet = sheet_area(&runner);

    assert!(save.left < 40., "{save:?}");
    assert!(save.bottom() <= sheet.top, "{save:?} {sheet:?}");
}

// 「保存」を押すと、保存する場所を尋ねるダイアログが、「無題.zine」を既定のファイル名にして出る。押す前は、出ない。押すたびに出る。
#[test]
fn pressing_save_shows_the_save_dialog_every_time() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show(&dir, &dialog);
    assert_eq!(dialog.asked(), [""; 0]);

    press_save(&mut runner);
    assert_eq!(dialog.asked(), ["無題.zine"]);

    press_save(&mut runner);
    assert_eq!(dialog.asked(), ["無題.zine", "無題.zine"]);
}

// ダイアログで場所を選ぶと、その場所に保存のファイルが書かれる。ファイルを読み解くと、画面の台紙と同じサイズで、ドロップした画像がある。画面には、何も表示されない。
#[test]
fn chosen_place_gets_the_save_file() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("sample.zine");
    let dialog = FakeDialog::answering(path.clone());
    let mut runner = show(&dir, &dialog);
    let file = png(dir.path(), "sample.png", 200, 100);
    let center = sheet_area(&runner).center();
    drop_files(&mut runner, &[file], center);

    press_save(&mut runner);

    let sheet = read_zine(&fs::read(&path).unwrap(), MAX_SAVE_FILE_SIZE).unwrap();
    assert_eq!((sheet.size().width(), sheet.size().height()), (600, 400));
    let image = sheet.objects()[0].as_image().unwrap();
    assert_eq!((image.width(), image.height()), (200., 100.));
    assert_eq!(image.file_name(), "sample.png");
    assert!(!says_that_the_save_failed(&runner));
}

// ダイアログを取り消すと、ファイルは書かれず、画面には、何も表示されない。ダイアログは1回出て、画面は、その取り消しの答えを受け取っている。取り消しの後も、画面は動く。場所を選んで保存すると、ファイルが書かれる。
#[test]
fn cancelled_dialog_saves_nothing() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::default();
    let mut runner = show(&dir, &dialog);

    press_save(&mut runner);

    assert_eq!(dialog.asked().len(), 1);
    assert_eq!(dialog.answers_taken(), 1);
    assert_eq!(file_names(&dir), ["settings.json"]);
    assert!(!says_that_the_save_failed(&runner));

    *dialog.answer.borrow_mut() = Some(dir.path().join("sample.zine"));
    press_save(&mut runner);

    assert_eq!(dialog.answers_taken(), 2);
    assert_eq!(file_names(&dir), ["sample.zine", "settings.json"]);
}

// 保存のファイルを書けなかったときは、ツールバーのすぐ下に「保存できませんでした」と表示される。フォルダーのない場所を選んで確かめる。押す前は、表示されない。表示は台紙より上にあり、ツールバーの高さも台紙の位置も変わらない。
#[test]
fn failed_save_is_told_below_the_toolbar() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("missing").join("sample.zine"));
    let mut runner = show(&dir, &dialog);
    let toolbar = toolbar_area(&runner);
    let sheet = sheet_area(&runner);
    assert!(!says_that_the_save_failed(&runner));

    press_save(&mut runner);

    let message = label_area(&runner, |text| text == SAVE_FAILED).expect("missing the message");
    assert!(message.top >= toolbar.bottom(), "{message:?} {toolbar:?}");
    assert!(message.bottom() <= sheet.top, "{message:?} {sheet:?}");
    assert_eq!(toolbar_area(&runner), toolbar);
    assert_eq!(sheet_area(&runner), sheet);
}

// 「保存できませんでした」の表示は、描き手の次の操作で消える。「テキストを追加」を押して確かめる。
#[test]
fn failure_message_goes_away_at_the_next_operation() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("missing").join("sample.zine"));
    let mut runner = show(&dir, &dialog);
    press_save(&mut runner);
    assert!(says_that_the_save_failed(&runner));

    press_add_text(&mut runner);

    assert!(!says_that_the_save_failed(&runner));
}

// 失敗の後で、書ける場所を選んで保存すると、「保存できませんでした」の表示は消え、ファイルが書かれる。
#[test]
fn save_after_a_failed_save_clears_the_message() {
    let dir = TempDir::new().unwrap();
    let dialog = FakeDialog::answering(dir.path().join("missing").join("sample.zine"));
    let mut runner = show(&dir, &dialog);
    press_save(&mut runner);
    assert!(says_that_the_save_failed(&runner));
    let path = dir.path().join("sample.zine");
    *dialog.answer.borrow_mut() = Some(path.clone());

    press_save(&mut runner);

    assert!(!says_that_the_save_failed(&runner));
    assert!(path.exists());
}
