use drawing_function_sdk::Arguments;

#[derive(Arguments)]

struct Star {
    #[field(label = "数", min = 1, max = 3, default = 2)]
    points: i32,
}

fn main() {}
