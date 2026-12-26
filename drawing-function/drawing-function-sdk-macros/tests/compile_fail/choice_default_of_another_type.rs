use drawing_function_sdk::{Arguments, Choice};

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "星", plugin_version = 1)]
struct Star {
    #[field(label = "線", default = Fill::Full)]
    line: Line,
}

#[derive(Choice)]
enum Line {
    #[label("実線")]
    Solid,
}

#[derive(Choice)]
enum Fill {
    #[label("塗る")]
    Full,
}

fn main() {}
