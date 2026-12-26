use drawing_function_sdk::{Arguments, Text};

#[derive(Arguments)]
#[drawing_function(
    namespace = "sosuisen-1",
    name(ja = "星", en = "Star"),
    description(en = "Draws a star.", ja = "星を描きます。"),
    plugin_version = 1
)]
struct Star {
    #[field(label = "Points", min = 1, max = 3, default = 2)]
    points: i32,
}

#[derive(Arguments)]
#[drawing_function(namespace = "example", name(ja = "円"), description = "Draws a circle.", plugin_version = 1)]
struct Circle {
    #[field(label = "Size", min = 1, max = 3, default = 2)]
    size: i32,
}

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "Square", description(ja = "四角を描きます。"), plugin_version = 1)]
struct Square {
    #[field(label = "Size", min = 1, max = 3, default = 2)]
    size: i32,
}

fn main() {
    assert_eq!(Star::NAMESPACE, "sosuisen-1");
    assert_eq!(Circle::NAMESPACE, "example");
    assert_eq!(Star::NAME, [Text::new("ja", "星"), Text::new("en", "Star")]);
    assert_eq!(
        Star::DESCRIPTION,
        [
            Text::new("en", "Draws a star."),
            Text::new("ja", "星を描きます。")
        ]
    );
    assert_eq!(Circle::NAME, [Text::new("ja", "円")]);
    assert_eq!(Circle::DESCRIPTION, [Text::new("en", "Draws a circle.")]);
    assert_eq!(Square::NAME, [Text::new("en", "Square")]);
    assert_eq!(Square::DESCRIPTION, [Text::new("ja", "四角を描きます。")]);
}
