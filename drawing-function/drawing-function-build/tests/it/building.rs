use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use drawing_function_api::Localized;
use drawing_function_build::{
    Failure, Github, argument_sets, build, check, component, run, run_in,
};
use drawing_function_host::Host;

use crate::{sample, sample_build, sample_component};

fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn package(name: &str, library: &str) -> PathBuf {
    let folder = scratch(name);
    std::fs::create_dir_all(folder.join("src")).unwrap();
    std::fs::write(
        folder.join("Cargo.toml"),
        format!(
            "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n{library}\n[workspace]\n"
        ),
    )
    .unwrap();
    std::fs::write(folder.join("src/lib.rs"), "").unwrap();
    folder
}

// SDKで書いた見本は、ビルドされ、確かめを通り、名前空間とパッケージの名前のファイルになる。
#[test]
fn the_sample_of_the_sdk_is_built_checked_and_written_under_the_namespace_and_the_package_name() {
    let dist = scratch("built").join("dist");
    let _build = sample_build();

    let built = build(&sample(), "sample", &dist, None).unwrap();

    assert_eq!(built.path, dist.join("example.sample.wasm"));
    assert_eq!(built.checked.sets, 8);
    let metadata = Host::new()
        .load("sample.wasm", &std::fs::read(built.path).unwrap())
        .unwrap();
    assert_eq!(metadata.name[1], Localized::new("en", "Sample \"見本\""));
}

// 確かめの結果の名前は、英語の名前である。見本は、日本語の名前を英語の名前より先に書いている。
#[test]
fn the_check_gives_the_english_name_even_when_the_japanese_name_comes_first() {
    let checked = check(sample_component()).unwrap();

    assert_eq!(checked.name, "Sample \"見本\"");
}

// 確かめの結果は、メタデータの名前空間と、usageのプラグインバージョンを持つ。
#[test]
fn the_check_gives_the_namespace_of_the_metadata_and_the_plugin_version_of_the_usage() {
    let checked = check(sample_component()).unwrap();

    assert_eq!(checked.namespace, "example");
    assert_eq!(checked.plugin_version, 2);
}

// 見本の確かめは、既定値でない組のバリデーションエラーを、失敗にしない。
#[test]
fn the_check_of_the_sample_does_not_fail_for_a_refusal_of_a_set_that_is_not_the_defaults() {
    let checked = check(sample_component()).unwrap();

    assert_eq!(checked.sets, 8);
    assert_eq!(checked.refused, 1);
}

// 見本の確かめは、初期値の引数で、4つの枠の大きさのそれぞれで描く。
#[test]
fn the_check_of_the_sample_draws_with_the_defaults_in_each_of_the_four_frame_sizes() {
    let checked = check(sample_component()).unwrap();

    assert_eq!(checked.frames, 4);
}

// Cargoのパッケージのないフォルダーは、ビルドで止まる。出力のフォルダーは作られない。
#[test]
fn a_folder_without_a_cargo_package_stops_at_the_build_and_gets_no_output_folder() {
    let folder = scratch("empty");
    let dist = folder.join("dist");

    assert!(matches!(
        build(&folder, "empty", &dist, None),
        Err(Failure::Cargo)
    ));
    assert!(!dist.exists());
}

// プラグインにならないパッケージは、プラグインのファイルがないと止まる。
#[test]
fn a_package_that_is_no_plugin_stops_because_no_plugin_file_was_built() {
    let folder = package("plain", "");

    assert!(matches!(component(&folder), Err(Failure::NoPlugin)));
}

// 確かめを通らないプラグインは、出力のフォルダーに書かれない。
#[test]
fn a_plugin_that_fails_the_check_is_not_written() {
    let dist = scratch("unwritten").join("dist");

    let written = drawing_function_build::write_checked(
        &crate::host_plugin("probe.wasm"),
        "probe",
        &dist,
        None,
    );

    assert!(matches!(written, Err(Failure::Draw { .. })));
    assert!(!dist.exists());
}

// コマンドは、通ったら成功の終了コードを返し、パッケージのdistフォルダーに書く。
#[test]
fn the_command_exits_with_success_and_writes_into_the_dist_folder_of_the_package() {
    let _build = sample_build();
    let _ = std::fs::remove_dir_all(sample().join("dist"));

    let code = run_in(sample().to_str().unwrap(), "sample", &Github::default());

    assert_eq!(code, ExitCode::SUCCESS);
    assert!(sample().join("dist/example.sample.wasm").is_file());
}

// GitHubの値は、2つの環境変数から読まれる。ない変数と、空の変数は、値がないものとして扱われる。
#[test]
fn the_values_of_github_are_read_from_two_variables_and_an_empty_one_counts_as_missing() {
    let set = Github::read(|name| match name {
        "GITHUB_REPOSITORY_OWNER" => Some("Someone".into()),
        "GITHUB_OUTPUT" => Some("out.txt".into()),
        _ => None,
    });
    let empty = Github::read(|_| Some(OsString::new()));
    let missing = Github::read(|_| None);

    assert_eq!(set.owner.as_deref(), Some("Someone"));
    assert_eq!(set.output.as_deref(), Some(Path::new("out.txt")));
    assert_eq!(empty, Github::default());
    assert_eq!(missing, Github::default());
}

