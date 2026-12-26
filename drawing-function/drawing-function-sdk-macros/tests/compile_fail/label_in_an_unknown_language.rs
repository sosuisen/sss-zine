use drawing_function_sdk::Arguments;

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "Star", plugin_version = 1)]
struct Star {
    #[field(label(en = "Points", fr = "Pointes"), min = 1, max = 3, default = 2)]
    points: i32,
}

fn main() {}
