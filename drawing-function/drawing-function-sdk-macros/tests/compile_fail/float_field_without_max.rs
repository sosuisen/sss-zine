use drawing_function_sdk::Arguments;

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "星", plugin_version = 1)]
struct Star {
    #[field(label = "倍率", min = 0.0, default = 0.5)]
    scale: f64,
}

fn main() {}
