/// The texts that a color panel shows and gives to screen readers.
///
/// The panel holds no text of its own. The caller passes the texts in its language each time it
/// renders the panel. A change of the language then shows at once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorPickerTexts {
    /// The name of the panel.
    pub panel: String,
    /// The name of the area of saturation and value.
    pub saturation_and_value: String,
    /// The name of the bar of hues.
    pub hue: String,
    /// The names of the sliders of red, green and blue, in this order.
    pub sliders: [String; 3],
    /// The name of the eyedropper button.
    pub eyedropper: String,
    /// The name of the color history.
    pub history: String,
    /// The name of a color of the history. The panel puts the color code after it.
    pub history_color: String,
}
