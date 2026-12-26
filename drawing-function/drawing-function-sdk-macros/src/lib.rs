//! The derive macros of `drawing-function-sdk`.
//!
//! The author of a plugin uses them through the SDK, which exports them with its traits of
//! the same names.

use proc_macro::TokenStream;

mod expand;

/// Writes `Arguments` for a struct: each field of the struct is one field of the API.
///
/// The struct has the attribute
/// `#[drawing_function(namespace = "...", name(en = "...", ja = "..."), description(en = "...", ja = "..."), plugin_version = 1)]`.
/// `name` and `description` take texts in English and Japanese, in the same way as `label`
/// below. `name = "..."` and `description = "..."` without a tag are English.
/// `description` may be left out; it then has no text. No text may be empty.
///
/// Each field has the attribute `#[field(...)]`, and its Rust type gives the type of the field:
///
/// | Rust type | API type | Attributes besides `label` |
/// | --- | --- | --- |
/// | `i32` | integer | `min`, `max` and `default` |
/// | `f64` | float | `min`, `max` and `default` |
/// | an enum with `#[derive(Choice)]` | choice | `default`, a variant of the enum |
/// | `Color` | color | `default`, 6 hex digits: red, green and blue |
/// | `Seed` | seed | `default` may be left out; the host then puts a random value |
///
/// `label` gives the text that the host shows next to the input, in English and Japanese:
/// `label(en = "Points", ja = "頂点の数")`. Each language may be left out, but not both.
/// `label = "..."` without a tag is English. The host shows the text in the language of the
/// person, else the English text, else the first text.
///
/// The derive knows a type by the last name of its path: `sdk::Color` is a color field.
/// Every type that is not `i32`, `f64`, `Color` or `Seed` is a choice field.
///
/// Take care: a type of your own named `Color` or `Seed` is still taken as a color field or a
/// seed field. Do not give these names to your own types.
///
/// `min`, `max` and `default` of a number take only a literal, such as `3`, `-1` or `0.5`. A
/// constant or an expression does not compile.
///
/// The `name` of the field is the name of the Rust field, without `r#`. `name = "..."` gives
/// another one.
///
/// The derive also writes the struct `<Struct>Fields`, with one public field of the type
/// `FieldName` for each field, and the constant `FIELD` of that struct:
/// `Invalid::field(Self::FIELD.points, "...")` returns an error of the field `points`.
///
/// Take care: take the name from `FIELD` of your own arguments struct. The name of a field of
/// another struct compiles too, and the error then belongs to that name.
///
/// The code does not compile when an attribute breaks a rule of the API.
#[proc_macro_derive(Arguments, attributes(drawing_function, field))]
pub fn derive_arguments(input: TokenStream) -> TokenStream {
    expand::arguments(input.into()).into()
}

/// Writes `Choice` for an enum without data: each variant is one item of a choice field.
///
/// Each variant has the attribute `#[label(en = "...", ja = "...")]`, the text of the item in
/// English and Japanese. Each language may be left out, but not both. `#[label("...")]`
/// without a tag is English. The `value` of the item is the name of the variant, without
/// `r#`; `#[value("...")]` gives another one.
///
/// Take care: the derive checks the items when the code compiles. If you write `Choice` by
/// hand, nothing checks the items until the host does, in `cargo wasm`.
///
/// The code does not compile when the items break a rule of the API.
#[proc_macro_derive(Choice, attributes(label, value))]
pub fn derive_choice(input: TokenStream) -> TokenStream {
    expand::choice(input.into()).into()
}
