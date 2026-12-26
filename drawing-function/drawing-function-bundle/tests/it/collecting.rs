use std::path::{Path, PathBuf};

use drawing_function_bundle::{Entry, Problem, collect};
use drawing_function_host::PluginProblem;

fn host_plugin(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../drawing-function-host/tests/plugins")
        .join(name);
    std::fs::read(path).unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn entry(repository: &str, plugin_version: u32, folder: Option<&str>) -> Entry {
    Entry {
        repository: repository.to_string(),
        plugin_version,
        folder: folder.map(str::to_string),
    }
}

struct Scene {
    downloads: PathBuf,
    bundle: PathBuf,
}

impl Scene {
    fn new(name: &str) -> Self {
        let folder = scratch(name);
        Self {
            downloads: folder.join("downloads"),
            bundle: folder.join("bundle"),
        }
    }

    // The probe plugin has the namespace `example` and the plugin version 1.
    fn download(&self, number: usize, file: &str, license: &str) -> &Self {
        self.download_file(number, file, &host_plugin("probe.wasm"));
        self.download_file(number, "LICENSE", license.as_bytes())
    }

    fn download_file(&self, number: usize, file: &str, content: &[u8]) -> &Self {
        let folder = self.downloads.join(number.to_string());
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(file), content).unwrap();
        self
    }

    fn collect(&self, entries: &[Entry]) -> Result<Vec<PathBuf>, Problem> {
        collect(entries, &self.downloads, &self.bundle)
    }

    fn files(&self) -> Vec<String> {
        fn walk(root: &Path, folder: &Path, files: &mut Vec<String>) {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(root, &path, files);
                } else {
                    let relative = path.strip_prefix(root).unwrap();
                    files.push(relative.to_str().unwrap().replace('\\', "/"));
                }
            }
        }
        let mut files = Vec::new();
        walk(&self.bundle, &self.bundle, &mut files);
        files.sort();
        files
    }
}

// 確かめに通ったプラグインは、サブフォルダーの中に置かれる。サブフォルダーのないプラグインは、いちばん上に置かれる。ライセンスは、LICENSESフォルダーに「プラグインのファイルの名前-LICENSE」で置かれる。
#[test]
fn a_plugin_goes_into_its_folder_and_its_license_into_the_license_folder() {
    let scene = Scene::new("laid-out");
    scene
        .download(0, "example.probe.wasm", "the first license")
        .download(1, "example.star.wasm", "the second license");

    let files = scene.collect(&[
        entry("example/probe", 1, None),
        entry("Example/star", 1, Some("shapes/stars")),
    ]);

    assert_eq!(
        files,
        Ok(vec![
            scene.bundle.join("example.probe.wasm"),
            scene.bundle.join("shapes/stars").join("example.star.wasm"),
        ])
    );
    assert_eq!(
        scene.files(),
        [
            "LICENSES/example.probe-LICENSE",
            "LICENSES/example.star-LICENSE",
            "example.probe.wasm",
            "shapes/stars/example.star.wasm",
        ]
    );
    assert_eq!(
        std::fs::read(scene.bundle.join("shapes/stars/example.star.wasm")).unwrap(),
        host_plugin("probe.wasm")
    );
    assert_eq!(
        std::fs::read_to_string(scene.bundle.join("LICENSES/example.star-LICENSE")).unwrap(),
        "the second license"
    );
}

// 前に置いたファイルは、集める前に消される。
#[test]
fn the_files_of_an_earlier_bundle_are_removed_first() {
    let scene = Scene::new("stale");
    std::fs::create_dir_all(scene.bundle.join("old")).unwrap();
    std::fs::write(scene.bundle.join("old/example.old.wasm"), "old").unwrap();
    scene.download(0, "example.probe.wasm", "license");

    scene.collect(&[entry("example/probe", 1, None)]).unwrap();

    assert_eq!(
        scene.files(),
        ["LICENSES/example.probe-LICENSE", "example.probe.wasm"]
    );
}

// 前に置いたものを消せないときは、集めない。ここでは、置き場所がフォルダーではなくファイルである。
#[test]
fn nothing_is_collected_when_the_earlier_bundle_cannot_be_removed() {
    let scene = Scene::new("not-a-folder");
    std::fs::write(&scene.bundle, "a file").unwrap();

    assert!(matches!(scene.collect(&[]), Err(Problem::Io(_))));
    assert_eq!(std::fs::read_to_string(&scene.bundle).unwrap(), "a file");
}

