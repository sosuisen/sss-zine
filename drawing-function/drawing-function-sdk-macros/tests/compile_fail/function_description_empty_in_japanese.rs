use drawing_function_sdk::Arguments;

#[derive(Arguments)]
#[drawing_function(
    namespace = "example",
    name = "Star",
    description(en = "Draws a star.", ja = ""),
    plugin_version = 1
)]
struct Star {
    #[field(label = "Points", min = 1, max = 3, default = 2)]
    points: i32,
}

fn main() {}
