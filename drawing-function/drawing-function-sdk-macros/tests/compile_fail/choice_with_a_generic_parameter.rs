use drawing_function_sdk::Choice;

#[derive(Choice)]
enum Line<T> {
    #[label("実線")]
    Solid(T),
}

fn main() {}
