use drawing_function_sdk::{Arguments, Choice, Color, Seed};

#[derive(Arguments)]
enum Star {
    A,
}

fn main() {
    let _ = (Color::parse(""), Seed(0));
}

#[derive(Choice)]
enum Line {
    #[label("実線")]
    Solid,
}
