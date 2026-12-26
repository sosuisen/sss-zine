//! A drawing function for the tests of drawing-function-host.
//! The `mode` argument of `draw` and the plugin version of `usage` choose what it does.

use std::sync::atomic::{AtomicU32, Ordering};

wit_bindgen::generate!({ world: "drawing-function", path: "../../../../drawing-function-api/wit" });

#[unsafe(link_section = "sosuisha:drawing-function")]
#[used]
pub static METADATA: [u8; METADATA_TEXT.len()] = *METADATA_TEXT.as_bytes().first_chunk().unwrap();

const METADATA_TEXT: &str = concat!(
    r#"{"api_version":1,"namespace":"example","#,
    r#""name":[{"language":"en","text":"Probe"},{"language":"ja","text":"プローブ"}],"#,
    r#""description":[{"language":"en","text":"Does what the test asks for."},"#,
    r#"{"language":"ja","text":"テストが求めることをします。"}]}"#,
);

static CALLS: AtomicU32 = AtomicU32::new(0);

const DEFAULT_MODE: &str = if cfg!(feature = "invalid") {
    "invalid"
} else if cfg!(feature = "sizeless") {
    "no-size"
} else if cfg!(feature = "looping") {
    "loop"
} else if cfg!(feature = "framed") {
    "frame-bound"
} else if cfg!(feature = "colored") {
    "frame-color"
} else {
    "star"
};

const MODES: [&str; 17] = [
    "star",
    "loop",
    "memory",
    "invalid",
    "empty-invalid",
    "long-message",
    "no-size",
    "deep",
    "long",
    "calls",
    "long-name",
    "many-errors",
    "nan",
    "floats",
    "heavy",
    "unnamed-invalid",
    "unknown-invalid",
];

fn en(text: &str) -> Vec<Localized> {
    texts(&[("en", text)])
}

fn texts(pairs: &[(&str, &str)]) -> Vec<Localized> {
    pairs
        .iter()
        .map(|(language, text)| Localized {
            language: language.to_string(),
            text: text.to_string(),
        })
        .collect()
}

// The label of a mode. Only `unnamed-invalid` has a Japanese label too.
fn mode_label(mode: &str) -> Vec<Localized> {
    if mode == "unnamed-invalid" {
        texts(&[("en", "UNNAMED-INVALID"), ("ja-JP", "名前のないエラー")])
    } else {
        en(&mode.to_uppercase())
    }
}

fn integer(name: &str, min: i32, max: i32, default: i32) -> Field {
    Field {
        name: name.to_string(),
        label: en(&name.to_uppercase()),
        type_: FieldType::Integer(IntegerSpec { min, max, default }),
    }
}

fn points() -> Field {
    if cfg!(feature = "wide") {
        Field {
            label: en("NUMBER OF THE CORNERS AROUND THE MIDDLE OF THE STAR"),
            ..integer("points", i32::MIN, i32::MAX, 5)
        }
    } else {
        integer("points", 3, 20, 5)
    }
}

fn choice(name: &str, label: Vec<Localized>, modes: &[&str], default: &str) -> Field {
    let items = modes
        .iter()
        .map(|mode| ChoiceItem {
            value: mode.to_string(),
            label: mode_label(mode),
        })
        .collect();
    Field {
        name: name.to_string(),
        label,
        type_: FieldType::Choice(ChoiceSpec {
            items,
            default: default.to_string(),
        }),
    }
}

