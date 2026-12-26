use drawing_function_sdk::{
    Argument, Arguments, ChoiceItem, Color, Draw, Field, FieldName, FieldType, Frame, Invalid,
    Localized, Message, Seed, Text, arguments,
};

pub struct Sample {
    count: i32,
    scale: f64,
    line: String,
    fill: Color,
    seed: Seed,
}

impl Arguments for Sample {
    const NAMESPACE: &'static str = "example";
    const NAME: &'static [Text] = &[Text::new("ja", "見本"), Text::new("en", "Sample")];
    const DESCRIPTION: &'static [Text] = &[
        Text::new("ja", "テストのための描画関数です。"),
        Text::new("en", "A drawing function for the tests."),
    ];
    const PLUGIN_VERSION: u32 = 1;

    fn fields() -> Vec<Field> {
        let field = |name: &str, label: &str, field_type| Field {
            name: name.to_string(),
            label: vec![Localized::new("ja", label)],
            field_type,
        };
        let item = |value: &str, label: &str| ChoiceItem {
            value: value.to_string(),
            label: vec![Localized::new("ja", label)],
        };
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
            Field {
                label: vec![Localized::new("ja", "線"), Localized::new("en-US", "Line")],
                ..field(
                    "line",
                    "線",
                    FieldType::Choice {
                        items: vec![item("solid", "実線"), item("dashed", "破線")],
                        default: "solid".to_string(),
                    },
                )
            },
            field(
                "fill",
                "色",
                FieldType::Color {
                    default: "ff0000".to_string(),
                },
            ),
            field("seed", "ゆらぎ", FieldType::Seed { default: None }),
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
        assert!(self.count != 13, "thirteen is unlucky");
        if self.count == 12 {
            std::panic::panic_any(12);
        }
        if self.scale == 4.0 {
            return Err(Invalid::field(
                FieldName::new("cuont"),
                "名前の違うエラーです。",
            ));
        }
        if self.scale == 0.0 {
            return Err(Invalid::general(
                Message::new()
                    .en("The scale cannot be 0.")
                    .ja("倍率が0では描けません。"),
            ));
        }
        if self.line == "dashed" && self.count > 10 {
            return Err(Invalid::field(
                FieldName::new("count"),
                "破線は10個までです。",
            ));
        }
        if self.count == 20 {
            return Ok("<svg xmlns=\"http://www.w3.org/2000/svg\"/>".to_string());
        }
        if self.count == 11 {
            return Err((0..64).fold(Invalid::general("多すぎます。"), |errors, _| {
                errors.and(Invalid::general("多すぎます。"))
            }));
        }
        if self.count == 18 {
            return Ok(format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\">{}{}</svg>",
                "<g>".repeat(200),
                "</g>".repeat(200)
            ));
        }
        if self.count == 16 {
            return Ok(format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\">{}</svg>",
                "<g/>".repeat(100_000)
            ));
        }
        if self.count == 17 {
            return Ok(format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\"><!--{}--></svg>",
                "a".repeat(1024 * 1024)
            ));
        }
        if self.count == 19 {
            return Ok("<!DOCTYPE svg [<!ENTITY a \"b\">]>\
                 <svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\"/>"
                .to_string());
        }
        Ok(format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"50\" viewBox=\"0 0 100 50\">\
             <rect width=\"50\" height=\"25\" fill=\"#{}\"/>\
             <rect x=\"75\" width=\"0.0833333333\" height=\"50\" fill=\"#0000ff\"/>\
             <!-- {} {} {} --></svg>",
            self.count * 10,
            self.fill.hex(),
            self.scale,
            self.line,
            self.seed.0
        ))
    }
}

pub struct Broken;

impl Arguments for Broken {
    const NAMESPACE: &'static str = "example";
    const NAME: &'static [Text] = &[Text::new("en", "broken")];
    const DESCRIPTION: &'static [Text] = &[Text::new("en", "こわれた描画関数です。")];
    const PLUGIN_VERSION: u32 = 1;

