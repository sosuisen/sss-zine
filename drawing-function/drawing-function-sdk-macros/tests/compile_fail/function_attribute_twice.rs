use drawing_function_sdk::Arguments;

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "星", plugin_version = 1)]
#[drawing_function(namespace = "example", name = "星", plugin_version = 1)]
struct Star {
    #[field(label = "数", min = 1, max = 3, default = 2)]
    points: i32,
}

fn main() {}
