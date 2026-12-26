use std::path::{Path, PathBuf};
use std::process::Command;

use drawing_function_bundle::command;

const LIST: &str =
    r#"[{ "repository": "example/probe", "plugin_version": 1, "folder": "shapes" }]"#;

fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn list(folder: &Path, json: &str) -> String {
    let file = folder.join("list.json");
    std::fs::write(&file, json).unwrap();
    file.to_str().unwrap().to_string()
}

fn arguments(arguments: &[&str]) -> Vec<String> {
    arguments.iter().map(ToString::to_string).collect()
}

// 「plan」は、一覧のファイルを読み、取ってくる計画を返す。
#[test]
fn plan_reads_the_list_file_and_gives_the_plan_of_the_downloads() {
    let folder = scratch("command-plan");
    let list = list(&folder, LIST);

    assert_eq!(
        command(&arguments(&["plan", &list])),
        Ok("0\texample/probe\tv1\n".to_string())
    );
}

// 「collect」は、取ってきたプラグインを確かめて並べ、置いたファイルを1行ずつ返す。
#[test]
fn collect_lays_out_the_downloads_and_gives_a_line_for_each_plugin_file() {
    let folder = scratch("command-collect");
    let list = list(&folder, LIST);
    let download = folder.join("downloads/0");
    std::fs::create_dir_all(&download).unwrap();
    let probe = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../drawing-function-host/tests/plugins/probe.wasm");
    std::fs::copy(probe, download.join("example.probe.wasm")).unwrap();
    std::fs::write(download.join("LICENSE"), "license").unwrap();
    let (downloads, bundle) = (folder.join("downloads"), folder.join("bundle"));

    let output = command(&arguments(&[
        "collect",
        &list,
        downloads.to_str().unwrap(),
        bundle.to_str().unwrap(),
    ]));

    let file = bundle.join("shapes").join("example.probe.wasm");
    assert_eq!(output, Ok(format!("{}\n", file.display())));
    assert!(file.is_file());
}

// 読めない一覧、決まりに合わない一覧、確かめに通らないプラグインでは、理由の文が返る。
#[test]
fn a_list_that_cannot_be_used_and_a_plugin_that_fails_a_check_give_the_reason() {
    let folder = scratch("command-failing");
    let missing = folder.join("missing.json");
    let bad = list(
        &folder,
        r#"[{ "repository": "probe", "plugin_version": 1 }]"#,
    );
    let empty = folder.join("empty");

    let unread = command(&arguments(&["plan", missing.to_str().unwrap()])).unwrap_err();
    let unfit = command(&arguments(&["plan", &bad])).unwrap_err();
    let good = list(&folder, LIST);
    let failed = command(&arguments(&[
        "collect",
        &good,
        empty.to_str().unwrap(),
        folder.join("bundle").to_str().unwrap(),
    ]))
    .unwrap_err();

    assert!(unread.contains("missing.json"), "{unread}");
    assert!(unfit.contains("`probe` is not a repository"), "{unfit}");
    assert!(failed.contains("example/probe"), "{failed}");
}

// 知らないコマンドと、数の合わない引数では、使い方の文が返る。
#[test]
fn an_unknown_command_and_a_wrong_number_of_arguments_give_the_usage() {
    for wrong in [
        &[][..],
        &["plan"],
        &["plan", "a", "b"],
        &["collect", "a", "b"],
        &["zip", "a"],
    ] {
        let reason = command(&arguments(wrong)).unwrap_err();

        assert!(reason.starts_with("usage:"), "{wrong:?}: {reason}");
    }
}

// コマンドのプログラムは、通ったら結果を標準出力に出して成功で終わり、通らなかったら理由を標準エラーに出して失敗で終わる。
#[test]
fn the_program_prints_the_output_and_succeeds_or_prints_the_reason_and_fails() {
    let folder = scratch("command-program");
    let list = list(&folder, LIST);
    let program = env!("CARGO_BIN_EXE_drawing-function-bundle");

    let passed = Command::new(program)
        .args(["plan", &list])
        .output()
        .unwrap();
    let failed = Command::new(program).output().unwrap();

    assert!(passed.status.success());
    assert_eq!(
        String::from_utf8(passed.stdout).unwrap(),
        "0\texample/probe\tv1\n"
    );
    assert!(!failed.status.success());
    assert!(failed.stdout.is_empty());
    assert!(
        String::from_utf8(failed.stderr)
            .unwrap()
            .starts_with("error: usage:")
    );
}