    fn fields() -> Vec<Field> {
        vec![Field {
            name: "count".to_string(),
            label: vec![Localized::new("ja", "数")],
            field_type: FieldType::Integer {
                min: 9,
                max: 1,
                default: 5,
            },
        }]
    }

    fn read(_: &[Argument]) -> Option<Self> {
        Some(Self)
    }
}

impl Draw for Broken {
    fn draw(&self) -> Result<String, Invalid> {
        Ok(String::new())
    }
}

pub struct Thin;

impl Arguments for Thin {
    const NAMESPACE: &'static str = "example";
    const NAME: &'static [Text] = &[Text::new("en", "thin")];
    const DESCRIPTION: &'static [Text] = &[Text::new("en", "とても横長の絵を返す描画関数です。")];
    const PLUGIN_VERSION: u32 = 1;

    fn fields() -> Vec<Field> {
        Vec::new()
    }

    fn read(_: &[Argument]) -> Option<Self> {
        Some(Self)
    }
}

impl Draw for Thin {
    fn draw(&self) -> Result<String, Invalid> {
        Ok(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1000000000000\" height=\"1\">\
            <rect width=\"1000000000000\" height=\"1\" fill=\"#ff0000\"/></svg>"
                .to_string(),
        )
    }
}

pub struct Wide;

pub const WIDE_LABEL: &str = "とても長い名前を持つ、整数のフィールドのラベルです";

impl Arguments for Wide {
    const NAMESPACE: &'static str = "example";
    const NAME: &'static [Text] = &[Text::new("en", "wide")];
    const DESCRIPTION: &'static [Text] = &[Text::new("en", "ラベルと範囲が長い描画関数です。")];
    const PLUGIN_VERSION: u32 = 1;

    fn fields() -> Vec<Field> {
        vec![Field {
            name: "count".to_string(),
            label: vec![Localized::new("ja", WIDE_LABEL)],
            field_type: FieldType::Integer {
                min: i32::MIN,
                max: i32::MAX,
                default: 0,
            },
        }]
    }

    fn read(_: &[Argument]) -> Option<Self> {
        Some(Self)
    }
}

impl Draw for Wide {
    fn draw(&self) -> Result<String, Invalid> {
        Ok(r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"/>"#.to_string())
    }
}

pub struct Framed;

/// Returns the color that `Framed` paints for a length: the length in thousandths of a pixel,
/// with its three bytes in red, green and blue.
pub fn length_color(length: f64) -> [u8; 3] {
    let thousandths = (length * 1000.).round() as u32;
    [
        (thousandths >> 16) as u8,
        (thousandths >> 8) as u8,
        thousandths as u8,
    ]
}

impl Arguments for Framed {
    const NAMESPACE: &'static str = "example";
    const NAME: &'static [Text] = &[Text::new("en", "framed")];
    const DESCRIPTION: &'static [Text] = &[Text::new(
        "en",
        "受け取った枠の幅と高さを、色で描く描画関数です。",
    )];
    const PLUGIN_VERSION: u32 = 1;

    fn fields() -> Vec<Field> {
        Vec::new()
    }

    fn read(_: &[Argument]) -> Option<Self> {
        Some(Self)
    }
}

impl Draw for Framed {
    fn draw(&self) -> Result<String, Invalid> {
        Ok(r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="50"><rect width="100" height="50" fill="#0000ff"/></svg>"##.to_string())
    }

    fn draw_in_frame(&self, frame: Frame) -> Result<String, Invalid> {
        let (width, height) = (frame.width(), frame.height());
        let hex = |color: [u8; 3]| format!("{:02x}{:02x}{:02x}", color[0], color[1], color[2]);
        Ok(format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 2 1" preserveAspectRatio="none"><rect width="1" height="1" fill="#{}"/><rect x="1" width="1" height="1" fill="#{}"/></svg>"##,
            hex(length_color(width)),
            hex(length_color(height)),
        ))
    }
}
