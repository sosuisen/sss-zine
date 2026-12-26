use drawing_function_bundle::{Entry, Problem, parse, plan};

// 一覧は、プラグインのリポジトリ、プラグインバージョン、サブフォルダーを持つ行のリストである。サブフォルダーは省ける。
#[test]
fn the_list_has_a_repository_a_plugin_version_and_an_optional_folder_in_each_entry() {
    let entries = parse(
        r#"[
            { "repository": "sosuisen/df-circle", "plugin_version": 2 },
            { "repository": "Someone/arrow.rs", "plugin_version": 1, "folder": "shapes/arrows" }
        ]"#,
    )
    .unwrap();

    assert_eq!(
        entries,
        [
            Entry {
                repository: "sosuisen/df-circle".to_string(),
                plugin_version: 2,
                folder: None,
            },
            Entry {
                repository: "Someone/arrow.rs".to_string(),
                plugin_version: 1,
                folder: Some("shapes/arrows".to_string()),
            },
        ]
    );
}

// 空のリストも、一覧である。
#[test]
fn an_empty_list_is_a_list() {
    assert_eq!(parse("[]"), Ok(Vec::new()));
}

// JSONでない文字、リストでないJSON、項目の足りない行、知らない項目のある行は、一覧として読めない。
#[test]
fn a_text_that_does_not_fit_the_form_is_not_a_list() {
    for bad in [
        "",
        "{}",
        r#"[{ "repository": "sosuisen/df-circle" }]"#,
        r#"[{ "plugin_version": 1 }]"#,
        r#"[{ "repository": "sosuisen/df-circle", "plugin_version": "1" }]"#,
        r#"[{ "repository": "sosuisen/df-circle", "plugin_version": 1, "sha": "x" }]"#,
    ] {
        assert!(matches!(parse(bad), Err(Problem::Json(_))), "{bad}");
    }
}

// リポジトリは、「持ち主/名前」の形である。持ち主は、GitHubの名前の文字でできている。名前は、英数字、「.」、「_」、「-」でできている。
#[test]
fn a_repository_is_an_owner_and_a_name_of_the_characters_of_github() {
    let with = |repository: &str| {
        parse(&format!(
            r#"[{{ "repository": "{repository}", "plugin_version": 1 }}]"#
        ))
    };

    for good in ["a/b", "So-Sui/df_circle.rs", "a1/B-2"] {
        assert!(with(good).is_ok(), "{good}");
    }
    for bad in [
        "",
        "circle",
        "/circle",
        "sosuisen/",
        "a/b/c",
        "-a/b",
        "a-/b",
        "a_b/c",
        "a/b c",
        "a/b?x",
        "a/..",
        "a/.",
        "https://github.com/a/b",
    ] {
        assert_eq!(
            with(bad),
            Err(Problem::Repository(bad.to_string())),
            "{bad}"
        );
    }
}

// プラグインバージョンは、1以上である。
#[test]
fn a_plugin_version_is_1_or_more() {
    let zero = parse(r#"[{ "repository": "a/b", "plugin_version": 0 }]"#);

    assert_eq!(zero, Err(Problem::PluginVersion("a/b".to_string())));
}

// サブフォルダーは、「/」で区切った名前である。空の名前、「.」、「..」、「\」、「:」は使えない。最初の名前は、LICENSESにできない。
#[test]
fn a_folder_is_names_with_slashes_and_does_not_leave_the_bundle_or_take_the_license_folder() {
    let with = |folder: &str| {
        parse(&format!(
            r#"[{{ "repository": "a/b", "plugin_version": 1, "folder": "{folder}" }}]"#
        ))
    };

    for good in [
        "shapes",
        "shapes/stars",
        "図形/星",
        "a b",
        "shapes/LICENSES",
    ] {
        assert!(with(good).is_ok(), "{good}");
    }
    for bad in [
        "",
        "/shapes",
        "shapes/",
        "a//b",
        "..",
        "a/../b",
        ".",
        "a/./b",
        "a:b",
        "C:/a",
        "LICENSES",
        "licenses/a",
    ] {
        assert_eq!(with(bad), Err(Problem::Folder(bad.to_string())), "{bad}");
    }
    let backslash = parse(r#"[{ "repository": "a/b", "plugin_version": 1, "folder": "a\\b" }]"#);
    assert_eq!(backslash, Err(Problem::Folder("a\\b".to_string())));
}

// 取ってくる計画は、行ごとに、番号、リポジトリ、Releaseのタグを、タブで区切って持つ。タグは、「v」とプラグインバージョンである。
#[test]
fn the_plan_has_a_line_for_each_entry_with_its_number_its_repository_and_its_release_tag() {
    let entries = parse(
        r#"[
            { "repository": "sosuisen/df-circle", "plugin_version": 2 },
            { "repository": "someone/arrow", "plugin_version": 10, "folder": "shapes" }
        ]"#,
    )
    .unwrap();

    assert_eq!(
        plan(&entries),
        "0\tsosuisen/df-circle\tv2\n1\tsomeone/arrow\tv10\n"
    );
    assert_eq!(plan(&[]), "");
}
