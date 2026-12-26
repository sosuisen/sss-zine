//! What the author of a drawing function plugin writes against.
//!
//! The author writes the arguments as a struct with `#[derive(Arguments)]`, implements
//! [`Draw`] for it, and hands it to [`export!`]. A choice field is an enum with
//! `#[derive(Choice)]`.

// The code that `wit-bindgen` writes names this crate by its full path.
extern crate self as drawing_function_sdk;

#[doc(hidden)]
pub mod arguments;
pub mod call;
mod choice;
mod color;
mod invalid;
#[doc(hidden)]
pub mod metadata;
mod text;
#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
pub mod wasm;

pub use arguments::{Arguments, Seed};
pub use choice::Choice;
pub use color::Color;
pub use drawing_function_api::FrameSize as Frame;
pub use drawing_function_api::{
    Argument, ChoiceItem, Field, FieldType, Localized, UsageInfo, ValidationError, Value,
};
pub use drawing_function_sdk_macros::{Arguments, Choice};
pub use invalid::{FieldName, Invalid, Message};
pub use text::Text;

/// A drawing function: it draws an SVG from its arguments.
pub trait Draw {
    /// Returns the SVG in the shape and the size that the drawing function chooses: it is
    /// called when the host passes no frame size.
    ///
    /// The same arguments must always give the same SVG.
    ///
    /// # Errors
    ///
    /// Returns the validation errors when the arguments break a condition that the fields
    /// cannot express.
    fn draw(&self) -> Result<String, Invalid>;

    /// Returns the SVG for a frame of the size `frame`.
    ///
    /// The SVG may have another size than the frame. An SVG of the ratio of the frame keeps a
    /// circle round when it is stretched to fill the frame, and an SVG of the size of the
    /// frame makes a length of 1 a length of 1 of the frame. The same arguments and the same
    /// frame must always give the same SVG.
    ///
    /// Without it, the drawing function draws with [`Draw::draw`] in every frame.
    ///
    /// # Errors
    ///
    /// Returns the validation errors when the arguments break a condition that the fields
    /// cannot express. No size of a frame must be a reason for an error.
    fn draw_in_frame(&self, frame: Frame) -> Result<String, Invalid> {
        let _ = frame;
        self.draw()
    }
}

/// Makes a plugin from a public type that implements [`Arguments`] and [`Draw`].
///
/// A crate calls it once, at the root of the crate. It also gives the type the fixed name
/// `DrawingFunction`, so the type itself must have another name.
///
/// The crate does not compile when the namespace, the name, the description or the plugin
/// version breaks a rule of the API.
// rustfmt cannot read the call of `export_guest!`, and it moves that line on every run.
#[rustfmt::skip]
#[macro_export]
macro_rules! export {
    ($plugin:ty) => {
        #[doc(hidden)]
        pub type DrawingFunction = $plugin;

        const _: () = $crate::metadata::check(
            <$plugin as $crate::Arguments>::NAMESPACE,
            <$plugin as $crate::Arguments>::NAME,
            <$plugin as $crate::Arguments>::DESCRIPTION,
            <$plugin as $crate::Arguments>::PLUGIN_VERSION,
        );

        #[cfg(target_arch = "wasm32")]
        const _: () = {
            const LENGTH: usize = $crate::metadata::length(
                <$plugin as $crate::Arguments>::NAMESPACE,
                <$plugin as $crate::Arguments>::NAME,
                <$plugin as $crate::Arguments>::DESCRIPTION,
            );

            #[unsafe(link_section = "sosuisha:drawing-function")]
            #[used]
            static METADATA: [u8; LENGTH] = $crate::metadata::bytes(
                <$plugin as $crate::Arguments>::NAMESPACE,
                <$plugin as $crate::Arguments>::NAME,
                <$plugin as $crate::Arguments>::DESCRIPTION,
            );

            struct DrawingFunctionGlue;

            impl $crate::wasm::Guest for DrawingFunctionGlue {
                fn usage(
                    plugin_version: ::core::option::Option<u32>,
                ) -> ::core::result::Result<$crate::wasm::UsageInfo, $crate::wasm::UsageError>
                {
                    $crate::wasm::usage::<DrawingFunction>(plugin_version)
                }

                fn draw(
                    plugin_version: u32,
                    arguments: $crate::wasm::__rt::Vec<$crate::wasm::Argument>,
                    frame: ::core::option::Option<$crate::wasm::FrameSize>,
                ) -> ::core::result::Result<$crate::wasm::__rt::String, $crate::wasm::DrawError>
                {
                    $crate::wasm::draw::<DrawingFunction>(plugin_version, &arguments, frame)
                }
            }

            $crate::wasm::export_guest!(DrawingFunctionGlue with_types_in $crate::wasm);
        };
    };
}
