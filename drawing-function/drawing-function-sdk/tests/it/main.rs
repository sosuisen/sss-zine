//! The tests of the SDK of drawing functions.

mod arguments;
mod call;
mod color;
mod derive;
mod invalid;
mod metadata;
mod plugin;
#[path = "../plugins/sample/src/lib.rs"]
mod sample;

use drawing_function_sdk::{Argument, Value};

fn argument(name: &str, value: Value) -> Argument {
    Argument {
        name: name.to_string(),
        value,
    }
}

fn values(count: i32, scale: f64, line: &str) -> Vec<Argument> {
    vec![
        argument("count", Value::Integer(count)),
        argument("scale", Value::Float(scale)),
        argument("line", Value::Choice(line.to_string())),
        argument("fill", Value::Color("0a1B2cff".to_string())),
        argument("seed", Value::Seed(42)),
    ]
}
