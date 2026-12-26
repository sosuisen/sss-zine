//! The sample plugin of the tests of drawing-function-sdk.
//!
//! The tests read this file twice: as a module of the tests, and as a plugin file.

use drawing_function_sdk::{Arguments, Choice, Color, Draw, Frame, Invalid, Message, Seed, export};

#[derive(Arguments)]
#[drawing_function(
    namespace = "example",
    name(ja = "見本 \"Sample\"", en = "Sample \"見本\""),
    description(en = "A sample for the tests.", ja = "テスト用の\\見本です。"),
    plugin_version = 2
)]
pub struct Sample {
    #[field(
        name = "count",
        label(en = "Count", ja = "数"),
        min = 1,
        max = 20,
        default = 5
    )]
    pub points: i32,
    #[field(label(en = "Scale", ja = "倍率"), min = 0.0, max = 4.0, default = 1.5)]
    pub scale: f64,
    #[field(label(en = "Line", ja = "線"), default = Line::Solid)]
    pub line: Line,
    #[field(label(en = "Fill", ja = "色"), default = "ffcc00")]
    pub fill: Color,
    #[field(label(en = "Seed", ja = "ゆらぎ"), default = 7)]
    pub seed: Seed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Choice)]
pub enum Line {
    #[label(en = "Solid", ja = "実線")]
    #[value("solid")]
    Solid,
    #[label(en = "Dashed", ja = "破線")]
    #[value("dashed")]
    Dashed,
    #[label(en = "Dotted", ja = "点線")]
    Dotted,
}

impl Sample {
    fn check(&self) -> Result<(), Invalid> {
        if self.scale == 0.0 {
            return Err(Invalid::general(
                Message::new()
                    .en("The scale cannot be 0.")
                    .ja("倍率が0では描けません。"),
            ));
        }
        if self.line == Line::Dashed && self.points > 10 {
            let points = Message::new()
                .en("A dashed line takes 10 at most.")
                .ja("破線では10までです。");
            let line = Message::new()
                .en("Use a solid line above 10.")
                .ja("数が10を超えるときは実線にします。");
            return Err(Invalid::field(Self::FIELD.points, points)
                .and(Invalid::field(Self::FIELD.line, line)));
        }
        Ok(())
    }

    fn svg(&self, width: f64, height: f64) -> String {
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><rect width="{width}" height="{height}" fill="#{fill}" data-line="{line}" data-scale="{scale}" data-seed="{seed}"/></svg>"##,
            fill = self.fill.hex(),
            line = self.line.value(),
            scale = self.scale,
            seed = self.seed.0,
        )
    }
}

impl Draw for Sample {
    fn draw(&self) -> Result<String, Invalid> {
        self.check()?;
        Ok(self.svg(f64::from(self.points.unsigned_abs() * 10), 10.))
    }

    fn draw_in_frame(&self, frame: Frame) -> Result<String, Invalid> {
        self.check()?;
        Ok(self.svg(frame.width(), frame.height()))
    }
}

export!(Sample);