// 取ってきたフォルダーに.wasmのファイルがないとき、2つ以上あるときは、集めない。
#[test]
fn a_download_without_one_plugin_file_is_not_collected() {
    let none = Scene::new("no-plugin");
    none.download_file(0, "LICENSE", b"license");
    let two = Scene::new("two-plugins");
    two.download(0, "example.probe.wasm", "license")
        .download_file(0, "example.other.wasm", &host_plugin("probe.wasm"));
    let missing = Scene::new("no-download");
    let entries = [entry("example/probe", 1, None)];

    for scene in [&none, &two, &missing] {
        assert_eq!(
            scene.collect(&entries),
            Err(Problem::PluginFile("example/probe".to_string()))
        );
    }
}

// ライセンスのファイルがないプラグインは、集めない。
#[test]
fn a_plugin_without_a_license_file_is_not_collected() {
    let scene = Scene::new("no-license");
    scene.download_file(0, "example.probe.wasm", &host_plugin("probe.wasm"));

    assert_eq!(
        scene.collect(&[entry("example/probe", 1, None)]),
        Err(Problem::License("example/probe".to_string()))
    );
}

// ホストが読み込めないプラグインは、集めない。
#[test]
fn a_plugin_that_the_host_does_not_load_is_not_collected() {
    let scene = Scene::new("not-loaded");
    scene
        .download_file(0, "example.probe.wasm", b"not a plugin")
        .download_file(0, "LICENSE", b"license");

    assert_eq!(
        scene.collect(&[entry("example/probe", 1, None)]),
        Err(Problem::Load {
            repository: "example/probe".to_string(),
            problem: PluginProblem::Metadata,
        })
    );
}

// usageが失敗するプラグインは、集めない。
#[test]
fn a_plugin_whose_usage_fails_is_not_collected() {
    let scene = Scene::new("no-usage");
    scene
        .download_file(0, "example.refusing.wasm", &host_plugin("refusing.wasm"))
        .download_file(0, "LICENSE", b"license");

    assert!(matches!(
        scene.collect(&[entry("example/refusing", 1, None)]),
        Err(Problem::Usage { repository, .. }) if repository == "example/refusing"
    ));
}

// usageが返すプラグインバージョンが一覧のものと違うプラグインは、集めない。
#[test]
fn a_plugin_of_another_plugin_version_than_the_list_names_is_not_collected() {
    let scene = Scene::new("other-version");
    scene.download(0, "example.probe.wasm", "license");

    assert_eq!(
        scene.collect(&[entry("example/probe", 2, None)]),
        Err(Problem::OtherVersion {
            repository: "example/probe".to_string(),
            listed: 2,
            found: 1,
        })
    );
}

// メタデータの名前空間が、リポジトリの持ち主の名前を小文字にしたものと違うプラグインは、集めない。
#[test]
fn a_plugin_whose_namespace_is_not_the_owner_of_its_repository_is_not_collected() {
    let scene = Scene::new("other-owner");
    scene.download(0, "example.probe.wasm", "license");

    assert_eq!(
        scene.collect(&[entry("someone/probe", 1, None)]),
        Err(Problem::Namespace {
            repository: "someone/probe".to_string(),
            namespace: "example".to_string(),
        })
    );
}

// ファイルの名前が「名前空間.名前.wasm」の形でないプラグインは、集めない。名前は、英数字、「_」、「-」でできている。
#[test]
fn a_plugin_file_that_is_not_named_by_its_namespace_is_not_collected() {
    for (number, file) in [
        "probe.wasm",
        "someone.probe.wasm",
        "example..wasm",
        "example.wasm",
        "example.a.b.wasm",
        "example.a b.wasm",
    ]
    .into_iter()
    .enumerate()
    {
        let scene = Scene::new(&format!("badly-named-{number}"));
        scene.download(0, file, "license");

        assert_eq!(
            scene.collect(&[entry("example/probe", 1, None)]),
            Err(Problem::FileName(file.to_string())),
            "{file}"
        );
    }
}

