use std::{fs, path::Path};

use drawing_function_api::{Argument, FrameSize, Localized, SvgSize, ValidationError, Value};
use sss_zine_core::{
    DrawFailure, DrawingFunction, DrawingFunctionMetadata, Event, FileEffect, UsageFailure,
};
use sss_zine_infra::Infra;
use tempfile::TempDir;

const PROBE: &[u8] =
    include_bytes!("../../../../drawing-function/drawing-function-host/tests/plugins/probe.wasm");

fn put(settings: &Path, location: &str, bytes: &[u8]) {
    let path = settings.join("drawing-functions").join(location);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn probe_metadata() -> Option<DrawingFunctionMetadata> {
    Some(DrawingFunctionMetadata {
        name: vec![
            Localized::new("en", "Probe"),
            Localized::new("ja", "プローブ"),
        ],
        description: vec![
            Localized::new("en", "Does what the test asks for."),
            Localized::new("ja", "テストが求めることをします。"),
        ],
    })
}

fn read(infra: &Infra) -> Vec<DrawingFunction> {
    match infra.run(FileEffect::ReadDrawingFunctions) {
        Some(Event::DrawingFunctionsRead(functions)) => functions,
        answer => panic!("unexpected answer: {answer:?}"),
    }
}

// フォルダーを読むと、`drawing-functions`の中の`.wasm`のファイルが、サブフォルダーの中のものも含めて、場所の順に並ぶ。場所は、`/`で区切った相対パスである。各項目は、メタデータのすべての言語の名前と解説を持つ。
#[test]
fn reading_lists_the_plugins_in_the_folder_and_its_subfolders() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    put(dir.path(), "shapes/round/circle.wasm", PROBE);

    let functions = read(&Infra::new(dir.path()));

    assert_eq!(
        functions,
        [
            DrawingFunction {
                plugin: "shapes/round/circle.wasm".to_owned(),
                metadata: probe_metadata(),
            },
            DrawingFunction {
                plugin: "star.wasm".to_owned(),
                metadata: probe_metadata(),
            },
        ]
    );
}

// `.wasm`でないファイルは並ばない。メタデータを読めないプラグインは、メタデータなしで並ぶ。
#[test]
fn reading_skips_other_files_and_keeps_plugins_without_metadata() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "notes.txt", b"sample");
    put(dir.path(), "broken.wasm", b"sample");

    let functions = read(&Infra::new(dir.path()));

    assert_eq!(
        functions,
        [DrawingFunction {
            plugin: "broken.wasm".to_owned(),
            metadata: None,
        }]
    );
}

// `drawing-functions`のフォルダーがないときは、空の一覧が返る。
#[test]
fn reading_a_missing_folder_lists_nothing() {
    let dir = TempDir::new().unwrap();

    assert_eq!(read(&Infra::new(dir.path())), []);
}

// シンボリックリンクは、ファイルへのものも、フォルダーへのものも並ばない。フォルダーの外を読まないためである。
#[cfg(unix)]
#[test]
fn reading_skips_symbolic_links() {
    use std::os::unix::fs::symlink;

    let dir = TempDir::new().unwrap();
    let outside = TempDir::new().unwrap();
    fs::write(outside.path().join("star.wasm"), PROBE).unwrap();
    put(dir.path(), "kept.wasm", PROBE);
    let folder = dir.path().join("drawing-functions");
    symlink(outside.path().join("star.wasm"), folder.join("linked.wasm")).unwrap();
    symlink(outside.path(), folder.join("linked")).unwrap();

    let functions = read(&Infra::new(dir.path()));

    assert_eq!(
        functions,
        [DrawingFunction {
            plugin: "kept.wasm".to_owned(),
            metadata: probe_metadata(),
        }]
    );
}

fn usage(infra: &Infra, plugin: &str, plugin_version: Option<u32>) -> Event {
    infra
        .run(FileEffect::CallUsage {
            plugin: plugin.to_owned(),
            plugin_version,
        })
        .expect("usage has an answer")
}

