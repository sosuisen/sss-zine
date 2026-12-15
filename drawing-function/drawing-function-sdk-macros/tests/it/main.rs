//! The tests of the derive macros of drawing-function-sdk.
//!
//! The tests read the code of the macros as a module, and call it with tokens.

mod arguments;
mod choice;
mod compile_fail;
#[path = "../../src/expand/mod.rs"]
mod expand;

use proc_macro2::TokenStream;
use syn::{LitStr, Macro};

fn error_message(output: TokenStream) -> String {
    let error: Macro = syn::parse2(output).expect("the output is one compile_error!");
    assert!(
        error.path.is_ident("compile_error")
            || error.path.segments.last().unwrap().ident == "compile_error"
    );
    error.parse_body::<LitStr>().unwrap().value()
}

fn arguments_error(input: TokenStream) -> String {
    error_message(expand::arguments(input))
}

fn choice_error(input: TokenStream) -> String {
    error_message(expand::choice(input))
}