// コマンドは、持ち主の名前が名前空間と違うと、失敗の終了コードを返し、プラグインのファイルを残さない。
#[test]
fn the_command_exits_with_failure_and_leaves_no_plugin_file_when_the_owner_is_not_the_namespace() {
    let _build = sample_build();
    let github = Github {
        owner: Some("someone".to_string()),
        output: None,
    };

    let code = run_in(sample().to_str().unwrap(), "sample", &github);

    assert_eq!(code, ExitCode::FAILURE);
    assert!(!sample().join("dist/example.sample.wasm").exists());
}

// コマンドは、出力のファイルの末尾に、プラグインバージョンの行を足す。前からある行は残る。
#[test]
fn the_command_appends_the_plugin_version_to_the_output_file_and_keeps_its_lines() {
    let output = scratch("output").join("github-output.txt");
    std::fs::write(&output, "earlier=1\n").unwrap();
    let _build = sample_build();
    let github = Github {
        owner: Some("Example".to_string()),
        output: Some(output.clone()),
    };

    let code = run_in(sample().to_str().unwrap(), "sample", &github);

    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(
        std::fs::read_to_string(output).unwrap(),
        "earlier=1\nplugin_version=2\n"
    );
}

// コマンドは、出力のファイルに書けないと、失敗の終了コードを返し、プラグインのファイルを残さない。
#[test]
fn the_command_exits_with_failure_and_leaves_no_plugin_file_when_the_output_file_cannot_be_written()
{
    let _build = sample_build();
    let github = Github {
        owner: None,
        output: Some(scratch("output-folder")),
    };

    let code = run_in(sample().to_str().unwrap(), "sample", &github);

    assert_eq!(code, ExitCode::FAILURE);
    assert!(!sample().join("dist/example.sample.wasm").exists());
}

// コマンドは、ビルドが通らないと、出力のファイルに何も書かない。
#[test]
fn the_command_writes_nothing_to_the_output_file_when_the_build_does_not_pass() {
    let folder = scratch("failing-with-output");
    let output = folder.join("github-output.txt");
    let github = Github {
        owner: None,
        output: Some(output.clone()),
    };

    let code = run_in(folder.to_str().unwrap(), "failing-with-output", &github);

    assert_eq!(code, ExitCode::FAILURE);
    assert!(!output.exists());
}

// コマンドは、通らなかったら失敗の終了コードを返す。
#[test]
fn the_command_exits_with_failure_when_the_build_does_not_pass() {
    let folder = scratch("failing");

    assert_eq!(run(folder.to_str().unwrap(), "failing"), ExitCode::FAILURE);
    assert!(!folder.join("dist").exists());
}

// 描画関数を持たないcdylibのパッケージは、ファイルに書かれない。
#[test]
fn a_cdylib_package_without_a_drawing_function_is_not_written() {
    let folder = package("bare", "[lib]\ncrate-type = [\"cdylib\"]\n");
    let dist = folder.join("dist");

    let built = build(&folder, "bare", &dist, None);

    assert!(matches!(built, Err(Failure::Load(_))), "{built:?}");
    assert!(!dist.exists());
}

// 出力のフォルダーを作れないときは、書き込みで止まる。
#[test]
fn a_dist_folder_that_cannot_be_made_stops_at_the_writing() {
    let folder = scratch("blocked");
    let dist = folder.join("dist");
    std::fs::write(&dist, "a file where the folder should be").unwrap();

    let written = drawing_function_build::write_checked(sample_component(), "sample", &dist, None);

    assert!(matches!(written, Err(Failure::Write(_))), "{written:?}");
}

// ビルドは、初めに、出力のフォルダーの.wasmのファイルをすべて消す。ビルドが通らなくても消える。.wasmでないファイルは残る。
#[test]
fn a_build_first_removes_every_wasm_file_of_the_dist_folder_and_nothing_else() {
    let folder = scratch("stale");
    let dist = folder.join("dist");
    std::fs::create_dir_all(&dist).unwrap();
    std::fs::write(dist.join("example.stale.wasm"), "old").unwrap();
    std::fs::write(dist.join("other.wasm"), "other").unwrap();
    std::fs::write(dist.join("notes.txt"), "notes").unwrap();
    std::fs::write(dist.join("wasm"), "no extension").unwrap();

    assert!(build(&folder, "stale", &dist, None).is_err());

    assert!(!dist.join("example.stale.wasm").exists());
    assert!(!dist.join("other.wasm").exists());
    assert!(dist.join("notes.txt").is_file());
    assert!(dist.join("wasm").is_file());
}

// ビルドが通ったあと、出力のフォルダーにある.wasmのファイルは、今のプラグインのファイルだけである。
#[test]
fn after_a_build_the_dist_folder_holds_no_wasm_file_but_the_plugin_file() {
    let dist = scratch("renamed").join("dist");
    std::fs::create_dir_all(&dist).unwrap();
    std::fs::write(dist.join("sample.wasm"), "old").unwrap();
    std::fs::write(dist.join("someone.sample.wasm"), "old").unwrap();
    let _build = sample_build();

    let built = build(&sample(), "sample", &dist, None).unwrap();

    let files: Vec<PathBuf> = std::fs::read_dir(&dist)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(files, [built.path]);
}

