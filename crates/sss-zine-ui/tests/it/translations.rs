use std::{collections::BTreeSet, fs, path::Path};

fn crate_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn keys_of(file: &str) -> BTreeSet<String> {
    fs::read_to_string(crate_dir().join("i18n").join(file))
        .unwrap()
        .lines()
        .filter(|line| line.chars().next().is_some_and(|c| c.is_ascii_lowercase()))
        .filter_map(|line| line.split_once(" = ").map(|(key, _)| key.to_owned()))
        .collect()
}

fn keys_in_the_code() -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    for entry in fs::read_dir(crate_dir().join("src")).unwrap() {
        let code = fs::read_to_string(entry.unwrap().path()).unwrap();
        for (start, call) in ["t!(\"", "translate(\""]
            .into_iter()
            .flat_map(|call| code.match_indices(call))
        {
            let start = start + call.len();
            let before = code[..start - call.len()].chars().next_back();
            if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                continue;
            }
            let rest = &code[start..];
            if let Some((key, _)) = rest.split_once('"') {
                keys.insert(key.to_owned());
            }
        }
    }
    keys
}

// 英語と日本語の訳のファイルは、同じキーを持つ。
#[test]
fn english_and_japanese_have_the_same_keys() {
    assert_eq!(keys_of("en.ftl"), keys_of("ja.ftl"));
}

// コードが訳を引くキーは、すべて訳のファイルにあり、訳のファイルのキーは、すべてコードが使う。
#[test]
fn keys_in_the_code_are_the_keys_in_the_translations() {
    assert_eq!(keys_in_the_code(), keys_of("en.ftl"));
}
