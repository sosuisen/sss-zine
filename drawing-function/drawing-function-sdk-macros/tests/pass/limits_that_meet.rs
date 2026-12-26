use drawing_function_sdk::{Arguments, FieldType};

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "星", plugin_version = 1)]
struct Star {
    #[field(label = "数", min = 3, max = 3, default = 3)]
    points: i32,
    #[field(label = "端", min = -2147483648, max = 2147483647, default = 0)]
    end: i32,
}

fn main() {
    assert_eq!(
        Star::fields()[0].field_type,
        FieldType::Integer {
            min: 3,
            max: 3,
            default: 3
        }
    );
    assert_eq!(
        Star::fields()[1].field_type,
        FieldType::Integer {
            min: i32::MIN,
            max: i32::MAX,
            default: 0
        }
    );
}