// `usage`を呼ぶエフェクトを実行すると、プラグインの`usage`が返したプラグインバージョンと入力欄が届く。
#[test]
fn calling_usage_returns_what_the_plugin_returned() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "shapes/star.wasm", PROBE);

    let answer = usage(&Infra::new(dir.path()), "shapes/star.wasm", None);

    let Event::UsageReturned(Ok(usage)) = answer else {
        panic!("unexpected answer: {answer:?}");
    };
    assert_eq!(usage.plugin_version, 1);
    assert_eq!(usage.fields.len(), 5);
}

// 版を渡した`usage`に、プラグインが互換性がないと返すと、互換性がないことが届く。
#[test]
fn usage_tells_an_incompatible_plugin_version() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);

    let answer = usage(&Infra::new(dir.path()), "star.wasm", Some(5));

    assert_eq!(
        answer,
        Event::UsageReturned(Err(UsageFailure::Incompatible))
    );
}

// プラグインのファイルがないとき、プラグインとして読めないときは、使えないプラグインであることが届く。
#[test]
fn usage_of_a_missing_or_broken_plugin_is_unusable() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "broken.wasm", b"sample");
    let infra = Infra::new(dir.path());

    for plugin in ["missing.wasm", "broken.wasm"] {
        assert_eq!(
            usage(&infra, plugin, None),
            Event::UsageReturned(Err(UsageFailure::Unusable)),
            "{plugin}"
        );
    }
}

fn draw(infra: &Infra, plugin: &str, plugin_version: u32, mode: &str) -> Event {
    infra
        .run(FileEffect::CallDraw {
            plugin: plugin.to_owned(),
            plugin_version,
            arguments: vec![
                Argument {
                    name: "mode".to_owned(),
                    value: Value::Choice(mode.to_owned()),
                },
                Argument {
                    name: "points".to_owned(),
                    value: Value::Integer(5),
                },
            ],
            frame: None,
        })
        .expect("draw has an answer")
}

// `draw`を呼ぶエフェクトを実行すると、プラグインが返したSVGと、その大きさが届く。
#[test]
fn calling_draw_returns_the_svg_and_its_size() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);

    let answer = draw(&Infra::new(dir.path()), "star.wasm", 1, "star");

    let Event::DrawReturned(Ok(drawing)) = answer else {
        panic!("unexpected answer: {answer:?}");
    };
    assert!(drawing.svg.starts_with("<svg "));
    assert_eq!(
        drawing.size,
        SvgSize {
            width: 200.,
            height: 200.
        }
    );
}

// プラグインが返したバリデーションエラーは、そのまま届く。互換性がないなどの、ほかの失敗は、描けなかったことだけが届く。
#[test]
fn draw_tells_validation_errors_apart_from_other_failures() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let infra = Infra::new(dir.path());

    let invalid = draw(&infra, "star.wasm", 1, "invalid");
    let incompatible = draw(&infra, "star.wasm", 5, "star");

    assert_eq!(
        invalid,
        Event::DrawReturned(Err(DrawFailure::Invalid(vec![ValidationError {
            name: "points".to_owned(),
            message: vec![Localized::new(
                "en",
                "round corners need 12 points or fewer"
            )],
        }])))
    );
    assert_eq!(incompatible, Event::DrawReturned(Err(DrawFailure::Failed)));
}

// フォルダーの外を指す場所の`usage`は、ファイルを読まずに、使えないプラグインになる。`..`、絶対パス、`\`の区切り、空の区切り、`.`のどれかを含む場所である。
#[test]
fn usage_never_reads_outside_the_folder() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("probe.wasm"), PROBE).unwrap();
    put(dir.path(), "shapes/star.wasm", PROBE);
    let infra = Infra::new(dir.path());
    let absolute = dir.path().join("probe.wasm").to_str().unwrap().to_owned();

    for plugin in [
        "../probe.wasm",
        "shapes/../../probe.wasm",
        absolute.as_str(),
        "..\\probe.wasm",
        "shapes//star.wasm",
        "./shapes/star.wasm",
    ] {
        assert_eq!(
            usage(&infra, plugin, None),
            Event::UsageReturned(Err(UsageFailure::Unusable)),
            "{plugin}"
        );
    }
}