// 同じファイルの名前のプラグインが2つあるときは、サブフォルダーが違っても、集めない。アプリは、プラグインをファイルの名前だけで探す。
#[test]
fn two_plugins_with_the_same_file_name_are_not_collected_even_in_two_folders() {
    let scene = Scene::new("twice");
    scene
        .download(0, "example.probe.wasm", "license")
        .download(1, "example.probe.wasm", "license");

    assert_eq!(
        scene.collect(&[
            entry("example/probe", 1, None),
            entry("example/probe", 1, Some("shapes")),
        ]),
        Err(Problem::Twice("example.probe.wasm".to_string()))
    );
}

// 大文字と小文字だけが違うファイルの名前のプラグインが2つあるときも、集めない。WindowsとmacOSでは、展開すると重なる。
#[test]
fn two_plugins_whose_file_names_differ_only_in_case_are_not_collected() {
    let scene = Scene::new("twice-in-case");
    scene
        .download(0, "example.probe.wasm", "license")
        .download(1, "example.Probe.wasm", "license");

    assert_eq!(
        scene.collect(&[
            entry("example/probe", 1, None),
            entry("example/Probe", 1, Some("shapes")),
        ]),
        Err(Problem::Twice("example.Probe.wasm".to_string()))
    );
}

// 空のライセンスのファイルを持つプラグインは、集めない。空白だけのファイルも、空である。
#[test]
fn a_plugin_with_an_empty_license_file_is_not_collected() {
    for (number, license) in ["", " \n\t\n"].into_iter().enumerate() {
        let scene = Scene::new(&format!("empty-license-{number}"));
        scene.download(0, "example.probe.wasm", license);

        assert_eq!(
            scene.collect(&[entry("example/probe", 1, None)]),
            Err(Problem::License("example/probe".to_string()))
        );
    }
}

// 1つでも確かめに通らないと、置き場所には何も残らない。先に通ったプラグインのファイルも消される。
#[test]
fn nothing_stays_in_the_bundle_when_one_plugin_fails() {
    let scene = Scene::new("one-fails");
    scene
        .download(0, "example.probe.wasm", "license")
        .download(1, "example.star.wasm", "license");

    let files = scene.collect(&[
        entry("example/probe", 1, None),
        entry("someone/star", 1, None),
    ]);

    assert!(matches!(files, Err(Problem::Namespace { .. })));
    assert!(!scene.bundle.exists());
}

// 問題の文は、どのプラグイン、どのファイル、どの値が決まりに合わないかを持つ。
#[test]
fn the_text_of_a_problem_names_the_plugin_the_file_or_the_value_that_breaks_the_rule() {
    use drawing_function_host::UsageFailure;

    let repository = || "example/probe".to_string();
    let texts = [
        (Problem::Json("line 3".to_string()), vec!["line 3"]),
        (Problem::Repository("probe".to_string()), vec!["`probe`"]),
        (
            Problem::PluginVersion(repository()),
            vec!["`example/probe`", "0"],
        ),
        (
            Problem::Folder("a//b".to_string()),
            vec!["`a//b`", "`LICENSES`"],
        ),
        (
            Problem::PluginFile(repository()),
            vec!["`example/probe`", "`.wasm`"],
        ),
        (
            Problem::License(repository()),
            vec!["`example/probe`", "`LICENSE`"],
        ),
        (
            Problem::Load {
                repository: repository(),
                problem: PluginProblem::Metadata,
            },
            vec!["`example/probe`", "Metadata"],
        ),
        (
            Problem::Usage {
                repository: repository(),
                failure: UsageFailure::Failed,
            },
            vec!["`example/probe`", "Failed"],
        ),
        (
            Problem::OtherVersion {
                repository: repository(),
                listed: 2,
                found: 7,
            },
            vec!["`example/probe`", "version 2 ", "version 7"],
        ),
        (
            Problem::Namespace {
                repository: "someone/probe".to_string(),
                namespace: "example".to_string(),
            },
            vec!["`someone/probe`", "`example`"],
        ),
        (
            Problem::FileName("probe.wasm".to_string()),
            vec!["`probe.wasm`", "<namespace>.<name>.wasm"],
        ),
        (
            Problem::Twice("example.probe.wasm".to_string()),
            vec!["`example.probe.wasm`"],
        ),
        (
            Problem::Io("bundle: denied".to_string()),
            vec!["bundle: denied"],
        ),
    ];

    for (problem, parts) in texts {
        let text = problem.to_string();
        for part in parts {
            assert!(text.contains(part), "{text}: {part}");
        }
    }
}
