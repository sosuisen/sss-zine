use drawing_function_sdk::{Arguments, Choice};

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "星", plugin_version = 1)]
struct Star {
    #[field(label = "色", default = Color::Red)]
    fill: Color,
}

#[derive(Choice)]
enum Color {
    #[label("赤")]
    Red,
}

fn main() {}