fn fields() -> Vec<Field> {
    let mode = choice(
        "mode",
        texts(&[("ja", "モード"), ("en", "Mode")]),
        &MODES,
        DEFAULT_MODE,
    );
    if cfg!(any(feature = "framed", feature = "colored")) {
        return vec![points()];
    }
    if cfg!(feature = "ranges") {
        return ranges();
    }
    if cfg!(feature = "tight") {
        return ranges()
            .into_iter()
            .filter(|field| !["same", "pi", "zero"].contains(&field.name.as_str()))
            .collect();
    }
    if cfg!(feature = "short") {
        return [("three", 3), ("six", 6), ("seven", 7)]
            .map(|(name, count)| choice(name, en(&name.to_uppercase()), &MODES[..count], MODES[0]))
            .into();
    }
    vec![
        mode,
        points(),
        Field {
            name: "ratio".to_string(),
            label: en("Ratio"),
            type_: FieldType::Float(FloatSpec {
                min: 0.1,
                max: 1.0,
                default: 0.4,
            }),
        },
        Field {
            name: "fill".to_string(),
            label: en("Fill"),
            type_: FieldType::Color(ColorSpec {
                default: "FFD700".to_string(),
            }),
        },
        Field {
            name: "seed".to_string(),
            label: en("Seed"),
            type_: FieldType::Seed(SeedSpec { default: None }),
        },
    ]
}

fn float(name: &str, min: f64, max: f64, default: f64) -> Field {
    Field {
        name: name.to_string(),
        label: en(&name.to_uppercase()),
        type_: FieldType::Float(FloatSpec { min, max, default }),
    }
}

fn ranges() -> Vec<Field> {
    vec![
        integer("wide", -10, 1000, 0),
        integer("high", 501, 600, 550),
        integer("full", i32::MIN, i32::MAX, 0),
        integer("few", 1, 5, 2),
        float("ten", 0.0, 10.0, 2.0),
        float("half", 0.25, 2.0, 0.5),
        float("tiny", 0.001, 0.005, 0.002),
        float("same", 1.0, 1.0, 1.0),
        float("huge", -1e19, 1e19, 0.0),
        float("pi", -std::f64::consts::PI, std::f64::consts::PI, 0.0),
        float("zero", -0.1 * 3.0, 0.3, 0.0),
    ]
}

fn svg(width: u32, body: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="200" viewBox="0 0 200 200">{body}</svg>"#
    )
}

fn floats(count: i32, step: f64) -> String {
    (1..=count)
        .flat_map(|index| {
            let x = step * f64::from(index);
            [
                x.sin(),
                x.cos(),
                x.tan(),
                x.sqrt(),
                x.powf(1.7),
                x.exp(),
                x.ln(),
                x.atan2(step),
                x / 3.0,
            ]
        })
        .map(|value| format!("{:016x}", value.to_bits()))
        .collect::<Vec<_>>()
        .join(" ")
}

