use color_picker::{HoverLook, lighter};
use freya::prelude::*;

pub(crate) const BACKDROP: Color = Color::from_rgb(90, 90, 90);

const DIALOG: Color = Color::from_rgb(50, 50, 50);
const WELL: Color = Color::from_rgb(30, 30, 30);
const RAISED: Color = Color::from_rgb(70, 70, 70);
const HOVERED: Color = Color::from_rgb(95, 95, 95);
const CURRENT_ROW: Color = Color::from_rgb(45, 95, 165);
const BORDER: Color = Color::from_rgb(110, 110, 110);
const SELECTED: Color = number_slider::FILL_COLOR;
const TEXT: Color = Color::from_rgb(240, 240, 240);
const DIM_TEXT: Color = Color::from_rgb(170, 170, 170);
const DISABLED_TEXT: Color = Color::from_rgb(120, 120, 120);
const ACCENT_TEXT: Color = Color::from_rgb(110, 170, 255);
const ERROR_TEXT: Color = Color::from_rgb(255, 140, 140);
const DIMMED: Color = Color::from_af32rgb(0.4, 0, 0, 0);

pub(crate) fn app_theme() -> Theme {
    let mut theme = dark_theme();
    theme.colors = ColorsSheet {
        error: ERROR_TEXT,
        background: DIALOG,
        surface_primary: CURRENT_ROW,
        surface_secondary: HOVERED,
        surface_tertiary: RAISED,
        border: BORDER,
        border_focus: SELECTED,
        text_primary: TEXT,
        text_secondary: DIM_TEXT,
        text_placeholder: DISABLED_TEXT,
        text_highlight: ACCENT_TEXT,
        active: SELECTED,
        overlay: DIMMED,
        ..theme.colors
    };
    set_layouts(&mut theme);
    set_colors(&mut theme);
    theme
}

pub(crate) fn colors() -> ColorsSheet {
    get_theme_or_default().read().colors.clone()
}

pub(crate) fn toggle_look(is_on: bool) -> HoverLook {
    if is_on {
        HoverLook::Background(lighter(colors().active))
    } else {
        HoverLook::Button
    }
}

pub(crate) fn input_colors(is_enabled: bool) -> InputColorsThemePartial {
    let colors = colors();
    let partial = InputColorsThemePartial::default();
    if is_enabled {
        partial.color(colors.text_primary)
    } else {
        partial
            .color(colors.text_placeholder)
            .placeholder_color(colors.text_placeholder)
    }
}

fn change<T: Clone + 'static>(theme: &mut Theme, key: &'static str, change: impl FnOnce(T) -> T) {
    let preference = theme
        .get::<T>(key)
        .cloned()
        .expect("contract: the dark theme of Freya has this component");
    theme.set(key, change(preference));
}

fn set_layouts(theme: &mut Theme) {
    let compact = theme
        .get::<InputLayoutThemePreference>("compact_input_layout")
        .cloned()
        .expect("contract: the dark theme of Freya has a compact input layout");
    theme.set("input_layout", compact);
    let square = Preference::Specific(CornerRadius::new_all(0.));
    change(theme, "menu_container", |container| {
        MenuContainerThemePreference {
            corner_radius: square.clone(),
            ..container
        }
    });
    change(theme, "menu_item", |item| MenuItemThemePreference {
        corner_radius: square,
        ..item
    });
}

fn set_colors(theme: &mut Theme) {
    change(theme, "input", |input| InputColorsThemePreference {
        background: WELL.into(),
        focus_background: WELL.into(),
        ..input
    });
    change(theme, "outline_button", |button| {
        ButtonColorsThemePreference {
            focus_border_fill: Preference::Reference("border_focus"),
            color: Preference::Reference("text_highlight"),
            ..button
        }
    });
    change(theme, "menu_container", |container| {
        MenuContainerThemePreference {
            background: Preference::Reference("surface_tertiary"),
            border_fill: Preference::Reference("border"),
            ..container
        }
    });
    change(theme, "select", |select| SelectThemePreference {
        select_background: Preference::Reference("surface_tertiary"),
        ..select
    });
    change(theme, "tooltip", |tooltip| TooltipThemePreference {
        border_fill: Preference::Reference("border"),
        ..tooltip
    });
    change(theme, "scrollbar", |scrollbar| ScrollBarThemePreference {
        background: WELL.into(),
        ..scrollbar
    });
}
