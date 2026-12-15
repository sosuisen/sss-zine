use drawing_function_sdk::Choice;

#[derive(Choice)]
enum Line {
    #[label("実線")]
    Solid,
    #[label("破線")]
    #[value("Solid")]
    Dashed,
}

fn main() {}