// フォルダーの中のシンボリックリンクを通る場所の`usage`と`draw`は、読まずに、使えないプラグインになる。リンクの先がフォルダーの外にあっても中にあっても同じである。
#[cfg(unix)]
#[test]
fn calls_never_follow_symbolic_links() {
    use std::os::unix::fs::symlink;

    let dir = TempDir::new().unwrap();
    let outside = TempDir::new().unwrap();
    fs::write(outside.path().join("star.wasm"), PROBE).unwrap();
    put(dir.path(), "kept.wasm", PROBE);
    let folder = dir.path().join("drawing-functions");
    symlink(outside.path().join("star.wasm"), folder.join("linked.wasm")).unwrap();
    symlink(outside.path(), folder.join("linked")).unwrap();
    symlink(folder.join("kept.wasm"), folder.join("inner.wasm")).unwrap();
    let infra = Infra::new(dir.path());

    for plugin in ["linked.wasm", "linked/star.wasm", "inner.wasm"] {
        assert_eq!(
            usage(&infra, plugin, None),
            Event::UsageReturned(Err(UsageFailure::Unusable)),
            "{plugin}"
        );
        assert_eq!(
            draw(&infra, plugin, 1, "star"),
            Event::DrawReturned(Err(DrawFailure::Failed)),
            "{plugin}"
        );
    }
}

// 一度コンパイルしたプラグインは、アプリが終わるまで持つ。ファイルを消したあとも`usage`と`draw`に使え、複製したインフラも同じものを使う。
#[test]
fn a_compiled_plugin_is_kept_after_its_file_is_removed() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let infra = Infra::new(dir.path());
    let first = usage(&infra, "star.wasm", None);
    fs::remove_file(dir.path().join("drawing-functions/star.wasm")).unwrap();

    let copy = infra.clone();

    assert_eq!(usage(&copy, "star.wasm", None), first);
    assert!(matches!(
        draw(&copy, "star.wasm", 1, "star"),
        Event::DrawReturned(Ok(_))
    ));
}

// 一覧を読むときは、コンパイルしない。一覧のあとでファイルを消すと、そのプラグインは使えない。
#[test]
fn reading_the_list_does_not_compile_the_plugins() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let infra = Infra::new(dir.path());
    read(&infra);
    fs::remove_file(dir.path().join("drawing-functions/star.wasm")).unwrap();

    assert_eq!(
        usage(&infra, "star.wasm", None),
        Event::UsageReturned(Err(UsageFailure::Unusable))
    );
}

// 名前に`\`を含むファイルとフォルダーは、一覧に並ばない。そのような場所のプラグインは呼べないためである。
#[cfg(unix)]
#[test]
fn reading_skips_names_with_a_backslash() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "kept.wasm", PROBE);
    put(dir.path(), "a\\b.wasm", PROBE);
    put(dir.path(), "c\\d/star.wasm", PROBE);

    let plugins: Vec<String> = read(&Infra::new(dir.path()))
        .into_iter()
        .map(|function| function.plugin)
        .collect();

    assert_eq!(plugins, ["kept.wasm"]);
}

// `draw`を呼ぶエフェクトの枠の大きさは、プラグインに渡る。
#[test]
fn calling_draw_passes_the_frame_size_to_the_plugin() {
    let dir = TempDir::new().unwrap();
    put(dir.path(), "star.wasm", PROBE);
    let infra = Infra::new(dir.path());

    let answer = infra
        .run(FileEffect::CallDraw {
            plugin: "star.wasm".to_owned(),
            plugin_version: 1,
            arguments: vec![Argument {
                name: "mode".to_owned(),
                value: Value::Choice("frame".to_owned()),
            }],
            frame: FrameSize::new(300., 200.),
        })
        .expect("draw has an answer");

    let Event::DrawReturned(Ok(drawing)) = answer else {
        panic!("unexpected answer: {answer:?}");
    };
    assert!(
        drawing.svg.contains("<!-- frame 300x200 -->"),
        "{}",
        drawing.svg
    );
}
