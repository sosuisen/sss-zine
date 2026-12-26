use drawing_function_sdk::{Arguments, Color};

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "星", plugin_version = 1)]
struct Star {
    #[field(label = "色", default = "ffcc00ff")]
    fill: Color,
}

fn main() {}
