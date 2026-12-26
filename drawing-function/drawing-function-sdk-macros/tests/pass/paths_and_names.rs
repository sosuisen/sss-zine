use drawing_function_sdk as sdk;
use sdk::{Argument, Arguments, Value};

mod shapes {
    use drawing_function_sdk::Choice;

    #[derive(Choice, Debug, PartialEq)]
    pub enum Line {
        #[label("実線")]
        Solid,
        #[label("破線")]
        Dashed,
    }
}

macro_rules! arguments {
    ($count:ty) => {
        #[derive(Arguments)]
        #[drawing_function(namespace = "example", name = "星", plugin_version = 1)]
        struct Star {
            #[field(label = "数", min = 1, max = 3, default = 2)]
            values: $count,
            #[field(label = "倍率", min = 0, max = 1, default = 1)]
            scale: (f64),
            #[field(label = "線", default = shapes::Line::Dashed)]
            line: shapes::Line,
            #[field(label = "色", default = "FFCC00")]
            fill: sdk::Color,
            #[field(label = "ゆらぎ")]
            seed: sdk::Seed,
        }
    };
}

arguments!(i32);

fn argument(name: &str, value: Value) -> Argument {
    Argument {
        name: name.to_string(),
        value,
    }
}

fn main() {
    let fields = Star::fields();
    assert_eq!(
        fields
            .iter()
            .map(|field| field.name.as_str())
            .collect::<Vec<_>>(),
        ["values", "scale", "line", "fill", "seed"]
    );
    assert_eq!(
        fields[2].field_type,
        sdk::FieldType::Choice {
            items: <shapes::Line as sdk::Choice>::items(),
            default: "Dashed".to_string(),
        }
    );
    assert_eq!(
        fields[3].field_type,
        sdk::FieldType::Color {
            default: "FFCC00".to_string()
        }
    );
    let star = Star::read(&[
        argument("values", Value::Integer(3)),
        argument("scale", Value::Float(0.5)),
        argument("line", Value::Choice("Solid".to_string())),
        argument("fill", Value::Color("FFCC00".to_string())),
        argument("seed", Value::Seed(9)),
    ])
    .unwrap();
    assert_eq!(
        (star.values, star.scale, star.line),
        (3, 0.5, shapes::Line::Solid)
    );
    assert_eq!(star.seed, sdk::Seed(9));
}
