use drawing_function_sdk::{Arguments, Choice, Color, Seed};

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "星", plugin_version = 1)]
struct Star {
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field0: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field1: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field2: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field3: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field4: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field5: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field6: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field7: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field8: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field9: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field10: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field11: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field12: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field13: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field14: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field15: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field16: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field17: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field18: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field19: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field20: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field21: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field22: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field23: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field24: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field25: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field26: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field27: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field28: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field29: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field30: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field31: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field32: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field33: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field34: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field35: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field36: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field37: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field38: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field39: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field40: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field41: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field42: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field43: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field44: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field45: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field46: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field47: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field48: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field49: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field50: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field51: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field52: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field53: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field54: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field55: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field56: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field57: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field58: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field59: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field60: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field61: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field62: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field63: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field64: i32,
}

#[derive(Choice)]
enum Line {
    #[label("実線")]
    Solid,
}

fn main() {
    let _ = (Line::Solid, Color::parse(""), Seed(0));
}
