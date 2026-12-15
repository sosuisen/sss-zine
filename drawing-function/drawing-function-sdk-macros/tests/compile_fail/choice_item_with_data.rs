use drawing_function_sdk::Choice;

#[derive(Choice)]
enum Line {
    #[label("実線")]
    Solid(u8),
}

fn main() {}
