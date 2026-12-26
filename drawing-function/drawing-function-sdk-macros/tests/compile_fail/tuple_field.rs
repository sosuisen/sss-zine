use drawing_function_sdk::Arguments;

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "星", plugin_version = 1)]
struct Star {
    #[field(label = "点", default = (1, 2))]
    point: (i32, i32),
}

fn main() {}
