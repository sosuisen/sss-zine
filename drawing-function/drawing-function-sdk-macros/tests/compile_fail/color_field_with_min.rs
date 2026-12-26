use drawing_function_sdk::{Arguments, Choice, Color, Seed};

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "星", plugin_version = 1)]
struct Star {
    #[field(label = "色", default = "ffcc00", min = 1)]
    fill: Color,
}

#[derive(Choice)]
enum Line {
    #[label("実線")]
    Solid,
}

fn main() {
    let _ = (Line::Solid, Color::parse(""), Seed(0));
}
