use color_picker::{ColorHistory, ColorPanel, ColorPickerTexts};
use freya::prelude::*;
use freya_testing::prelude::*;

const PANEL: &str = "Color picker";
pub(crate) const WINDOW: (f32, f32) = (640., 480.);
pub(crate) const INSIDE_THE_SWATCH: (f64, f64) = (20., 12.);

#[derive(Clone, Copy)]
struct HostColors {
    surface: Color,
    text: Color,
    border: Color,
}

pub(crate) fn texts() -> ColorPickerTexts {
    ColorPickerTexts {
        panel: PANEL.to_owned(),
        saturation_and_value: "Saturation and value".to_owned(),
        hue: "Hue".to_owned(),
        sliders: ["R", "G", "B"].map(|channel| format!("{channel} slider")),
        eyedropper: "Eyedropper".to_owned(),
        history: "Color history".to_owned(),
        history_color: "History color".to_owned(),
    }
}

fn theme_of(host: HostColors) -> Theme {
    let mut theme = dark_theme();
    theme.colors.surface_tertiary = host.surface;
    theme.colors.text_primary = host.text;
    theme.colors.border = host.border;
    theme
}

fn host_with_a_panel(host: HostColors) -> impl IntoElement {
    use_init_theme(move || theme_of(host));
    ColorHistory::use_in_memory().provide();
    ColorPanel::new(Color::RED, texts(), |_: Color| {})
}

struct ShownPanel {
    background: Fill,
    text: Option<Fill>,
    borders: Vec<Color>,
}

fn opened_panel(host: HostColors) -> ShownPanel {
    let (mut runner, ()) =
        TestingRunner::new(move || host_with_a_panel(host), WINDOW.into(), |_| (), 1.);
    runner.sync_and_update();
    runner.click_cursor(INSIDE_THE_SWATCH);
    runner.sync_and_update();
    runner
        .find(|_, element| {
            let accessibility = element.accessibility();
            (accessibility.builder.role() == AccessibilityRole::Group
                && accessibility.builder.label() == Some(PANEL))
            .then(|| Rect::try_downcast(element))
            .flatten()
            .map(|panel| ShownPanel {
                background: panel.style.background,
                text: panel.text_style_data.color,
                borders: panel
                    .style
                    .borders
                    .iter()
                    .map(|border| border.fill)
                    .collect(),
            })
        })
        .expect("the panel is not open")
}

// パネルは、ホストのテーマの色で描かれる。背景は`surface_tertiary`、文字は`text_primary`、枠は`border`の色である。ホストのテーマが違えば、パネルの色も違う。
#[test]
fn panel_is_drawn_in_the_colors_of_the_theme_of_its_host() {
    let hosts = [
        HostColors {
            surface: Color::from_rgb(10, 20, 30),
            text: Color::from_rgb(200, 210, 220),
            border: Color::from_rgb(90, 80, 70),
        },
        HostColors {
            surface: Color::from_rgb(240, 230, 220),
            text: Color::from_rgb(5, 15, 25),
            border: Color::from_rgb(120, 130, 140),
        },
    ];

    for host in hosts {
        let panel = opened_panel(host);

        assert_eq!(panel.background, Fill::from(host.surface));
        assert_eq!(panel.text, Some(Fill::from(host.text)));
        assert_eq!(panel.borders, [host.border]);
    }
}
