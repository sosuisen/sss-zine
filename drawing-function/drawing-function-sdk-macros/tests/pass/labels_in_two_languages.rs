use drawing_function_sdk::{Arguments, Choice, Localized};

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "Star", plugin_version = 1)]
struct Star {
    #[field(label(ja = "頂点の数", en = "Points"), min = 1, max = 3, default = 2)]
    points: i32,
    #[field(label(ja = "線"), default = Line::Solid)]
    line: Line,
}

#[derive(Choice)]
enum Line {
    #[label(en = "Solid", ja = "実線")]
    Solid,
    #[label("Dashed")]
    Dashed,
}

fn texts(pairs: &[(&str, &str)]) -> Vec<Localized> {
    pairs
        .iter()
        .map(|(language, text)| Localized::new(language, text))
        .collect()
}

fn main() {
    let fields = Star::fields();
    assert_eq!(fields[0].label, texts(&[("ja", "頂点の数"), ("en", "Points")]));
    assert_eq!(fields[1].label, texts(&[("ja", "線")]));
    let items = Line::items();
    assert_eq!(items[0].label, texts(&[("en", "Solid"), ("ja", "実線")]));
    assert_eq!(items[1].label, texts(&[("en", "Dashed")]));
}
