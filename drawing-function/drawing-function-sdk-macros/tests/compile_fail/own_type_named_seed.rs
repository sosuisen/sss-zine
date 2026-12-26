use drawing_function_sdk::Arguments;

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "星", plugin_version = 1)]
struct Star {
    #[field(label = "ゆらぎ", default = 1)]
    seed: Seed,
}

struct Seed;

fn main() {}
