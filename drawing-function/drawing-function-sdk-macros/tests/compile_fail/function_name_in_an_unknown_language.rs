use drawing_function_sdk::Arguments;

#[derive(Arguments)]
#[drawing_function(namespace = "example", name(en = "Star", fr = "Étoile"), plugin_version = 1)]
struct Star {
    #[field(label = "Points", min = 1, max = 3, default = 2)]
    points: i32,
}

fn main() {}
