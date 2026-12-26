use drawing_function_sdk::Arguments;

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "星", plugin_version = 0)]
struct Star {
    #[field(label = "頂点の数", min = 3, max = 20, default = 5)]
    points: i32,
}

fn main() {}
