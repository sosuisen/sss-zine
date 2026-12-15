use drawing_function_sdk::Choice;

#[derive(Choice)]
enum Line {
    #[label("実線")]
    #[label("線")]
    Solid,
}

fn main() {}
