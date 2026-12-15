//! The sample plugin of the tests of drawing-function-sdk.
//!
//! The tests read this file twice: as a module of the tests, and as a plugin file.

use drawing_function_sdk::{
    Argument, Arguments, ChoiceItem, Color, Draw, Field, FieldType, Invalid, Seed, arguments,
    export,
};

pub struct Sample {
    pub count: i32,
    pub scale: f64,
    pub line: String,
    pub fill: Color,
    pub seed: Seed,
}

fn field(name: &str, label: &str, field_type: FieldType) -> Field {
    Field {
        name: name.to_string(),
        label: label.to_string(),
        field_type,
    }
}

fn item(value: &str, label: &str) -> ChoiceItem {
    ChoiceItem {
        value: value.to_string(),
        label: label.to_string(),
    }
}

impl Arguments for Sample {
    const NAME: &'static str = "見本 \"Sample\"";
    const DESCRIPTION: &'static str = "テスト用の\\見本です。";
    const PLUGIN_VERSION: u32 = 2;

    fn fields() -> Vec<Field> {
        vec![
            field(
                "count",
                "数",
                FieldType::Integer {
                    min: 1,
                    max: 20,
                    default: 5,
                },
            ),
            field(
                "scale",
                "倍率",
                FieldType::Float {
                    min: 0.0,
                    max: 4.0,
                    default: 1.5,
                },
            ),
            field(
                "line",
                "線",
                FieldType::Choice {
                    items: vec![item("solid", "実線"), item("dashed", "破線")],
                    default: "solid".to_string(),
                },
            ),
            field(
                "fill",
                "色",
                FieldType::Color {
                    default: "ffcc00ff".to_string(),
                },
            ),
            field("seed", "ゆらぎ", FieldType::Seed { default: Some(7) }),
        ]
    }

    fn read(values: &[Argument]) -> Option<Self> {
        Some(Self {
            count: arguments::integer(values, "count")?,
            scale: arguments::float(values, "scale")?,
            line: arguments::choice(values, "line")?.to_string(),
            fill: arguments::color(values, "fill")?,
            seed: arguments::seed(values, "seed")?,
        })
    }
}

impl Draw for Sample {
    fn draw(&self) -> Result<String, Invalid> {
        if self.scale == 0.0 {
            return Err(Invalid::general("倍率が0では描けません。"));
        }
        if self.line == "dashed" && self.count > 10 {
            return Err(Invalid::field("count", "破線では10までです。")
                .and(Invalid::field("line", "数が10を超えるときは実線にします。")));
        }
        Ok(format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="10" viewBox="0 0 {size} 10"><rect width="{size}" height="10" fill="#{fill}" data-line="{line}" data-scale="{scale}" data-seed="{seed}"/></svg>"##,
            size = self.count * 10,
            fill = self.fill.hex(),
            line = self.line,
            scale = self.scale,
            seed = self.seed.0,
        ))
    }
}

export!(Sample);
