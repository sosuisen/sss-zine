use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use drawing_function_preview::export::{Exporter, plugin_folder};

const NOISY: &str = "run --quiet";
const NOISY_MAIN: &str = "fn main() {\n    for line in 0..5000 {\n        println!(\"out {line} {}\", \"-\".repeat(60));\n        eprintln!(\"err {line} {}\", \"-\".repeat(60));\n    }\n    eprintln!(\"the last line\");\n    std::process::exit(1);\n}\n";
const SUCCEEDS: &str = "version";
const FAILS: &str = "run --bin missing";
const WASM: &[u8] = b"the plugin file";
const REFUSED: &str = "Do not start with \"/\" or \"-\". Do not use \"..\", \"\\\" or \":\".";

struct Scene {
    package: PathBuf,
    plugins: PathBuf,
}

impl Scene {
    fn exporter(&self, name: &str) -> Exporter {
        Exporter::of_package(&self.package, name, self.plugins.clone())
    }

    fn write_dist(&self, name: &str) {
        self.write_dist_file(&format!("example.{name}.wasm"));
    }

    fn write_dist_file(&self, file: &str) {
        let dist = self.package.join("dist");
        std::fs::create_dir_all(&dist).unwrap();
        std::fs::write(dist.join(file), WASM).unwrap();
    }
}

fn scene(name: &str, alias: &str) -> Scene {
    scene_with(name, alias, "fn main() {}\n")
}

fn scene_with(name: &str, alias: &str, main: &str) -> Scene {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    let package = folder.join("package");
    std::fs::create_dir_all(package.join("src")).unwrap();
    std::fs::create_dir_all(package.join(".cargo")).unwrap();
    std::fs::write(
        package.join("Cargo.toml"),
        format!(
            "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[workspace]\n"
        ),
    )
    .unwrap();
    std::fs::write(package.join("src/main.rs"), main).unwrap();
    std::fs::write(
        package.join(".cargo/config.toml"),
        format!("[alias]\nwasm = \"{alias}\"\n"),
    )
    .unwrap();
    Scene {
        package,
        plugins: folder.join("plugins"),
    }
}

// エクスポートは、プラグインのフォルダーを覚えている。
#[test]
fn the_exporter_of_a_package_keeps_the_plugin_folder() {
    let scene = scene("export-folder", SUCCEEDS);

    assert_eq!(
        scene.exporter("export-folder").plugin_folder(),
        scene.plugins
    );
}

// cargo wasmが成功すると、エクスポート先のフォルダーが作られ、distの「名前空間.パッケージの名前.wasm」がそこへコピーされ、そのパスが返る。
#[test]
fn a_build_that_succeeds_makes_the_destination_folder_and_copies_the_file_into_it() {
    let scene = scene("export-copied", SUCCEEDS);
    scene.write_dist("export-copied");

    let copied = scene.exporter("export-copied").export("shapes/stars");

    let file = scene
        .plugins
        .join("shapes")
        .join("stars")
        .join("example.export-copied.wasm");
    assert_eq!(copied, Ok(file.clone()));
    assert_eq!(std::fs::read(file).unwrap(), WASM);
}

// コピーされるのは、distにある、パッケージの名前のプラグインのファイルである。名前空間は、どれでもよい。ほかのパッケージの名前のファイルと、名前空間のないファイルは、コピーされない。
#[test]
fn the_file_of_the_package_is_copied_whatever_its_namespace() {
    let scene = scene("export-renamed", SUCCEEDS);
    scene.write_dist_file("export-renamed.wasm");
    scene.write_dist_file("example.other.wasm");
    scene.write_dist_file("someone-1.export-renamed.wasm");

    let copied = scene.exporter("export-renamed").export("");

    assert_eq!(
        copied,
        Ok(scene.plugins.join("someone-1.export-renamed.wasm"))
    );
    assert!(!scene.plugins.join("export-renamed.wasm").exists());
    assert!(!scene.plugins.join("example.other.wasm").exists());
}

// 空のエクスポート先では、プラグインのフォルダーへコピーされる。同じ名前のファイルは、上書きされる。
#[test]
fn an_empty_destination_copies_into_the_plugin_folder_over_a_file_of_the_same_name() {
    let scene = scene("export-over", SUCCEEDS);
    scene.write_dist("export-over");
    let file = scene.plugins.join("example.export-over.wasm");
    std::fs::create_dir_all(&scene.plugins).unwrap();
    std::fs::write(&file, b"old").unwrap();

    let copied = scene.exporter("export-over").export("");

    assert_eq!(copied, Ok(file.clone()));
    assert_eq!(std::fs::read(file).unwrap(), WASM);
}

// cargo wasmが失敗すると、cargoのエラー出力が理由として返り、何もコピーされない。
#[test]
fn a_build_that_fails_gives_the_error_output_of_cargo_and_copies_nothing() {
    let scene = scene("export-failed", FAILS);
    scene.write_dist("export-failed");

    let reason = scene.exporter("export-failed").export("").unwrap_err();

    assert!(reason.starts_with("cargo wasm failed.\n"), "{reason}");
    assert!(reason.contains("missing"), "{reason}");
    assert!(!scene.plugins.exists());
}

