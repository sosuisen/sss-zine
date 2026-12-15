use drawing_function_sdk::Choice;

#[derive(Choice)]
enum Line {
    #[label("実線")]
    Solid,
    #[label("破線")]
    #[value("solid")]
    Dashed,
}

fn main() {
    assert_eq!(
        Line::from_value("solid").map(|line| line.value()),
        Some("solid")
    );
}