// 消せない.wasmがあるときは、ビルドの前に止まる。Cargoのパッケージのないフォルダーでも、ビルドの失敗にならない。
#[test]
fn a_wasm_entry_that_cannot_be_removed_stops_before_the_build() {
    let folder = scratch("unremovable");
    let dist = folder.join("dist");
    std::fs::create_dir_all(dist.join("folder.wasm")).unwrap();

    let built = build(&folder, "unremovable", &dist, None);

    assert!(matches!(built, Err(Failure::Clean(_))), "{built:?}");
}

// 出力のフォルダーの場所にファイルがあって、中を読めないときは、ビルドの前に止まる。
#[test]
fn a_dist_folder_that_cannot_be_read_stops_before_the_build() {
    let folder = scratch("unreadable");
    let dist = folder.join("dist");
    std::fs::write(&dist, "a file where the folder should be").unwrap();

    let built = build(&folder, "unreadable", &dist, None);

    assert!(matches!(built, Err(Failure::Clean(_))), "{built:?}");
}

// cdylibの依存を持つパッケージでも、そのパッケージ自身のファイルが選ばれる。
#[test]
fn the_file_of_the_package_itself_is_chosen_when_a_dependency_is_a_cdylib_too() {
    let folder = scratch("with-dependency");
    std::fs::create_dir_all(folder.join("src")).unwrap();
    std::fs::create_dir_all(folder.join("inner/src")).unwrap();
    std::fs::write(
        folder.join("inner/Cargo.toml"),
        "[package]\nname = \"inner\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\ncrate-type = [\"cdylib\", \"rlib\"]\n",
    )
    .unwrap();
    std::fs::write(folder.join("inner/src/lib.rs"), "").unwrap();
    std::fs::write(
        folder.join("Cargo.toml"),
        format!(
            "[package]\nname = \"outer-plugin\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\nname = \"plugin\"\ncrate-type = [\"cdylib\", \"rlib\"]\n\n[dependencies]\ninner = {{ path = \"inner\" }}\ndrawing-function-sdk = {{ path = {:?} }}\n\n[workspace]\n",
            sample().join("../../..")
        ),
    )
    .unwrap();
    std::fs::write(
        folder.join("src/lib.rs"),
        std::fs::read_to_string(sample().join("src/lib.rs")).unwrap(),
    )
    .unwrap();

    let built = build(&folder, "outer-plugin", &folder.join("dist"), None).unwrap();

    assert_eq!(built.path, folder.join("dist/example.outer-plugin.wasm"));
    assert_eq!(built.checked.name, "Sample \"見本\"");
}

// すべて既定値の組は、引数の組の最初の組である。
#[test]
fn the_check_of_the_sample_draws_as_many_sets_as_argument_sets_gives() {
    let plugin = sample_component();
    let mut host = Host::new();
    host.load("sample.wasm", plugin).unwrap();
    let usage = host.usage("sample.wasm", None).unwrap();

    assert_eq!(
        check(plugin).unwrap().sets,
        argument_sets(&usage.fields).len()
    );
}

// 持ち主の名前が名前空間と同じなら、確かめを通る。持ち主の名前の大文字と小文字の違いは、見ない。
#[test]
fn an_owner_that_is_the_namespace_passes_whatever_the_case_of_its_letters() {
    let dist = scratch("owned").join("dist");

    for owner in ["example", "Example", "EXAMPLE"] {
        let written =
            drawing_function_build::write_checked(sample_component(), "sample", &dist, Some(owner));

        assert!(written.is_ok(), "{owner}: {written:?}");
    }
}

// 持ち主の名前が名前空間と違うと、書かれない。失敗は、名前空間と、小文字にした持ち主の名前を持つ。
#[test]
fn an_owner_that_is_not_the_namespace_stops_the_writing_with_both_names() {
    let dist = scratch("not-owned").join("dist");

    let written =
        drawing_function_build::write_checked(sample_component(), "sample", &dist, Some("Someone"));

    let failure = written.unwrap_err();
    assert!(
        matches!(&failure, Failure::Owner { namespace, owner } if namespace == "example" && owner == "someone"),
        "{failure:?}"
    );
    let message = failure.to_string();
    assert!(
        message.contains("`example`") && message.contains("`someone`"),
        "{message}"
    );
    assert!(!dist.exists());
}

// 名前空間より短い持ち主の名前、長い持ち主の名前、空の持ち主の名前は、通らない。
#[test]
fn an_owner_that_is_shorter_or_longer_than_the_namespace_or_empty_does_not_pass() {
    let dist = scratch("nearly-owned").join("dist");

    for owner in ["exampl", "example-1", ""] {
        let written =
            drawing_function_build::write_checked(sample_component(), "sample", &dist, Some(owner));

        assert!(
            matches!(written, Err(Failure::Owner { .. })),
            "{owner}: {written:?}"
        );
    }
}
