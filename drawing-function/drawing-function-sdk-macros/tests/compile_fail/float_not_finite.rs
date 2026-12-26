use drawing_function_sdk::{Arguments, Choice, Color, Seed};

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "星", plugin_version = 1)]
struct Star {
    #[field(label = "倍率", min = 0.0, max = 1e999, default = 0.5)]
    scale: f64,
}

#[derive(Choice)]
enum Line {
    #[label("実線")]
    Solid,
}

fn main() {
    let _ = (Line::Solid, Color::parse(""), Seed(0));
}
