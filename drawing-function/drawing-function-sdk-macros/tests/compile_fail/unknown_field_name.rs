use drawing_function_sdk::{Arguments, Draw, Invalid};

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "星", plugin_version = 1)]
struct Star {
    #[field(label = "頂点の数", min = 3, max = 20, default = 5)]
    points: i32,
}

impl Draw for Star {
    fn draw(&self) -> Result<String, Invalid> {
        Err(Invalid::field(Self::FIELD.corners, "多すぎます。"))
    }
}

fn main() {}