// cargo wasmが成功しても、distにプラグインのファイルがなければ、見つからないことが理由として返り、何もコピーされない。
#[test]
fn a_build_that_leaves_no_plugin_file_gives_the_reason_and_copies_nothing() {
    let scene = scene("export-no-file", SUCCEEDS);

    let reason = scene.exporter("export-no-file").export("").unwrap_err();

    let file = scene.package.join("dist").join("*.export-no-file.wasm");
    assert_eq!(
        reason,
        format!("Cannot find the plugin file {}", file.display())
    );
    assert!(!scene.plugins.exists());
}

// エクスポート先のフォルダーを作れないときは、その失敗が理由として返る。
#[test]
fn a_destination_folder_that_cannot_be_made_gives_the_reason() {
    let scene = scene("export-no-folder", SUCCEEDS);
    scene.write_dist("export-no-folder");
    std::fs::write(&scene.plugins, b"a file, not a folder").unwrap();

    let reason = scene
        .exporter("export-no-folder")
        .export("shapes")
        .unwrap_err();

    let folder = scene.plugins.join("shapes");
    assert!(
        reason.starts_with(&format!("Cannot make the folder {}: ", folder.display())),
        "{reason}"
    );
}

// パッケージのフォルダーがなく、cargoを起動できないときは、その失敗が理由として返る。
#[test]
fn a_package_folder_that_does_not_exist_gives_the_reason_that_cargo_cannot_start() {
    let scene = scene("export-no-package", SUCCEEDS);
    std::fs::remove_dir_all(&scene.package).unwrap();

    let reason = scene.exporter("export-no-package").export("").unwrap_err();

    assert!(reason.starts_with("Cannot start cargo: "), "{reason}");
    assert!(!scene.plugins.exists());
}

// アプリのプラグインのフォルダーは、ホームのフォルダーの「.sss-zine/drawing-functions」である。
#[test]
fn the_plugin_folder_of_the_app_is_under_the_settings_folder_in_the_home_folder() {
    let home = std::env::home_dir().unwrap();

    assert_eq!(
        plugin_folder(),
        home.join(".sss-zine").join("drawing-functions")
    );
}

// 本物のエクスポートは、断られるエクスポート先では、断りの文を返し、プラグインのフォルダーの外にも中にも何も書かない。
#[test]
fn the_exporter_of_a_package_refuses_a_bad_destination_and_writes_nothing() {
    let scene = scene("export-refused", SUCCEEDS);
    scene.write_dist("export-refused");

    let refused = scene.exporter("export-refused").export("../outside");

    assert_eq!(refused, Err(REFUSED.to_owned()));
    assert!(!scene.plugins.with_file_name("outside").exists());
    assert!(!scene.plugins.exists());
}

// 断られるエクスポート先では、エクスポートに渡した関数は呼ばれない。
#[test]
fn the_function_of_an_exporter_is_not_called_for_a_bad_destination() {
    let called = Arc::new(AtomicBool::new(false));
    let exporter = Exporter::new(PathBuf::from("plugins"), {
        let called = Arc::clone(&called);
        move |_| {
            called.store(true, Ordering::SeqCst);
            Ok(PathBuf::new())
        }
    });

    for subfolder in ["-x", "/x", "a/../b", "a\\b", "c:"] {
        assert_eq!(exporter.export(subfolder), Err(REFUSED.to_owned()));
    }
    assert!(!called.load(Ordering::SeqCst));
    assert_eq!(exporter.export("shapes"), Ok(PathBuf::new()));
    assert!(called.load(Ordering::SeqCst));
}

// エクスポートは、写しとは等しく、同じフォルダーでも別の関数を持つものとは等しくない。画面は、これで描き直すかを決める。
#[test]
fn an_exporter_equals_its_clone_and_differs_from_one_with_another_function() {
    let exporter = Exporter::new(PathBuf::from("plugins"), |_| Ok(PathBuf::new()));
    let other = Exporter::new(PathBuf::from("plugins"), |_| Ok(PathBuf::new()));

    assert!(exporter == exporter.clone());
    assert!(exporter != other);
}

// 標準出力とエラー出力の両方に大量に書いて失敗するビルドでも、エクスポートは止まらず、理由にはエラー出力の終わりの12行だけが残る。
#[test]
fn a_build_that_writes_much_to_both_outputs_does_not_hang_and_keeps_the_last_error_lines() {
    let scene = scene_with("export-noisy", NOISY, NOISY_MAIN);

    let reason = scene.exporter("export-noisy").export("").unwrap_err();

    let lines: Vec<&str> = reason.lines().collect();
    assert_eq!(lines.len(), 13, "{reason}");
    assert_eq!(lines[0], "cargo wasm failed.");
    assert!(reason.contains("\nthe last line"), "{reason}");
    assert!(reason.contains("\nerr 4999 -"), "{reason}");
    assert!(!reason.contains("err 4980 "), "{reason}");
    assert!(!reason.contains("out "), "{reason}");
}
