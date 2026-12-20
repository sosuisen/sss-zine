//! The integration tests of the screen.

use freya::prelude::Modifiers;

const SHORTCUT_KEY: Modifiers = if cfg!(target_os = "macos") {
    Modifiers::META
} else {
    Modifiers::CONTROL
};

mod accessibility;
mod angle_field;
mod app_settings;
mod background;
mod background_image;
mod blend_menu;
mod caret;
mod click_selecting;
mod color_code;
mod color_history;
mod color_panel;
mod deleting;
mod deselecting;
mod dragging;
mod drawing_item_name;
mod drawing_menu;
mod drawing_options;
mod drawing_picture;
mod drawing_place;
mod drawing_resizing;
mod duplicating;
mod escape;
mod exporting;
mod eyedropper;
mod file_menu;
mod font_family;
mod font_size;
mod format_dialog;
mod format_place;
mod format_shadow;
mod format_spacing;
mod handles_outside_sheet;
mod icon_buttons;
mod input_fields;
mod item_buttons;
mod keep_ratio;
mod language;
mod leaving;
mod menu_bar;
mod menu_corners;
mod mouse;
mod object_blend;
mod object_opacity;
mod object_panel;
mod opacity_field;
mod opening;
mod overwriting;
mod reordering;
mod resizing;
mod rotate_handle;
mod rotated_objects;
mod rotated_resizing;
mod rotated_selection;
mod save_key;
mod saving;
mod scrolling;
mod selection;
mod shadow_color;
mod sheet_settings;
mod sheet_size_dialog;
mod sheet_thumbnail;
mod sheet_view;
mod size_fields;
mod startup_dialog;
mod text;
mod text_color;
mod text_color_field;
mod text_format_drawing;
mod text_options;
mod text_shadow_drawing;
mod text_spacing_drawing;
mod translations;
mod turned_on_scaled_display;
mod typing;
mod visibility;
mod waiting;
mod window_size;
mod zine_thumbnail;
mod zooming;
