use drawing_function_api::ChoiceItem;

/// The items of a choice field: an enum whose variants are the items.
///
/// `#[derive(Choice)]` writes it from the variants and their attributes, and checks them
/// against the rules of the API. A choice written by hand is not checked: the host refuses
/// the drawing function when its items break the rules.
pub trait Choice: Sized {
    /// Returns the items, in the order of the variants.
    fn items() -> Vec<ChoiceItem>;

    /// Returns the `value` of the item.
    fn value(&self) -> &'static str;

    /// Returns the item whose `value` is `value`, or `None` when no item has it.
    fn from_value(value: &str) -> Option<Self>;
}