fn star(points: i32, ratio: f64, fill: &str) -> String {
    let mut path = String::new();
    for corner in 0..points * 2 {
        let radius = if corner % 2 == 0 {
            100.0
        } else {
            100.0 * ratio
        };
        let angle = core::f64::consts::PI * f64::from(corner) / f64::from(points);
        let command = if corner == 0 { "M" } else { "L" };
        let (x, y) = (100.0 + radius * angle.sin(), 100.0 - radius * angle.cos());
        path.push_str(&format!("{command}{x:.3},{y:.3} "));
    }
    svg(200, &format!(r##"<path d="{path}Z" fill="#{}"/>"##, fill))
}

fn invalid(message: &str) -> Result<String, DrawError> {
    Err(DrawError::Invalid(vec![ValidationError {
        name: "points".to_string(),
        message: en(message),
    }]))
}

struct Probe;

impl Guest for Probe {
    fn usage(plugin_version: Option<u32>) -> Result<UsageInfo, UsageError> {
        if cfg!(feature = "refusing") {
            return Err(UsageError::IncompatiblePluginVersion);
        }
        match plugin_version.unwrap_or(1) {
            1 => Ok(UsageInfo {
                plugin_version: 1,
                fields: fields(),
            }),
            2 => Ok(UsageInfo {
                plugin_version: 2,
                fields: vec![integer("a", 0, 1, 0), integer("a", 0, 1, 0)],
            }),
            3 => loop {},
            4 => Ok(UsageInfo {
                plugin_version: 9,
                fields: vec![],
            }),
            _ => Err(UsageError::IncompatiblePluginVersion),
        }
    }

    fn draw(
        plugin_version: u32,
        args: Vec<Argument>,
        frame: Option<FrameSize>,
    ) -> Result<String, DrawError> {
        if plugin_version != 1 {
            return Err(DrawError::IncompatiblePluginVersion);
        }
        let mut mode = String::from(DEFAULT_MODE);
        let mut points = 5;
        let mut ratio = 0.4;
        let mut fill = String::from("FFD700");
        for argument in args {
            match (argument.name.as_str(), argument.value) {
                ("mode", Value::Choice(value)) => mode = value,
                ("points", Value::Integer(value)) => points = value,
                ("ratio", Value::Float(value)) => ratio = value,
                ("fill", Value::Color(value)) => fill = value,
                _ => {}
            }
        }
        match mode.as_str() {
            "loop" => loop {},
            "memory" => {
                let mut blocks = Vec::new();
                loop {
                    blocks.push(vec![1_u8; 1024 * 1024]);
                }
            }
            "invalid" => invalid("round corners need 12 points or fewer"),
            "empty-invalid" => Err(DrawError::Invalid(vec![])),
            "unknown-invalid" => Err(DrawError::Invalid(vec![ValidationError {
                name: "corners".to_string(),
                message: en("no field has this name"),
            }])),
            "unnamed-invalid" => Err(DrawError::Invalid(vec![ValidationError {
                name: String::new(),
                message: texts(&[
                    ("en", "the star needs more room"),
                    ("ja", "星を描く場所が足りません"),
                ]),
            }])),
            "long-message" => invalid(&"m".repeat(1025)),
            "no-size" => {
                Ok(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2 2"/>"#.to_string())
            }
            "deep" => Ok(svg(
                200,
                &format!("{}{}", "<g>".repeat(100), "</g>".repeat(100)),
            )),
            "long" => Ok(svg(200, &" ".repeat(1024 * 1024))),
            "heavy" => Ok(svg(200, &"<g/>".repeat(100_000))),
            "calls" => Ok(svg(CALLS.fetch_add(1, Ordering::Relaxed) + 1, "")),
            "long-name" => Err(DrawError::Invalid(vec![ValidationError {
                name: "n".repeat(1025),
                message: en("m"),
            }])),
            "many-errors" => Err(DrawError::Invalid(
                (0..65)
                    .map(|_| ValidationError {
                        name: String::new(),
                        message: en("m"),
                    })
                    .collect(),
            )),
            "nan" => {
                let zero = ratio - ratio;
                let infinity = ratio / zero;
                let bits = [zero / zero, (-ratio).sqrt(), infinity - infinity]
                    .map(|nan| format!("{:016x}", nan.to_bits()));
                Ok(svg(1, &format!("<!-- {} -->", bits.join(" "))))
            }
            "floats" => Ok(svg(1, &format!("<!-- {} -->", floats(points, ratio)))),
            "frame" => Ok(svg(
                200,
                &match frame {
                    Some(FrameSize { width, height }) => format!("<!-- frame {width}x{height} -->"),
                    None => "<!-- frame none -->".to_string(),
                },
            )),
            "frame-bound" => match frame {
                Some(FrameSize { width, height }) if width >= 16384. && height <= 1. => {
                    Ok(svg(200, &"<g/>".repeat(100_000)))
                }
                _ => Ok(star(points, ratio, &fill)),
            },
            "frame-color" => Ok(match frame {
                Some(FrameSize { width, height }) => solid(
                    width,
                    height,
                    &format!("#{:02x}{:02x}ff", width as u32 % 256, height as u32 % 256),
                ),
                None => solid(200., 100., "#ff0000"),
            }),
            _ => Ok(star(points, ratio, &fill)),
        }
    }
}

fn solid(width: f64, height: f64, fill: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><rect width="{width}" height="{height}" fill="{fill}"/></svg>"#
    )
}

export!(Probe);
