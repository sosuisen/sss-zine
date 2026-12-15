use drawing_function_sdk::Choice;

#[derive(Choice)]
enum Line {
    #[label("実線")]
    #[value("solid")]
    #[value("line")]
    Solid,
}

fn main() {}
