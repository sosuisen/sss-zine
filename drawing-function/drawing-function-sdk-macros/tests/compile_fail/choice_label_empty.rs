use drawing_function_sdk::Choice;

#[derive(Choice)]
enum Line {
    #[label("破線")]
    Dashed,
    #[label("")]
    Solid,
}

fn main() {}
